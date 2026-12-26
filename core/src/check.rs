// SPDX-License-Identifier: GPL-3.0-or-later
//! What is wrong with a profile. A script is only generated from a valid one.
use crate::Profile;
use crate::bootloader::{Owners, duties};
use crate::contents::required_packages;
use crate::option::{Arch, Bootloader, Desktop, DisplayManager, Init, Preset};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

const MAX_LOGLEVEL: u8 = 8;
const MAX_HOSTNAME: usize = 63;
const MAX_USER: usize = 32;

/// The part of a profile that an issue is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Name,
    Kernel,
    Bootloaders,
    Repositories,
    Desktops,
    DisplayManager,
    Packages,
    Services,
    Live,
    Overlay,
    Hook,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    /// Without errors a profile is valid; the rest are warnings.
    pub is_error: bool,
    pub field: Field,
    pub message: String,
}

/// Whether the files that a profile names exist.
#[derive(Debug, Clone, Copy, Default)]
pub struct Found {
    pub overlay: bool,
    pub hook: bool,
}

/// A profile with everything that is wrong with it.
#[derive(Debug, Clone)]
pub struct Checked {
    profile: Profile,
    issues: Vec<Issue>,
}

/// A profile without errors.
#[derive(Debug, Clone, Copy)]
pub struct ValidProfile<'a>(&'a Profile);

impl<'a> ValidProfile<'a> {
    pub fn get(self) -> &'a Profile {
        self.0
    }
}

impl Checked {
    pub fn new(profile: Profile, found: Found) -> Self {
        let mut issues = Issues::default();
        issues.check_base(&profile);
        issues.check_bootloaders(&profile);
        issues.check_packages(&profile);
        if profile.vanilla {
            issues.check_vanilla(&profile);
        }
        issues.check_repositories(&profile);
        issues.check_login(&profile);
        issues.check_lists(&profile);
        issues.check_live(&profile);
        issues.check_files(&profile, found);
        issues.add_warnings(&profile);
        let issues = issues.0;
        Self { profile, issues }
    }

    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    pub fn issues(&self) -> &[Issue] {
        &self.issues
    }

    pub fn valid(&self) -> Option<ValidProfile<'_>> {
        let has_error = self.issues.iter().any(|issue| issue.is_error);
        (!has_error).then_some(ValidProfile(&self.profile))
    }
}

#[derive(Default)]
struct Issues(Vec<Issue>);

impl Issues {
    fn error(&mut self, field: Field, message: impl Into<String>) {
        self.0.push(Issue {
            is_error: true,
            field,
            message: message.into(),
        });
    }

    fn warn(&mut self, field: Field, message: impl Into<String>) {
        self.0.push(Issue {
            is_error: false,
            field,
            message: message.into(),
        });
    }

    fn check_base(&mut self, profile: &Profile) {
        if profile.name.trim().is_empty() {
            self.error(Field::Name, "give the profile a name");
        }
        let has_multilib = profile.repos.presets.contains(&Preset::Multilib);
        if profile.arch == Arch::X86_64Musl && has_multilib {
            let message = "the multilib repository does not exist for musl";
            self.error(Field::Repositories, message);
        }
        let kernel = &profile.kernel;
        if !is_word(kernel) {
            let message = format!("kernel package {kernel:?} must be a single package name");
            self.error(Field::Kernel, message);
        } else if is_option(kernel) {
            let message = format!("kernel package {kernel:?} can't start with '-'");
            self.error(Field::Kernel, message);
        }
    }

    fn check_bootloaders(&mut self, profile: &Profile) {
        let bootloaders = &profile.bootloaders;
        for (index, bootloader) in bootloaders.iter().enumerate() {
            if bootloaders
                .iter()
                .take(index)
                .any(|other| other == bootloader)
            {
                let message = format!("{} is listed twice", bootloader.label());
                self.error(Field::Bootloaders, message);
            }
        }
        let covers_bios = profile.uefi_only || Owners::of(profile).bios.is_some();
        if !bootloaders.is_empty() && !covers_bios {
            let message =
                "no bootloader covers BIOS (add GRUB or Limine, or make the ISO UEFI-only)";
            self.error(Field::Bootloaders, message);
        }
    }

