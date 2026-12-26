// SPDX-License-Identifier: GPL-3.0-or-later
//! The components a profile chooses from.
use serde::{Deserialize, Serialize};

/// An enum whose values have a name in profiles and a label in the window.
macro_rules! options {
    ($name:ident { $($value:ident => $id:literal, $label:literal;)+ }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $name {
            $(#[serde(rename = $id)] $value,)+
        }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$value,)+];

            pub fn id(self) -> &'static str {
                match self { $(Self::$value => $id,)+ }
            }

            pub fn label(self) -> &'static str {
                match self { $(Self::$value => $label,)+ }
            }
        }
    };
}

options!(Init {
    Runit => "runit", "runit";
    Dinit => "dinit", "dinit";
});

options!(Userland {
    Gnu => "gnu", "GNU coreutils";
});

options!(Arch {
    X86_64 => "x86_64", "glibc";
    X86_64Musl => "x86_64-musl", "musl";
});

options!(Bootloader {
    Grub => "grub", "GRUB";
    Limine => "limine", "Limine";
    Refind => "refind", "rEFInd";
});

options!(Desktop {
    Gnome => "gnome", "GNOME";
    Cosmic => "cosmic", "COSMIC";
    Cinnamon => "cinnamon", "Cinnamon";
    Xfce => "xfce", "Xfce";
    Budgie => "budgie", "Budgie";
    Kde => "kde", "KDE Plasma";
});

options!(DisplayManager {
    None => "none", "None (console login)";
    Lightdm => "lightdm", "LightDM";
    Sddm => "sddm", "SDDM";
    Gdm => "gdm", "GDM";
    CosmicGreeter => "cosmic-greeter", "COSMIC Greeter";
});

options!(Preset {
    Voidlab => "voidlab", "voidlab (local overlay repo)";
    Nonfree => "nonfree", "nonfree";
    Multilib => "multilib", "multilib";
});

impl Bootloader {
    /// Those that the window offers. Limine needs more testing, but works in profiles.
    pub const OFFERED: [Self; 2] = [Self::Grub, Self::Refind];

    /// All of them boot UEFI machines.
    pub fn boots_bios(self) -> bool {
        self != Self::Refind
    }
}
