// SPDX-License-Identifier: GPL-3.0-or-later
//! What each bootloader needs on the host and does in the script.
use crate::Profile;
use crate::option::Bootloader;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// A command or file, and the package that has it.
pub(crate) type Need = (&'static str, &'static str);

/// The machines that a bootloader of an image starts.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Duty {
    pub(crate) bootloader: Bootloader,
    pub(crate) is_bios: bool,
    pub(crate) is_uefi: bool,
}

/// The first bootloader of a profile that can start a kind of machine does so.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Owners {
    pub bios: Option<Bootloader>,
    pub uefi: Option<Bootloader>,
}

impl Owners {
    pub fn of(profile: &Profile) -> Self {
        let mut bootloaders = profile.bootloaders.iter().copied();
        Self {
            uefi: profile.bootloaders.first().copied(),
            bios: bootloaders.find(|bootloader| bootloader.boots_bios() && !profile.uefi_only),
        }
    }
}

/// The bootloaders with something to do.
pub(crate) fn duties(profile: &Profile) -> Vec<Duty> {
    let owners = Owners::of(profile);
    let duties = profile.bootloaders.iter().map(|bootloader| Duty {
        bootloader: *bootloader,
        is_bios: owners.bios == Some(*bootloader),
        is_uefi: owners.uefi == Some(*bootloader),
    });
    duties.filter(|duty| duty.is_bios || duty.is_uefi).collect()
}

impl Duty {
    /// Whether it starts UEFI machines from an image of a FAT filesystem.
    pub(crate) fn needs_efi_image(self) -> bool {
        self.is_uefi && self.bootloader != Bootloader::Limine
    }

    /// The kinds of machines, with `and` between them.
    pub(crate) fn describe(self, and: &str) -> String {
        match (self.is_bios, self.is_uefi) {
            (true, true) => format!("BIOS{and}UEFI"),
            (true, false) => "BIOS".into(),
            _ => "UEFI".into(),
        }
    }

    pub(crate) fn commands(self) -> Vec<Need> {
        let mut commands = Vec::new();
        match self.bootloader {
            Bootloader::Grub => {
                if self.is_bios {
                    commands.push(("grub-mkimage", "grub"));
                }
                if self.is_uefi {
                    commands.push(("grub-mkstandalone", "grub-x86_64-efi"));
                }
            }
            Bootloader::Limine => commands.push(("limine", "limine")),
            Bootloader::Refind => {}
        }
        if self.needs_efi_image() {
            commands.extend([("mkfs.vfat", "dosfstools"), ("mcopy", "mtools")]);
        }
        commands
    }

    pub(crate) fn files(self) -> Vec<Need> {
        let bios = match self.bootloader {
            Bootloader::Grub => Some(("/usr/lib/grub/i386-pc/boot_hybrid.img", "grub")),
            Bootloader::Limine => Some(("/usr/share/limine/limine-bios-cd.bin", "limine")),
            Bootloader::Refind => None,
        };
        let uefi = match self.bootloader {
            Bootloader::Grub => None,
            Bootloader::Limine => Some(("/usr/share/limine/BOOTX64.EFI", "limine")),
            Bootloader::Refind => Some(("/usr/share/refind/refind_x64.efi", "refind")),
        };
        let bios = bios.filter(|_| self.is_bios);
        bios.into_iter()
            .chain(uefi.filter(|_| self.is_uefi))
            .collect()
    }

    /// The commands that put it into the image.
    pub(crate) fn stage(self) -> String {
        let when = |is_needed, text| if is_needed { text } else { "" };
        let machines = self.describe(" + ");
        match self.bootloader {
            Bootloader::Grub => [
                &format!("info \"GRUB ({machines})\"\n"),
                include_str!("fragments/grub_menu.sh"),
                when(self.is_bios, include_str!("fragments/grub_bios.sh")),
                when(self.is_uefi, include_str!("fragments/grub_uefi.sh")),
            ]
            .concat(),
            Bootloader::Limine => [
                &format!("info \"Limine ({machines})\"\n"),
                "mkdir -p \"$ISODIR/boot/limine\"\n",
                when(self.is_bios, include_str!("fragments/limine_bios.sh")),
                when(self.is_uefi, include_str!("fragments/limine_uefi.sh")),
                include_str!("fragments/limine_menu.sh"),
            ]
            .concat(),
            Bootloader::Refind => include_str!("fragments/refind.sh").into(),
        }
    }

    pub(crate) fn finish_iso(self) -> &'static str {
        if self.is_bios && self.bootloader == Bootloader::Limine {
            "limine bios-install \"$ISO\"\n"
        } else {
            ""
        }
    }
}

/// The arguments of xorriso to start BIOS machines.
pub(crate) fn bios_arguments(bootloader: Bootloader) -> Option<&'static str> {
    match bootloader {
        Bootloader::Grub => Some(
            "-b boot/grub/i386-pc/eltorito.img -no-emul-boot -boot-load-size 4 -boot-info-table \
             --grub2-boot-info --grub2-mbr /usr/lib/grub/i386-pc/boot_hybrid.img",
        ),
        Bootloader::Limine => Some(
            "-b boot/limine/limine-bios-cd.bin -no-emul-boot -boot-load-size 4 -boot-info-table",
        ),
        Bootloader::Refind => None,
    }
}

pub(crate) fn uefi_image(bootloader: Bootloader) -> &'static str {
    match bootloader {
        Bootloader::Grub => "boot/grub/efiboot.img",
        Bootloader::Limine => "boot/limine/limine-uefi-cd.bin",
        Bootloader::Refind => "boot/refind/efiboot.img",
    }
}
