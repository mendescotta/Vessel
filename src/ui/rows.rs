// SPDX-License-Identifier: GPL-3.0-or-later
//! Rows that show and edit one part of the profile.
use super::files::{self, Kind};
use crate::editor::{Change, Editor};
use adw::prelude::*;
use gtk::glib;
use std::rc::Rc;
use vessel_core::Profile;

/// One value of a few.
pub(super) struct Choice<T: 'static> {
    pub(super) all: &'static [T],
    pub(super) label: fn(T) -> &'static str,
    pub(super) get: fn(&Profile) -> T,
    pub(super) set: fn(&mut Profile, T),
}

/// The path of a file or folder.
pub(super) struct Location {
    pub(super) title: &'static str,
    pub(super) kind: Kind,
    pub(super) get: fn(&Profile) -> &Option<String>,
    pub(super) get_mut: fn(&mut Profile) -> &mut Option<String>,
}

pub(super) fn choice_row<T: Copy + PartialEq>(
    editor: &Rc<Editor>,
    title: &str,
    choice: &Choice<T>,
) -> adw::ComboRow {
    let Choice {
        all,
        label,
        get,
        set,
    } = *choice;
    let labels: Vec<_> = all.iter().map(|value| label(*value)).collect();
    let row = adw::ComboRow::builder()
        .title(title)
        .model(&gtk::StringList::new(&labels))
        .build();
    editor.follow(glib::clone!(
        #[weak]
        row,
        move |checked, change| {
            let value = get(checked.profile());
            let index = all.iter().position(|other| *other == value);
            if let Some(index) = index.and_then(|index| u32::try_from(index).ok())
                && change == Change::Replace
            {
                row.set_selected(index);
            }
        }
    ));
    let editor = editor.clone();
    row.connect_selected_notify(move |row| {
        let index = usize::try_from(row.selected()).ok();
        if let Some(value) = index.and_then(|index| all.get(index)) {
            editor.edit(|profile| set(profile, *value));
        }
    });
    row
}

pub(super) fn text_row(
    editor: &Rc<Editor>,
    title: &str,
    get: fn(&Profile) -> &str,
    set: fn(&mut Profile, String),
) -> adw::EntryRow {
    let row = adw::EntryRow::builder().title(title).build();
    bind_text(editor, &row, get, set);
    row
}

pub(super) fn bind_text(
    editor: &Rc<Editor>,
    row: &impl IsA<adw::EntryRow>,
    get: fn(&Profile) -> &str,
    set: fn(&mut Profile, String),
) {
    let row = row.as_ref();
    editor.follow(glib::clone!(
        #[weak]
        row,
        move |checked, change| {
            let text = get(checked.profile());
            // Setting the same text would move the cursor.
            if change == Change::Replace && row.text() != text {
                row.set_text(text);
            }
        }
    ));
    let editor = editor.clone();
    row.connect_changed(move |row| {
        editor.edit(|profile| set(profile, row.text().into()));
    });
}

pub(super) fn switch_row(
    editor: &Rc<Editor>,
    title: &str,
    get: impl Fn(&Profile) -> bool + 'static,
    set: impl Fn(&mut Profile, bool) + 'static,
) -> adw::SwitchRow {
    let row = adw::SwitchRow::builder().title(title).build();
    editor.follow(glib::clone!(
        #[weak]
        row,
        move |checked, _| row.set_active(get(checked.profile()))
    ));
    let editor = editor.clone();
    row.connect_active_notify(move |row| {
        editor.edit(|profile| set(profile, row.is_active()));
    });
    row
}

/// A switch for each value that a list may contain.
pub(super) fn member_rows<T: Copy + PartialEq + 'static>(
    editor: &Rc<Editor>,
    all: &[T],
    label: fn(T) -> &'static str,
    get: fn(&Profile) -> &Vec<T>,
    get_mut: fn(&mut Profile) -> &mut Vec<T>,
) -> Vec<adw::SwitchRow> {
    let rows = all.iter().copied().map(|value| {
        switch_row(
            editor,
            label(value),
            move |profile| get(profile).contains(&value),
            move |profile, is_member| {
                let list = get_mut(profile);
                if !is_member {
                    list.retain(|other| *other != value);
                } else if !list.contains(&value) {
                    list.push(value);
                }
            },
        )
    });
    rows.collect()
}

pub(super) fn location_row(editor: &Rc<Editor>, location: Location) -> adw::ActionRow {
    let Location {
        title,
        kind,
        get,
        get_mut,
    } = location;
    let row = adw::ActionRow::builder().title(title).build();
    let choose = gtk::Button::builder()
        .label("Choose…")
        .valign(gtk::Align::Center)
        .build();
    let clear = flat_button("edit-clear-symbolic", "Clear");
    row.add_suffix(&choose);
    row.add_suffix(&clear);
    editor.follow(glib::clone!(
        #[weak]
        row,
        move |checked, _| {
            let path = get(checked.profile()).as_deref();
            row.set_subtitle(&glib::markup_escape_text(path.unwrap_or("None")));
        }
    ));
    let target = editor.clone();
    choose.connect_clicked(move |button| {
        let editor = target.clone();
        files::choose(title, &kind, button, move |path| {
            let path = path.to_string_lossy().into_owned();
            editor.edit(|profile| *get_mut(profile) = Some(path));
        });
    });
    let editor = editor.clone();
    clear.connect_clicked(move |_| editor.edit(|profile| *get_mut(profile) = None));
    row
}

pub(super) fn flat_button(icon: &str, tooltip: &str) -> gtk::Button {
    gtk::Button::builder()
        .icon_name(icon)
        .valign(gtk::Align::Center)
        .css_classes(["flat"])
        .tooltip_text(tooltip)
        .build()
}
