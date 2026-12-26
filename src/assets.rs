// SPDX-License-Identifier: GPL-3.0-or-later
//! The dracut module of the live image, which the script needs next to it.

pub(crate) struct Asset {
    pub(crate) name: &'static str,
    pub(crate) text: &'static str,
}

/// The folder of the module in the output.
pub(crate) const FOLDER: &str = "vmklive";

macro_rules! assets {
    ($($name:literal)+) => {
        &[$(Asset {
            name: $name,
            text: include_str!(concat!("../assets/vmklive/", $name)),
        },)+]
    };
}

pub(crate) const ALL: &[Asset] = assets!(
    "59-mtd.rules"
    "61-mtd.rules"
    "COPYING"
    "accessibility.sh"
    "adduser.sh"
    "display-manager-autologin.sh"
    "getty-serial.sh"
    "locale.sh"
    "machine-id.sh"
    "module-setup.sh"
    "mtd.sh"
    "nomodeset.sh"
);