    fn check_packages(&mut self, profile: &Profile) {
        for preset in profile.required_presets() {
            if !profile.repos.presets.contains(preset) {
                let (init, preset) = (profile.init.label(), preset.id());
                let message = format!("{init} needs the {preset} repository");
                self.error(Field::Repositories, message);
            }
        }
        let base = &profile.packages.base;
        let has_boot_services = base.iter().any(|package| package == "dinit-void");
        if !base.is_empty() && profile.init == Init::Dinit && !has_boot_services {
            let message = "explicit Dinit base packages must include dinit-void for boot services";
            self.error(Field::Packages, message);
        }
        if !profile.packages.desktop.is_empty() && profile.desktops.is_empty() {
            let message = "explicit desktop packages need a selected desktop preset";
            self.error(Field::Packages, message);
        }
    }

    fn check_vanilla(&mut self, profile: &Profile) {
        if !profile.desktops.is_empty() {
            let message = "a vanilla ISO currently supports a console image only; desktop \
                 presets include optional packages";
            self.error(Field::Desktops, message);
        }
        let required = profile.required_presets();
        let mut presets = profile.repos.presets.iter();
        if presets.any(|preset| !required.contains(preset)) || !profile.repos.custom.is_empty() {
            let message = "vanilla builds use only official Void repositories and those required \
                 by the init";
            self.error(Field::Repositories, message);
        }
        let packages = &profile.packages;
        let mut lists = [
            &packages.base,
            &packages.desktop,
            &packages.extra,
            &packages.exclude,
        ]
        .into_iter();
        if lists.any(|list| !list.is_empty()) {
            let message = "vanilla builds cannot add or exclude packages";
            self.error(Field::Packages, message);
        }
    }

    fn check_repositories(&mut self, profile: &Profile) {
        for place in &profile.repos.custom {
            if !is_word(place) {
                let message = format!("repository {place:?} must be a single URL or path");
                self.error(Field::Repositories, message);
            } else if is_option(place) {
                let message = format!("repository {place:?} can't start with '-'");
                self.error(Field::Repositories, message);
            }
        }
    }

    fn check_login(&mut self, profile: &Profile) {
        let (login, desktops) = (profile.display_manager, &profile.desktops);
        if login != DisplayManager::None && desktops.is_empty() {
            let message = format!("{} needs at least one desktop", login.label());
            self.error(Field::DisplayManager, message);
        }
        if login == DisplayManager::Gdm && !desktops.contains(&Desktop::Gnome) {
            let message = "GDM requires the GNOME desktop";
            self.error(Field::DisplayManager, message);
        }
        if login == DisplayManager::CosmicGreeter && !desktops.contains(&Desktop::Cosmic) {
            let message = "COSMIC Greeter requires the COSMIC desktop";
            self.error(Field::DisplayManager, message);
        }
    }

    fn check_lists(&mut self, profile: &Profile) {
        let (packages, services) = (&profile.packages, &profile.services);
        for (field, list) in [
            (Field::Packages, &packages.base),
            (Field::Packages, &packages.desktop),
            (Field::Packages, &packages.extra),
            (Field::Packages, &packages.exclude),
            (Field::Services, &services.enable),
            (Field::Services, &services.disable),
        ] {
            for name in list {
                if !is_word(name) {
                    let message = format!("{name:?} must be a single name without spaces");
                    self.error(field, message);
                } else if is_option(name) {
                    self.error(field, format!("{name:?} can't start with '-'"));
                } else if field == Field::Services && !is_file_name(name) {
                    self.error(field, format!("service {name:?} can't be a path"));
                }
            }
        }
        let required = required_packages(profile);
        for package in &packages.exclude {
            if required.contains(package) {
                let message = format!("{package} can't be excluded: the chosen options need it");
                self.error(Field::Packages, message);
            }
        }
    }

