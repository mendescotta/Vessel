// SPDX-License-Identifier: GPL-3.0-or-later
use super::new_group;
use crate::editor::Editor;
use crate::host;
use crate::ui::job;
use crate::ui::rows::flat_button;
use adw::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use vessel_core::Profile;

/// A list of names in the profile.
pub(super) struct Names {
    pub(super) title: &'static str,
    pub(super) description: &'static str,
    /// Marks those that no repository has.
    pub(super) are_packages: bool,
    pub(super) get: fn(&Profile) -> &Vec<String>,
    pub(super) get_mut: fn(&mut Profile) -> &mut Vec<String>,
}

type GetMut = fn(&mut Profile) -> &mut Vec<String>;

struct NameList {
    group: adw::PreferencesGroup,
    rows: RefCell<Vec<(String, adw::ActionRow)>>,
    /// Whether a repository has the package, for packages that were looked up.
    lookups: Option<RefCell<HashMap<String, bool>>>,
}

pub(super) fn names_group(editor: &Rc<Editor>, names: &Names) -> adw::PreferencesGroup {
    let (get, get_mut) = (names.get, names.get_mut);
    let entry = adw::EntryRow::builder()
        .title("Add…")
        .show_apply_button(true)
        .build();
    let target = editor.clone();
    entry.connect_apply(move |entry| {
        let text = entry.text();
        target.edit(|profile| {
            let list = get_mut(profile);
            for name in text.split_whitespace() {
                if !list.iter().any(|other| other == name) {
                    list.push(name.into());
                }
            }
        });
        entry.set_text("");
    });
    let group = new_group(names.title, names.description);
    group.add(&entry);
    let list = Rc::new(NameList {
        group: group.clone(),
        rows: RefCell::default(),
        lookups: names.are_packages.then(RefCell::default),
    });
    let target = Rc::downgrade(editor);
    editor.follow(move |checked, _| {
        if let Some(editor) = target.upgrade() {
            list.show(get(checked.profile()), &editor, get_mut);
        }
    });
    group
}

impl NameList {
    fn show(self: &Rc<Self>, names: &[String], editor: &Rc<Editor>, get_mut: GetMut) {
        let mut rows = self.rows.borrow_mut();
        if rows.iter().map(|(name, _)| name).eq(names) {
            return;
        }
        for (_, row) in rows.drain(..) {
            self.group.remove(&row);
        }
        for name in names {
            let row = self.new_row(name, editor, get_mut);
            self.group.add(&row);
            rows.push((name.clone(), row));
        }
    }

    fn new_row(
        self: &Rc<Self>,
        name: &str,
        editor: &Rc<Editor>,
        get_mut: GetMut,
    ) -> adw::ActionRow {
        let row = adw::ActionRow::builder()
            .use_markup(false)
            .title(name)
            .build();
        let status = gtk::Image::new();
        row.add_prefix(&status);
        self.look_up(name, &status);
        let remove = flat_button("list-remove-symbolic", "Remove");
        let (editor, name) = (editor.clone(), name.to_string());
        remove.connect_clicked(move |_| {
            editor.edit(|profile| get_mut(profile).retain(|other| *other != name));
        });
        row.add_suffix(&remove);
        row
    }

    fn look_up(self: &Rc<Self>, name: &str, status: &gtk::Image) {
        let Some(lookups) = &self.lookups else {
            return;
        };
        if let Some(is_found) = lookups.borrow().get(name) {
            mark(status, *is_found);
            return;
        }
        let (package, name) = (name.to_string(), name.to_string());
        let (this, status) = (self.clone(), status.clone());
        job::run(
            move || host::has_package(&package),
            move |result| match (result, &this.lookups) {
                (Ok(is_found), Some(lookups)) => {
                    mark(&status, is_found);
                    lookups.borrow_mut().insert(name, is_found);
                }
                (Err(error), _) => eprintln!("{error}"),
                (Ok(_), None) => {}
            },
        );
    }
}

fn mark(status: &gtk::Image, is_found: bool) {
    if !is_found {
        status.set_icon_name(Some("dialog-warning-symbolic"));
        status.set_tooltip_text(Some("Not found in the configured repositories"));
    }
}
