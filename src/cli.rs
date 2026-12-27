// SPDX-License-Identifier: GPL-3.0-or-later
use crate::error::Error;
use crate::{files, output, voidlab};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

const USAGE: &str = "usage: vessel --generate <profile.toml> --out <dir>";

/// Generates a script without a window, if the arguments ask for that. Returns the exit
/// status.
pub fn run(arguments: &[OsString]) -> Option<u8> {
    let after = |option: &str| {
        let index = arguments.iter().position(|argument| argument == option);
        index.map(|index| arguments.get(index + 1).map(OsString::as_os_str))
    };
    let profile = after("--generate")?;
    let (Some(profile), Some(folder)) = (profile, after("--out").flatten()) else {
        eprintln!("{USAGE}");
        return Some(2);
    };
    Some(match generate(profile, folder) {
        Ok(script) => {
            println!("{}", script.display());
            0
        }
        // These errors name their file.
        Err(error @ Error::File { .. }) => {
            eprintln!("vessel: {error}");
            1
        }
        Err(error) => {
            eprintln!("vessel: {}: {error}", Path::new(profile).display());
            1
        }
    })
}

fn generate(profile: &OsStr, folder: &OsStr) -> Result<PathBuf, Error> {
    let checked = files::check(files::load(profile.as_ref())?);
    let valid = checked.valid().ok_or_else(|| Error::invalid(&checked))?;
    Ok(output::save(valid, folder.as_ref(), &voidlab())?.script)
}
