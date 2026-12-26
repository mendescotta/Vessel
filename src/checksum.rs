// SPDX-License-Identifier: GPL-3.0-or-later
//! A checksum of the files that a script needs, made while they are saved: other programs can
//! change the folder afterwards. The launcher makes the same one of its copy (`list` in
//! `packaging/vessel-run-build`), so a change of the format is one in both.
use crate::error::Error;
use gtk::glib::{Checksum, ChecksumType};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, Permissions};
use std::io::{self, ErrorKind, Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt, symlink};
use std::path::Path;

const BUFFER_BYTES: usize = 64 * 1024;
const MODE: u32 = 0o7777;

/// The files by their path, and the kind, mode and target of what is in the overlay. The
/// names are those in the saved folder.
#[derive(Default)]
pub struct Listing {
    files: BTreeMap<Vec<u8>, String>,
    overlay: BTreeSet<Vec<u8>>,
}

impl Listing {
    pub fn add_text(&mut self, name: &Path, text: &str) -> Result<(), Error> {
        let sum = copy(text.as_bytes(), &mut io::sink()).map_err(Error::file(name))?;
        self.insert(name, sum);
        Ok(())
    }

    /// Reads a file once, and writes what it reads to `target` if there is one. Returns the
    /// permissions.
    pub fn add_file(
        &mut self,
        name: &Path,
        source: &Path,
        target: Option<&Path>,
    ) -> Result<Permissions, Error> {
        let metadata = fs::symlink_metadata(source).map_err(Error::file(source))?;
        // A link to a file is fine to copy, but root would follow one that stays.
        let is_file = metadata.is_file() || (target.is_some() && source.is_file());
        if !is_file {
            return Err(unsupported(source));
        }
        let file = File::open(source).map_err(Error::file(source))?;
        let permissions = file.metadata().map_err(Error::file(source))?.permissions();
        let sum = match target {
            Some(target) => {
                let mut options = File::options();
                // Until it has its permissions, only the user can read it.
                options.write(true).create(true).truncate(true).mode(0o600);
                let mut output = options.open(target).map_err(Error::file(target))?;
                let sum = copy(file, &mut output).map_err(Error::file(source))?;
                let result = output.set_permissions(permissions.clone());
                result.map_err(Error::file(target))?;
                sum
            }
            None => copy(file, &mut io::sink()).map_err(Error::file(source))?,
        };
        self.insert(name, sum);
        Ok(permissions)
    }

    /// Reads a folder of the overlay in the same way.
    pub fn add_folder(
        &mut self,
        name: &Path,
        source: &Path,
        target: Option<&Path>,
    ) -> Result<(), Error> {
        let metadata = fs::symlink_metadata(source).map_err(Error::file(source))?;
        if target.is_none() && !metadata.is_dir() {
            return Err(unsupported(source));
        }
        let metadata = fs::metadata(source).map_err(Error::file(source))?;
        if let Some(target) = target {
            fs::create_dir_all(target).map_err(Error::file(target))?;
            let result = fs::set_permissions(target, metadata.permissions());
            result.map_err(Error::file(target))?;
        }
        self.insert_overlay('d', &metadata.permissions(), name, Path::new(""));
        for entry in fs::read_dir(source).map_err(Error::file(source))? {
            let entry = entry.map_err(Error::file(source))?;
            let (name, path) = (name.join(entry.file_name()), entry.path());
            let target = target.map(|target| target.join(entry.file_name()));
            let kind = entry.file_type().map_err(Error::file(&path))?;
            if kind.is_dir() {
                self.add_folder(&name, &path, target.as_deref())?;
            } else if kind.is_symlink() {
                self.add_link(&name, &path, target.as_deref())?;
            } else {
                let permissions = self.add_file(&name, &path, target.as_deref())?;
                self.insert_overlay('f', &permissions, &name, Path::new(""));
            }
        }
        Ok(())
    }

    pub fn checksum(self) -> Result<String, Error> {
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
        copy(text.as_slice(), &mut io::sink()).map_err(Error::file(Path::new("checksum")))
    }

    fn add_link(&mut self, name: &Path, path: &Path, target: Option<&Path>) -> Result<(), Error> {
        let destination = fs::read_link(path).map_err(Error::file(path))?;
        if let Some(target) = target {
            symlink(&destination, target).map_err(Error::file(target))?;
        }
        // Every link has this mode on Linux.
        self.insert_overlay('l', &Permissions::from_mode(0o777), name, &destination);
        Ok(())
    }

    fn insert(&mut self, name: &Path, sum: String) {
        let name = [b"./", name.as_os_str().as_bytes()].concat();
        self.files.insert(name, sum);
    }

    fn insert_overlay(&mut self, kind: char, mode: &Permissions, name: &Path, target: &Path) {
        let mut line = format!("{kind} {:o} ", mode.mode() & MODE).into_bytes();
        line.extend(name.as_os_str().as_bytes());
        line.extend(b"//");
        line.extend(target.as_os_str().as_bytes());
        self.overlay.insert(line);
    }
}

/// Copies to the end and returns the checksum of what it has read.
fn copy(mut source: impl Read, target: &mut impl Write) -> io::Result<String> {
    let no_sha256 = || io::Error::from(ErrorKind::Unsupported);
    let mut checksum = Checksum::new(ChecksumType::Sha256).ok_or_else(no_sha256)?;
    let mut buffer = vec![0; BUFFER_BYTES];
    loop {
        let count = match source.read(&mut buffer) {
            Ok(0) => return checksum.string().ok_or_else(no_sha256),
            Ok(count) => count,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        let read = buffer.get(..count).unwrap_or_default();
        checksum.update(read);
        target.write_all(read)?;
    }
}

fn unsupported(path: &Path) -> Error {
    let message = "a build can't use a link or a special file here";
    Error::file(path)(io::Error::new(ErrorKind::InvalidInput, message))
}
