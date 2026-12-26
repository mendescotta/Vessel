// SPDX-License-Identifier: GPL-3.0-or-later
//! The packages and services that the choices of a profile lead to.
use crate::Profile;
use crate::option::{Desktop, DisplayManager, Init};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

const INITRAMFS: &[&str] = &[
    "dracut",
    "binutils",
    "xz",
    "device-mapper",
    "dhclient",
    "dracut-network",
    "openresolv",
];
const GRAPHICAL: &[&str] = &[
    "dbus",
    "elogind",
    "polkit",
    "NetworkManager",
    "xorg-minimal",
    "xorg-fonts",
    "mesa-dri",
    "pipewire",
    "wireplumber",
    "xdg-user-dirs",
];
const SERVICES: &[&str] = &["agetty-tty1", "agetty-tty2", "dhcpcd"];
const GRAPHICAL_SERVICES: &[&str] = &["dbus", "elogind", "NetworkManager"];

/// The packages of the init system, or those that the profile has in their place.
pub fn base_packages(profile: &Profile) -> Vec<String> {
    if !profile.packages.base.is_empty() {
        return profile.packages.base.clone();
    }
    owned(match profile.init {
        Init::Runit => &["base-system"],
        Init::Dinit => &["base-system-dinit", "dinit-void"],
    })
}

/// What the choices need, in the order of installation.
pub fn required_packages(profile: &Profile) -> Vec<String> {
    let mut packages = Vec::from([profile.kernel.clone()]);
    packages.extend(base_packages(profile));
    packages.extend(owned(INITRAMFS));
    if !profile.desktops.is_empty() && profile.packages.desktop.is_empty() {
        packages.extend(owned(GRAPHICAL));
        let desktops = profile.desktops.iter();
        packages.extend(desktops.map(|desktop| desktop_package(*desktop).into()));
    } else if !profile.desktops.is_empty() {
        packages.extend(profile.packages.desktop.iter().cloned());
    }
    packages.extend(owned(login_packages(profile.display_manager)));
    without_repetition(packages)
}

pub fn packages(profile: &Profile) -> Vec<String> {
    let mut packages = required_packages(profile);
    packages.extend(profile.packages.extra.iter().cloned());
    without_repetition(packages)
}

pub fn services(profile: &Profile) -> Vec<String> {
    let mut services = owned(SERVICES);
    let is_graphical = !profile.desktops.is_empty();
    if is_graphical {
        services.extend(owned(GRAPHICAL_SERVICES));
    }
    let login = profile.display_manager;
    if login != DisplayManager::None {
        services.push(login.id().into());
    }
    services.extend(profile.services.enable.iter().cloned());
    let mut services = without_repetition(services);
    // NetworkManager has its own DHCP client, and reports no connection with another.
    services.retain(|service| {
        !profile.services.disable.contains(service) && !(is_graphical && service == "dhcpcd")
    });
    services
}

pub(crate) fn without_repetition(names: Vec<String>) -> Vec<String> {
    let mut unique = Vec::with_capacity(names.len());
    for name in names {
        if !unique.contains(&name) {
            unique.push(name);
        }
    }
    unique
}

fn desktop_package(desktop: Desktop) -> &'static str {
    match desktop {
        Desktop::Gnome => "gnome-core",
        Desktop::Cosmic => "cosmic-desktop",
        Desktop::Cinnamon => "cinnamon",
        Desktop::Xfce => "xfce-core",
        Desktop::Budgie => "budgie-desktop",
        Desktop::Kde => "kde-plasma",
    }
}

fn login_packages(login: DisplayManager) -> &'static [&'static str] {
    match login {
        DisplayManager::None => &[],
        DisplayManager::Lightdm => &["lightdm", "lightdm-gtk3-greeter"],
        DisplayManager::Sddm => &["sddm"],
        DisplayManager::Gdm => &["gdm"],
        DisplayManager::CosmicGreeter => &["cosmic-greeter"],
    }
}

fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(ToString::to_string).collect()
}
