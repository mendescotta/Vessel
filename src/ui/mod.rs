// SPDX-License-Identifier: GPL-3.0-or-later
mod files;
mod job;
mod page;
mod pages;
mod rows;
mod window;

use adw::prelude::*;
use gtk::gdk;
use gtk::glib::ExitCode;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;

const APP_ID: &str = "org.voidlinux.vessel";
const RENDERER: &str = "GSK_RENDERER";
/// Uses much less memory than the GPU renderers.
const DEFAULT_RENDERER: &str = "cairo";

pub fn run() -> ExitCode {
    choose_renderer();
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(|app| {
        if let Some(window) = app.active_window() {
            window.present();
            return;
        }
        load_icon();
        window::open(app);
    });
    app.run()
}

/// GTK reads the renderer from the environment, which a program can only set
/// safely for a new one: this one starts again with it.
fn choose_renderer() {
    if std::env::var_os(RENDERER).is_some() {
        return;
    }
    let error = match std::env::current_exe() {
        Ok(program) => Command::new(program)
            .args(std::env::args_os().skip(1))
            .env(RENDERER, DEFAULT_RENDERER)
            .exec(),
        Err(error) => error,
    };
    eprintln!("Using GTK's own renderer: {error}");
}

/// Without an installation the icon is only in the source tree.
fn load_icon() {
    let program = std::env::current_exe().ok();
    let folder = program.as_deref().and_then(Path::parent);
    let images = folder.map(|folder| folder.join("../../resources/images"));
    if let (Some(display), Some(images)) = (gdk::Display::default(), images)
        && images.is_dir()
    {
        gtk::IconTheme::for_display(&display).add_search_path(images);
    }
    gtk::Window::set_default_icon_name(APP_ID);
}
