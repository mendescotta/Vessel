// SPDX-License-Identifier: GPL-3.0-or-later
use crate::error::Error;
use gtk::{gio, glib};

/// Runs `work` on another thread and `done` with its result on this one.
pub(super) fn run<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, Error> + Send + 'static,
    done: impl FnOnce(Result<T, Error>) + 'static,
) {
    glib::spawn_future_local(async move {
        let result = gio::spawn_blocking(work).await;
        done(result.unwrap_or(Err(Error::Panic)));
    });
}
