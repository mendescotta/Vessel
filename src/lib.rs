// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

mod assets;
pub mod build;
pub mod checksum;
pub mod cli;
pub mod editor;
pub mod error;
pub mod files;
pub mod host;
pub mod output;
pub mod ui;

pub use error::Error;

/// The place of the voidlab repository, or empty. It has no default: the script accepts
/// the key of a remote repository without asking, so somebody has to choose it.
fn voidlab() -> String {
    std::env::var("VESSEL_VOIDLAB_REPO").unwrap_or_default()
}
