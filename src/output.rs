// SPDX-License-Identifier: GPL-3.0-or-later
//! The folder with the script, the profile and everything else the script needs.
use crate::assets;
use crate::checksum::Listing;
use crate::error::Error;
use crate::files;
use std::fs::{self, Permissions};
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use vessel_core::ValidProfile;
use vessel_core::option::Preset;
use vessel_core::script::{self, HOOK, OVERLAY};

const PROFILE: &str = "profile.toml";
const SCRIPT: &str = "build.sh";

#[derive(Debug)]
pub struct Saved {
    pub script: PathBuf,
    /// Of the bytes that were saved, for the launcher. It fails if an overlay or hook that
    /// was already in the folder is one that only `sudo ./build.sh` can use.
    pub checksum: Result<String, Error>,
}

/// Writes the folder, in place of what an earlier save has left there. Images and
/// scratch files stay.
pub fn save(valid: ValidProfile<'_>, folder: &Path, voidlab: &str) -> Result<Saved, Error> {
    let mut profile = valid.get().clone();
    if profile.repos.presets.contains(&Preset::Voidlab) && voidlab.is_empty() {
        return Err(Error::NoVoidlab);
    }
    create_folder(folder)?;
    let overlay = profile.overlay_dir.as_deref().map(Path::new);
    if let Some(source) = overlay {
        refuse_overlay_around(folder, source)?;
    }
    let hook = profile.post_rootfs_hook.as_deref().map(Path::new);
    refuse_replaced(folder, overlay, hook)?;
    let mut listing = Listing::default();
    save_assets(folder, &mut listing)?;
    let kept_overlay = save_overlay(overlay, folder, &mut listing)?;
    let kept_hook = save_hook(hook, folder, &mut listing)?;

    // The saved profile refers to the copies.
    profile.overlay_dir = overlay.map(|_| OVERLAY.into());
    profile.post_rootfs_hook = hook.map(|_| HOOK.into());
    files::save(&profile, &folder.join(PROFILE))?;
    let path = folder.join(SCRIPT);
    let mode = if profile.has_secret() { 0o700 } else { 0o755 };
    let script = script::generate(valid, voidlab);
    files::write(&path, &script, mode)?;
    listing.add_text(Path::new(SCRIPT), &script)?;
    let checksum = kept_overlay
        .and(kept_hook)
        .and_then(|()| listing.checksum());
    Ok(Saved {
        script: path,
        checksum,
    })
}

fn refuse_overlay_around(folder: &Path, overlay: &Path) -> Result<(), Error> {
    let overlay = overlay.canonicalize().map_err(Error::file(overlay))?;
    let folder = folder.canonicalize().map_err(Error::file(folder))?;
    if folder.starts_with(&overlay) {
        return Err(Error::OverlayAround(overlay));
    }
    Ok(())
}

/// Saving deletes these folders first, and with them a source inside.
fn refuse_replaced(
    folder: &Path,
    overlay: Option<&Path>,
    hook: Option<&Path>,
) -> Result<(), Error> {
    let folder = folder.canonicalize().map_err(Error::file(folder))?;
    let mut replaced = vec![folder.join(assets::FOLDER)];
    let target = folder.join(OVERLAY);
    if !overlay.is_some_and(|source| is_same(source, &target)) {
        replaced.push(target);
    }
    for source in overlay.into_iter().chain(hook) {
        let path = source.canonicalize().map_err(Error::file(source))?;
        if replaced.iter().any(|folder| path.starts_with(folder)) {
            return Err(Error::Replaced(path));
        }
    }
    Ok(())
}

fn save_assets(folder: &Path, listing: &mut Listing) -> Result<(), Error> {
    let folder = folder.join(assets::FOLDER);
    remove(&folder)?;
    create_folder(&folder)?;
    for asset in assets::ALL {
        let is_script = asset.name.ends_with(".sh");
        let mode = if is_script { 0o755 } else { 0o644 };
        files::write(&folder.join(asset.name), asset.text, mode)?;
        listing.add_text(&Path::new(assets::FOLDER).join(asset.name), asset.text)?;
    }
    Ok(())
}

/// The inner result is that of reading an overlay that stays where it is.
fn save_overlay(
    source: Option<&Path>,
    folder: &Path,
    listing: &mut Listing,
) -> Result<Result<(), Error>, Error> {
    let (name, target) = (Path::new(OVERLAY), folder.join(OVERLAY));
    match source {
        // The profile was opened from this folder.
        Some(source) if is_same(source, &target) => {
            return Ok(listing.add_folder(name, &target, None));
        }
        Some(source) => {
            remove(&target)?;
            listing.add_folder(name, source, Some(&target))?;
        }
        None => remove(&target)?,
    }
    Ok(Ok(()))
}

/// The inner result is that of reading a hook that stays where it is.
fn save_hook(
    source: Option<&Path>,
    folder: &Path,
    listing: &mut Listing,
) -> Result<Result<(), Error>, Error> {
    let (name, target) = (Path::new(HOOK), folder.join(HOOK));
    match source {
        Some(source) if is_same(source, &target) => {
            return Ok(listing.add_file(name, &target, None).map(drop));
        }
        Some(source) => {
            if let Some(folder) = target.parent() {
                create_folder(folder)?;
            }
            listing.add_file(name, source, Some(&target))?;
            let permissions = Permissions::from_mode(0o755);
            fs::set_permissions(&target, permissions).map_err(Error::file(&target))?;
        }
        None => remove(&target)?,
    }
    Ok(Ok(()))
}

fn create_folder(path: &Path) -> Result<(), Error> {
    fs::create_dir_all(path).map_err(Error::file(path))
}

fn is_same(path: &Path, other: &Path) -> bool {
    matches!((path.canonicalize(), other.canonicalize()), (Ok(path), Ok(other)) if path == other)
}

fn remove(path: &Path) -> Result<(), Error> {
    let result = match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    };
    result.map_err(Error::file(path))
}
