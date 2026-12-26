// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

fn main() -> gtk::glib::ExitCode {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    match vessel::cli::run(&arguments) {
        Some(status) => i32::from(status).into(),
        None => vessel::ui::run(),
    }
}