    fn check_live(&mut self, profile: &Profile) {
        let live = &profile.live;
        if live.loglevel > MAX_LOGLEVEL {
            let message = "kernel console loglevel must be between 0 and 8";
            self.error(Field::Live, message);
        }
        if !is_hostname(&live.hostname) {
            let message = format!(
                "hostname {:?} must be 1-63 letters, digits or '-', not starting or ending with \
                 '-'",
                live.hostname
            );
            self.error(Field::Live, message);
        }
        if !is_user(&live.user) {
            let message = format!("user name {:?} must match [a-z_][a-z0-9_-]*", live.user);
            self.error(Field::Live, message);
        }
        let password = live.root_password.as_deref();
        if password.is_some_and(|text| text.is_empty() || text.contains(['\n', '\r', '\0'])) {
            let message = "root password must be nonempty and contain no newline or NUL";
            self.error(Field::Live, message);
        }
        for (name, value, others) in [
            ("locale", &live.locale, "_.@-"),
            ("keymap", &live.keymap, "_.+-"),
            ("timezone", &live.timezone, "_+-/"),
        ] {
            if !is_setting(value, others) {
                let message =
                    format!("{name} {value:?} must be letters, digits or any of {others}");
                self.error(Field::Live, message);
            }
        }
    }

    fn check_files(&mut self, profile: &Profile, found: Found) {
        if let Some(folder) = &profile.overlay_dir
            && !found.overlay
        {
            let message = format!("overlay folder {folder} does not exist");
            self.error(Field::Overlay, message);
        }
        if let Some(script) = &profile.post_rootfs_hook
            && !found.hook
        {
            let message = format!("hook script {script} does not exist");
            self.error(Field::Hook, message);
        }
    }

    fn add_warnings(&mut self, profile: &Profile) {
        if profile.bootloaders.is_empty() {
            let message = "no bootloader selected: the ISO will not boot on its own";
            self.warn(Field::Bootloaders, message);
        }
        let duties = duties(profile);
        let owner = Owners::of(profile).uefi.map(Bootloader::label);
        for bootloader in &profile.bootloaders {
            if !duties.iter().any(|duty| duty.bootloader == *bootloader) {
                let (name, owner) = (bootloader.label(), owner.unwrap_or_default());
                let message = format!("{name} is unused: {owner} already covers its firmware");
                self.warn(Field::Bootloaders, message);
            }
        }
        if !profile.desktops.is_empty() && profile.display_manager == DisplayManager::None {
            let message =
                "desktops are selected but no display manager: you'll log in on the console";
            self.warn(Field::DisplayManager, message);
        }
    }
}

fn is_word(text: &str) -> bool {
    !text.is_empty() && !text.chars().any(char::is_whitespace)
}

/// The script puts these into patterns and paths. Nothing may have a meaning there.
fn is_setting(text: &str, others: &str) -> bool {
    let is_valid = |c: char| c.is_ascii_alphanumeric() || others.contains(c);
    text.starts_with(|c: char| c.is_ascii_alphanumeric()) && text.chars().all(is_valid)
}

fn is_file_name(text: &str) -> bool {
    !text.contains('/') && !matches!(text, "." | "..")
}

/// Whether a command would take it as an option.
fn is_option(text: &str) -> bool {
    text.starts_with('-')
}

fn is_hostname(name: &str) -> bool {
    let is_valid = |c: char| c.is_ascii_alphanumeric() || c == '-';
    (1..=MAX_HOSTNAME).contains(&name.len())
        && name.chars().all(is_valid)
        && !name.starts_with('-')
        && !name.ends_with('-')
}

fn is_user(name: &str) -> bool {
    let is_first = |c: char| c.is_ascii_lowercase() || c == '_';
    let is_valid = |c: char| is_first(c) || c.is_ascii_digit() || c == '-';
    name.len() <= MAX_USER && name.starts_with(is_first) && name.chars().all(is_valid)
}
