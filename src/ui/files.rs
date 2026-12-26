// SPDX-License-Identifier: GPL-3.0-or-later
use super::pages::show_error;
use crate::editor::Editor;
use crate::files;
use gtk::gio;
use gtk::prelude::*;
use std::path::PathBuf;
use std::rc::Rc;

pub(super) enum Kind {
    File,
    Folder,
}

/// Asks for a profile to edit, and calls `done` when it is open.
pub(super) fn open(
    editor: &Rc<Editor>,
    parent: &impl IsA<gtk::Widget>,
    done: impl FnOnce() + 'static,
) {
    let dialog = gtk::FileDialog::builder()
        .title("Open profile")
        .filters(&profiles())
        .build();
    let (editor, widget) = (editor.clone(), parent.clone());
    let window = window_of(parent);
    dialog.open(window.as_ref(), gio::Cancellable::NONE, move |file| {
        let Some(path) = path_of(file) else {
            return;
        };
        match files::load(&path) {
            Ok(profile) => {
                editor.open(profile, Some(path));
                done();
            }
            Err(error) => show_error(&widget, "Couldn't open profile", &error.to_string()),
        }
    });
}

/// Saves the profile to its file, or asks for one.
pub(super) fn save(editor: &Rc<Editor>, parent: &impl IsA<gtk::Widget>) {
    match editor.path() {
        Some(path) => write(editor, parent, path),
        None => save_as(editor, parent),
    }
}

pub(super) fn save_as(editor: &Rc<Editor>, parent: &impl IsA<gtk::Widget>) {
    let name = format!("{}.toml", editor.current().profile().file_name());
    let dialog = gtk::FileDialog::builder()
        .title("Save profile")
        .initial_name(name)
        .filters(&profiles())
        .build();
    let (editor, widget) = (editor.clone(), parent.clone());
    let window = window_of(parent);
    dialog.save(window.as_ref(), gio::Cancellable::NONE, move |file| {
        if let Some(path) = path_of(file) {
            write(&editor, &widget, path);
        }
    });
}

pub(super) fn choose(
    title: &str,
    kind: &Kind,
    parent: &impl IsA<gtk::Widget>,
    done: impl FnOnce(PathBuf) + 'static,
) {
    let dialog = gtk::FileDialog::builder().title(title).build();
    let window = window_of(parent);
    let done = move |file| {
        if let Some(path) = path_of(file) {
            done(path);
        }
    };
    match kind {
        Kind::File => dialog.open(window.as_ref(), gio::Cancellable::NONE, done),
        Kind::Folder => dialog.select_folder(window.as_ref(), gio::Cancellable::NONE, done),
    }
}

fn write(editor: &Editor, parent: &impl IsA<gtk::Widget>, path: PathBuf) {
    match files::save(editor.current().profile(), &path) {
        Ok(()) => editor.set_path(path),
        Err(error) => show_error(parent, "Couldn't save profile", &error.to_string()),
    }
}

/// A dialog that is closed without a choice also ends with an error.
fn path_of(file: Result<gio::File, gtk::glib::Error>) -> Option<PathBuf> {
    file.ok()?.path()
}

fn window_of(widget: &impl IsA<gtk::Widget>) -> Option<gtk::Window> {
    widget.root().and_downcast()
}

fn profiles() -> gio::ListStore {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some("vessel profiles (*.toml)"));
    filter.add_pattern("*.toml");
    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&filter);
    filters
}
