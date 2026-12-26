// SPDX-License-Identifier: GPL-3.0-or-later
use super::{issues, new_page};
use crate::editor::Editor;
use crate::ui::rows::{Choice, choice_row, member_rows};
use adw::prelude::*;
use std::rc::Rc;
use vessel_core::check::Field;
use vessel_core::option::{Desktop, DisplayManager};

pub(super) fn build(editor: &Rc<Editor>) -> adw::PreferencesPage {
    let page = new_page(
        "Desktop",
        "Choose any number of desktops (none gives a console-only ISO) and one display manager \
         to log in to them.",
    );
    page.add(&issues(editor, &[Field::Desktops, Field::DisplayManager]));
    let desktops = adw::PreferencesGroup::builder().title("Desktops").build();
    for row in member_rows(
        editor,
        Desktop::ALL,
        Desktop::label,
        |profile| &profile.desktops,
        |profile| &mut profile.desktops,
    ) {
        desktops.add(&row);
    }
    page.add(&desktops);
    let login = adw::PreferencesGroup::builder().title("Login").build();
    let display_manager = Choice {
        all: DisplayManager::ALL,
        label: DisplayManager::label,
        get: |profile| profile.display_manager,
        set: |profile, value| profile.display_manager = value,
    };
    login.add(&choice_row(editor, "Display manager", &display_manager));
    page.add(&login);
    page
}
