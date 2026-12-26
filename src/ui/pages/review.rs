// SPDX-License-Identifier: GPL-3.0-or-later
use super::{list_issues, new_page};
use crate::editor::Editor;
use crate::voidlab;
use adw::prelude::*;
use gtk::glib;
use std::rc::Rc;
use vessel_core::{Checked, script};

pub(super) fn build(editor: &Rc<Editor>) -> adw::PreferencesPage {
    let page = new_page(
        "Review",
        "Everything that needs attention, and the build script this profile generates.",
    );
    page.add(&list_issues(editor, |_| true));
    let view = gtk::TextView::builder()
        .editable(false)
        .monospace(true)
        .top_margin(8)
        .bottom_margin(8)
        .left_margin(8)
        .right_margin(8)
        .build();
    let scroller = gtk::ScrolledWindow::builder()
        .min_content_height(420)
        .child(&view)
        .css_classes(["card"])
        .build();
    let group = adw::PreferencesGroup::builder().title("build.sh").build();
    group.add(&scroller);
    page.add(&group);
    editor.follow(glib::clone!(
        #[weak]
        view,
        move |checked, _| view.buffer().set_text(&preview(checked))
    ));
    page
}

fn preview(checked: &Checked) -> String {
    match checked.valid() {
        Some(valid) if valid.get().has_secret() => {
            "Script preview hidden because the profile contains a root password. Save output to \
             inspect build.sh (owner-only permissions)."
                .into()
        }
        Some(valid) => script::generate(valid, &voidlab()),
        None => "Fix the errors above to see the generated script.".into(),
    }
}
