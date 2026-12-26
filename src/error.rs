// SPDX-License-Identifier: GPL-3.0-or-later
use std::path::{Path, PathBuf};
use std::{fmt, io};
use vessel_core::check::Checked;
use vessel_core::profile;

#[derive(Debug)]
pub enum Error {
    /// The status of a program that failed. A signal has none.
    Exit(Option<i32>),
    File {
        path: PathBuf,
        source: io::Error,
    },
    /// The messages of the errors in a profile.
    Invalid(Vec<String>),
    NoVoidlab,
    /// The overlay folder contains the output folder.
    OverlayAround(PathBuf),
    Panic,
    Profile(profile::Error),
    /// A chosen file or folder is where saving deletes what was there.
    Replaced(PathBuf),
    Start {
        program: String,
        source: io::Error,
    },
    Unwritable(String),
}

impl Error {
    pub(crate) fn invalid(checked: &Checked) -> Self {
        let errors = checked.issues().iter().filter(|issue| issue.is_error);
        Self::Invalid(errors.map(|issue| issue.message.clone()).collect())
    }

    pub(crate) fn file(path: &Path) -> impl FnOnce(io::Error) -> Self + use<> {
        let path = path.to_path_buf();
        |source| Self::File { path, source }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exit(Some(status)) => write!(f, "exit {status}"),
            Self::Exit(None) => write!(f, "stopped by a signal"),
            Self::File { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Invalid(messages) => write!(f, "invalid profile: {}", messages.join("; ")),
            Self::NoVoidlab => write!(
                f,
                "the voidlab repository preset needs VESSEL_VOIDLAB_REPO: the repo/ directory of \
                 a local voidlab checkout, or a repository URL whose signing key you trust (the \
                 build imports unknown keys without asking)"
            ),
            Self::OverlayAround(folder) => write!(
                f,
                "the overlay folder {} contains the output folder; pick an output folder outside \
                 it",
                folder.display()
            ),
            Self::Panic => write!(f, "it stopped unexpectedly; see the terminal output"),
            Self::Profile(error) => write!(f, "{error}"),
            Self::Replaced(path) => write!(
                f,
                "{} is in a folder that saving replaces; move it out of the output folder",
                path.display()
            ),
            Self::Start { program, source } => write!(f, "{program}: {source}"),
            Self::Unwritable(reason) => write!(f, "the profile has no TOML form: {reason}"),
        }
    }
}

impl std::error::Error for Error {}
