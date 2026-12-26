// SPDX-License-Identifier: GPL-3.0-or-later
use crate::error::Error;
use std::fs::{self, OpenOptions, Permissions};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use vessel_core::Profile;
use vessel_core::check::{Checked, Found};

/// Reads a profile. The paths in it are relative to its folder.
pub fn load(path: &Path) -> Result<Profile, Error> {
    let text = fs::read_to_string(path).map_err(Error::file(path))?;
    let mut profile = Profile::parse(&text).map_err(Error::Profile)?;
    let folder = path.parent().unwrap_or(Path::new(""));
    let paths = [&mut profile.overlay_dir, &mut profile.post_rootfs_hook];
    for path in paths.into_iter().flatten() {
        *path = folder.join(&*path).to_string_lossy().into_owned();
    }
    Ok(profile)
}

/// Writes a profile. Only the user can read one with a password.
pub fn save(profile: &Profile, path: &Path) -> Result<(), Error> {
    let text = profile.to_toml();
    let text = text.map_err(|error| Error::Unwritable(error.to_string()))?;
    let mode = if profile.has_secret() { 0o600 } else { 0o644 };
    write(path, &text, mode)
}

pub fn check(profile: Profile) -> Checked {
    let is_present = |path: &Option<String>, is_right: fn(&Path) -> bool| {
        path.as_deref().is_some_and(|path| is_right(path.as_ref()))
    };
    let found = Found {
        overlay: is_present(&profile.overlay_dir, Path::is_dir),
        hook: is_present(&profile.post_rootfs_hook, Path::is_file),
    };
    Checked::new(profile, found)
}

/// Replaces a file in one step. Bash reads a script while it runs, so a script that is
/// being used must not change.
pub(crate) fn write(path: &Path, text: &str, mode: u32) -> Result<(), Error> {
    let temporary = create_beside(path, text, mode).map_err(Error::file(path))?;
    let result = fs::rename(&temporary, path).map_err(Error::file(path));
    if result.is_err() {
        // The first error is the one to report.
        let _ = fs::remove_file(&temporary);
    }
    result
}

/// Writes a new file next to `path`. Until it is complete, only the user can read it.
fn create_beside(path: &Path, text: &str, mode: u32) -> io::Result<PathBuf> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let name = path.file_name().ok_or(ErrorKind::InvalidInput)?;
    let (temporary, mut file) = loop {
        let mut hidden = std::ffi::OsString::from(".");
        hidden.push(name);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        hidden.push(format!(".{}.{number}.tmp", std::process::id()));
        let temporary = path.with_file_name(hidden);
        let mut options = OpenOptions::new();
        options.write(true).create_new(true).mode(0o600);
        match options.open(&temporary) {
            Ok(file) => break (temporary, file),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    };
    let written = file.write_all(text.as_bytes());
    let result = written.and_then(|()| file.set_permissions(Permissions::from_mode(mode)));
    if let Err(error) = result {
        // The first error is the one to report.
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }
    Ok(temporary)
}
