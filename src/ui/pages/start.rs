// SPDX-License-Identifier: GPL-3.0-or-later
use super::{Navigate, show_error};
use crate::editor::Editor;
use crate::ui::page::Page;
use crate::ui::{APP_ID, files, job};
use crate::{host, voidlab};
use adw::prelude::*;
use std::rc::Rc;
use vessel_core::Profile;

const DESCRIPTION: &str = "Compose a Void Linux live ISO: pick an init, userland, bootloaders, \
    desktops and repositories, then generate a standalone build script.";
const SEED: &str = "Seed from this system";

pub(super) fn build(editor: &Rc<Editor>, navigate: &Navigate) -> adw::StatusPage {
    let create = new_button("New profile");
    create.add_css_class("suggested-action");
    let open = new_button("Open profile…");
    let seed = new_button(SEED);
    let buttons = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .halign(gtk::Align::Center)
        .build();
    for button in [&create, &open, &seed] {
        buttons.append(button);
    }
    let (target, show) = (editor.clone(), navigate.clone());
    create.connect_clicked(move |_| {
        target.open(Profile::default(), None);
        show(Page::System);
    });
    let (target, show) = (editor.clone(), navigate.clone());
    open.connect_clicked(move |button| {
        let show = show.clone();
        files::open(&target, button, move || show(Page::System));
    });
    let (editor, navigate) = (editor.clone(), navigate.clone());
    seed.connect_clicked(move |button| read_host(button, &editor, &navigate));
    adw::StatusPage::builder()
        .icon_name(APP_ID)
        .title("vessel")
        .description(DESCRIPTION)
        .child(&buttons)
        .build()
}

fn read_host(button: &gtk::Button, editor: &Rc<Editor>, navigate: &Navigate) {
    button.set_sensitive(false);
    button.set_label("Reading this system…");
    let (button, editor, navigate) = (button.clone(), editor.clone(), navigate.clone());
    let read = || Ok(host::read().profile(&voidlab()));
    job::run(read, move |result| {
        button.set_sensitive(true);
        button.set_label(SEED);
        match result {
            Ok((profile, warnings)) => {
                editor.open(profile, None);
                navigate(Page::System);
                if !warnings.is_empty() {
                    show_error(&button, "Seeded with warnings", &warnings.join("\n"));
                }
            }
            Err(error) => show_error(&button, "Snapshot failed", &error.to_string()),
        }
    });
}

fn new_button(label: &str) -> gtk::Button {
    let button = gtk::Button::with_label(label);
    button.add_css_class("pill");
    button
}
