// SPDX-License-Identifier: GPL-3.0-or-later
use super::names::{Names, names_group};
use super::{issues, new_group, new_page};
use crate::editor::Editor;
use crate::ui::rows::member_rows;
use adw::prelude::*;
use gtk::glib;
use std::rc::Rc;
use vessel_core::Profile;
use vessel_core::check::Field;
use vessel_core::option::Preset;

pub(super) fn build(editor: &Rc<Editor>) -> adw::PreferencesPage {
    let page = new_page(
        "Repositories",
        "Choose package sources. The official Void repository is always included.",
    );
    page.add(&issues(editor, &[Field::Repositories]));
    let presets = new_group(
        "Repositories",
        "The official Void repository is always used, after these.",
    );
    presets.add(&required_row(editor));
    for row in member_rows(
        editor,
        Preset::ALL,
        Preset::label,
        |profile| &profile.repos.presets,
        |profile| &mut profile.repos.presets,
    ) {
        presets.add(&row);
    }
    page.add(&presets);
    let custom = Names {
        title: "Custom repositories",
        description: "URLs or local paths, used before the presets.",
        are_packages: false,
        get: |profile| &profile.repos.custom,
        get_mut: |profile| &mut profile.repos.custom,
    };
    page.add(&names_group(editor, &custom));
    page
}

/// Adds the repositories that the init system needs. It is hidden while none is missing.
fn required_row(editor: &Rc<Editor>) -> adw::ActionRow {
    let add = gtk::Button::builder()
        .label("Add required")
        .valign(gtk::Align::Center)
        .css_classes(["suggested-action"])
        .build();
    let row = adw::ActionRow::builder()
        .title("The chosen init or userland needs more repositories")
        .build();
    row.add_suffix(&add);
    editor.follow(glib::clone!(
        #[weak]
        row,
        move |checked, _| row.set_visible(checked.profile().lacks_required_presets())
    ));
    let editor = editor.clone();
    add.connect_clicked(move |_| editor.edit(Profile::add_required_presets));
    row
}
