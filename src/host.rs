// SPDX-License-Identifier: GPL-3.0-or-later
use crate::error::Error;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use vessel_core::host::Host;

const DINIT: &str = "etc/dinit.d/boot.d";
const RUNIT: &str = "var/service";
const REFIND: [&str; 2] = [
    "boot/refind_linux.conf",
    "boot/efi/EFI/refind/refind_x64.efi",
];
/// The files in the later folder count instead of those with the same name in the other.
const REPOSITORIES: [&str; 2] = ["usr/share/xbps.d", "etc/xbps.d"];

/// Reads what the running system consists of.
pub fn read() -> Host {
    Host {
        installed: list_packages("-l"),
        chosen: list_packages("-m"),
        ..read_files(Path::new("/"))
    }
}

/// The part of [`read`] that is in files below `root`.
pub fn read_files(root: &Path) -> Host {
    let is_dinit = root.join(DINIT).exists();
    let services = if is_dinit { DINIT } else { RUNIT };
    Host {
        hostname: fs::read_to_string(root.join("etc/hostname")).ok(),
        is_dinit,
        services: names(&root.join(services)),
        has_refind: REFIND.iter().any(|path| root.join(path).exists()),
        repositories: read_repositories(root),
        ..Host::default()
    }
}

/// Whether a configured repository has the package.
pub fn has_package(name: &str) -> Result<bool, Error> {
    let mut command = Command::new("xbps-query");
    command.arg("-R").arg(name);
    command.stdout(Stdio::null()).stderr(Stdio::null());
    let status = command.status().map_err(|source| Error::Start {
        program: "xbps-query".into(),
        source,
    })?;
    Ok(status.success())
}

fn list_packages(option: &str) -> Option<String> {
    let output = Command::new("xbps-query").arg(option).output().ok()?;
    let is_success = output.status.success();
    is_success.then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

fn read_repositories(root: &Path) -> Option<Vec<String>> {
    let mut files = BTreeMap::new();
    let mut is_read = false;
    for folder in REPOSITORIES.map(|folder| root.join(folder)) {
        let Some(names) = names(&folder) else {
            continue;
        };
        is_read = true;
        for name in names.into_iter().filter(|name| name.ends_with(".conf")) {
            files.insert(name.clone(), folder.join(name));
        }
    }
    let texts = files
        .values()
        .filter_map(|path| fs::read_to_string(path).ok());
    is_read.then(|| texts.collect())
}

fn names(folder: &Path) -> Option<Vec<String>> {
    let entries = fs::read_dir(folder).ok()?.flatten();
    let names = entries.filter_map(|entry| entry.file_name().into_string().ok());
    let mut names: Vec<_> = names.collect();
    names.sort();
    Some(names)
}
