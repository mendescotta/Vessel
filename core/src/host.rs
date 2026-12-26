// SPDX-License-Identifier: GPL-3.0-or-later
//! A profile for an image like a running system.
use crate::Profile;
use crate::contents::{required_packages, services};
use crate::option::{Arch, Bootloader, Desktop, DisplayManager, Init, Preset};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

const DESKTOPS: [(&str, Desktop); 6] = [
    ("gnome", Desktop::Gnome),
    ("cosmic-desktop", Desktop::Cosmic),
    ("cinnamon", Desktop::Cinnamon),
    ("xfce4", Desktop::Xfce),
    ("budgie-desktop", Desktop::Budgie),
    ("kde-plasma", Desktop::Kde),
];
const LOGINS: [DisplayManager; 4] = [
    DisplayManager::Lightdm,
    DisplayManager::Sddm,
    DisplayManager::Gdm,
    DisplayManager::CosmicGreeter,
];

/// What is known of the system. `None` could not be read.
#[derive(Debug, Clone, Default)]
pub struct Host {
    pub hostname: Option<String>,
    pub is_dinit: bool,
    pub services: Option<Vec<String>>,
    pub has_refind: bool,
    /// The files of xbps.d that count.
    pub repositories: Option<Vec<String>>,
    /// `xbps-query -l`
    pub installed: Option<String>,
    /// `xbps-query -m`
    pub chosen: Option<String>,
}

/// The kind of a configured repository.
enum Source {
    Official(Arch),
    Preset(Preset),
    Custom,
}

impl Host {
    /// The profile, and what is missing in it. `voidlab` is the place of that
    /// repository preset, or empty.
    pub fn profile(&self, voidlab: &str) -> (Profile, Vec<String>) {
        let mut warnings = Vec::new();
        let mut warn = |text: &str| warnings.push(text.into());
        let mut profile = Profile::default();
        let hostname = self.hostname.as_deref().unwrap_or_default().trim();
        if hostname.is_empty() {
            warn("couldn't read /etc/hostname; using the default name");
            profile.name = "host-snapshot".into();
        } else {
            profile.live.hostname = hostname.into();
            profile.name = format!("{hostname}-snapshot");
        }
        if self.installed.is_none() {
            warn("couldn't list installed packages (xbps-query -l failed)");
        }
        if self.services.is_none() {
            warn("couldn't read the enabled services; no services carried over");
        }
        if self.repositories.is_none() {
            warn(
                "couldn't read /etc/xbps.d or /usr/share/xbps.d; using the official repository \
                 only",
            );
        }
        if self.chosen.is_none() {
            warn("couldn't list manually installed packages (xbps-query -m failed)");
        }
        self.add_components(&mut profile);
        if let Some(login) = self.login()
            && profile.desktops.is_empty()
        {
            let login = login.label();
            warn(&format!(
                "{login} is enabled but no known desktop is installed; leaving it out"
            ));
        }
        self.add_repositories(&mut profile, voidlab);
        // What the components bring along is not an extra.
        let required = required_packages(&profile);
        let chosen = self.chosen.as_deref().unwrap_or_default().lines();
        let chosen = chosen.map(package_name).filter(|name| !name.is_empty());
        let mut extra: Vec<String> = chosen.map(String::from).collect();
        extra.retain(|name| !required.contains(name));
        profile.packages.extra = extra;
        let mut enabled = self.services.clone().unwrap_or_default();
        let known = services(&profile);
        enabled.retain(|name| !known.contains(name));
        profile.services.enable = enabled;
        (profile, warnings)
    }

    fn add_components(&self, profile: &mut Profile) {
        profile.init = if self.is_dinit {
            Init::Dinit
        } else {
            Init::Runit
        };
        if self.has_refind || self.has_package("refind") {
            profile.bootloaders = [Bootloader::Refind, Bootloader::Grub].into();
        }
        let desktops = DESKTOPS.iter();
        let desktops = desktops.filter(|(package, _)| self.has_package(package));
        profile.desktops = desktops.map(|(_, desktop)| *desktop).collect();
        if let Some(login) = self.login()
            && !profile.desktops.is_empty()
        {
            profile.display_manager = login;
        }
    }

    fn add_repositories(&self, profile: &mut Profile, voidlab: &str) {
        let repositories = &mut profile.repos;
        let lines = self
            .repositories
            .iter()
            .flatten()
            .flat_map(|text| text.lines());
        for line in lines {
            let Some(place) = line.trim().strip_prefix("repository=") else {
                continue;
            };
            let place = place.trim().trim_end_matches('/');
            if place.is_empty() {
                continue;
            }
            match classify(place, voidlab) {
                Source::Official(arch) => profile.arch = arch,
                Source::Preset(preset) if !repositories.presets.contains(&preset) => {
                    repositories.presets.push(preset);
                }
                Source::Custom if !repositories.custom.iter().any(|other| other == place) => {
                    repositories.custom.push(place.into());
                }
                _ => {}
            }
        }
        profile.add_required_presets();
    }

    fn has_package(&self, name: &str) -> bool {
        let list = self.installed.as_deref().unwrap_or_default();
        let mut packages = list
            .lines()
            .filter_map(|line| line.split_whitespace().nth(1));
        packages.any(|package| package_name(package) == name)
    }

    fn login(&self) -> Option<DisplayManager> {
        let services = self.services.as_ref()?;
        let is_enabled = |login: &DisplayManager| services.iter().any(|name| name == login.id());
        LOGINS.into_iter().find(is_enabled)
    }
}

fn classify(place: &str, voidlab: &str) -> Source {
    if place == voidlab.trim_end_matches('/') || place.ends_with("/Projects/voidlab/voidlab/repo") {
        return Source::Preset(Preset::Voidlab);
    }
    let Some((_, repository)) = place.rsplit_once("/current") else {
        return Source::Custom;
    };
    match repository {
        "" => Source::Official(Arch::X86_64),
        "/musl" => Source::Official(Arch::X86_64Musl),
        "/nonfree" | "/musl/nonfree" => Source::Preset(Preset::Nonfree),
        "/multilib" | "/multilib/nonfree" => Source::Preset(Preset::Multilib),
        _ => Source::Custom,
    }
}

/// The name in `name-version_revision`.
fn package_name(package: &str) -> &str {
    let package = package.trim();
    match package.rsplit_once('-') {
        Some((name, version)) if version.contains('_') => name,
        _ => package,
    }
}
