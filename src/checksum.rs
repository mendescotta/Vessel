// SPDX-License-Identifier: GPL-3.0-or-later
//! A checksum of what a script and its folder consist of. The launcher makes the same one of
//! its copy (`list` in `packaging/vessel-run-build`), so a change of the format is one in both.
use crate::assets;
use crate::error::Error;
use crate::output::SCRIPT;
use gtk::glib::{Checksum, ChecksumType};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use vessel_core::script::{HOOK, OVERLAY};

const BUFFER_BYTES: usize = 64 * 1024;
const MODE: u32 = 0o7777;

/// The files by their path, and the kind, mode and target of what is in the overlay.
#[derive(Default)]
struct Listing {
    files: BTreeMap<Vec<u8>, String>,
    overlay: BTreeSet<Vec<u8>>,
}

/// Takes the script and the dracut module from memory, because other programs can write to
/// `folder`. The overlay and the hook are only there.
pub fn of(folder: &Path, script: &str) -> Result<String, Error> {
    let mut listing = Listing::default();
    listing.add_file(Path::new(SCRIPT), script.as_bytes())?;
    for asset in assets::ALL {
        let name = Path::new(assets::FOLDER).join(asset.name);
        listing.add_file(&name, asset.text.as_bytes())?;
    }
    for name in [HOOK, OVERLAY].map(PathBuf::from) {
        let path = folder.join(&name);
        let is_folder = name == Path::new(OVERLAY);
        match fs::symlink_metadata(&path) {
            Ok(metadata) if is_folder && metadata.is_dir() => listing.add_overlay(folder, &name)?,
            Ok(metadata) if !is_folder && metadata.is_file() => listing.add(folder, &name)?,
            // The launcher refuses a link here: root would follow it.
            Ok(_) => return Err(unsupported(&path)),
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(Error::file(&path)(error)),
        }
    }
    listing.checksum().map_err(Error::file(folder))
}

impl Listing {
    fn add_overlay(&mut self, folder: &Path, name: &Path) -> Result<(), Error> {
        let path = folder.join(name);
        let metadata = fs::symlink_metadata(&path).map_err(Error::file(&path))?;
        let kind = metadata.file_type();
        let mut target = PathBuf::new();
        let letter = if kind.is_dir() {
            for entry in fs::read_dir(&path).map_err(Error::file(&path))? {
                let entry = entry.map_err(Error::file(&path))?;
                self.add_overlay(folder, &name.join(entry.file_name()))?;
            }
            'd'
        } else if kind.is_symlink() {
            target = fs::read_link(&path).map_err(Error::file(&path))?;
            'l'
        } else if kind.is_file() {
            self.add(folder, name)?;
            'f'
        } else {
            return Err(unsupported(&path));
        };
        let mode = metadata.permissions().mode() & MODE;
        let mut line = format!("{letter} {mode:o} ").into_bytes();
        line.extend(name.as_os_str().as_bytes());
        line.extend(b"//");
        line.extend(target.as_os_str().as_bytes());
        self.overlay.insert(line);
        Ok(())
    }

    fn add(&mut self, folder: &Path, name: &Path) -> Result<(), Error> {
        let path = folder.join(name);
        let file = File::open(&path).map_err(Error::file(&path))?;
        self.add_file(name, file)
    }

    fn add_file(&mut self, name: &Path, content: impl Read) -> Result<(), Error> {
        let sum = sum(content).map_err(Error::file(name))?;
        let name = [b"./", name.as_os_str().as_bytes()].concat();
        self.files.insert(name, sum);
        Ok(())
    }

    fn checksum(self) -> io::Result<String> {
        let mut text = Vec::new();
        for line in self.overlay {
            text.extend(line);
            text.push(0);
        }
        for (name, sum) in self.files {
            text.extend(sum.as_bytes());
            text.extend(b"  ");
            text.extend(name);
            text.push(0);
        }
        sum(text.as_slice())
    }
}

fn sum(mut content: impl Read) -> io::Result<String> {
    let no_sha256 = || io::Error::from(ErrorKind::Unsupported);
    let mut checksum = Checksum::new(ChecksumType::Sha256).ok_or_else(no_sha256)?;
    let mut buffer = vec![0; BUFFER_BYTES];
    loop {
        match content.read(&mut buffer) {
            Ok(0) => return checksum.string().ok_or_else(no_sha256),
            Ok(count) => checksum.update(buffer.get(..count).unwrap_or_default()),
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
}

fn unsupported(path: &Path) -> Error {
    let message = "a build can't use a link or a special file here";
    Error::file(path)(io::Error::new(ErrorKind::InvalidInput, message))
}
