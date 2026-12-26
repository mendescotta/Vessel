// SPDX-License-Identifier: GPL-3.0-or-later
use crate::Profile;
use crate::contents::without_repetition;
use crate::option::{Arch, Preset};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

const OFFICIAL: &str = "https://repo-default.voidlinux.org/current";

/// The repositories in order of priority. `voidlab` is the place of that preset, or
/// empty.
pub fn list(profile: &Profile, voidlab: &str) -> Vec<String> {
    let official = match profile.arch {
        Arch::X86_64 => OFFICIAL.into(),
        Arch::X86_64Musl => format!("{OFFICIAL}/musl"),
    };
    let presets = &profile.repos.presets;
    let mut places = profile.repos.custom.clone();
    for preset in presets {
        match preset {
            Preset::Voidlab if voidlab.is_empty() => {}
            Preset::Voidlab => places.push(voidlab.into()),
            Preset::Nonfree => places.push(format!("{official}/nonfree")),
            Preset::Multilib => {
                places.push(format!("{official}/multilib"));
                if presets.contains(&Preset::Nonfree) {
                    places.push(format!("{official}/multilib/nonfree"));
                }
            }
        }
    }
    places.push(official);
    without_repetition(places)
}
