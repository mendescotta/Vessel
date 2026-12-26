// SPDX-License-Identifier: GPL-3.0-or-later
mod boot;
mod desktop;
mod names;
mod output;
mod packages;
mod repositories;
mod review;
mod start;
mod system;

use super::page::Page;
use crate::editor::Editor;
use adw::prelude::*;
use gtk::glib;
use std::rc::Rc;
use vessel_core::check::{Field, Issue};

/// Shows another page.
pub(super) type Navigate = Rc<dyn Fn(Page)>;

pub(super) fn build(page: Page, editor: &Rc<Editor>, navigate: &Navigate) -> gtk::Widget {
    match page {
        Page::Start => start::build(editor, navigate).upcast(),
        Page::System => system::build(editor).upcast(),
        Page::Boot => boot::build(editor).upcast(),
        Page::Desktop => desktop::build(editor).upcast(),
        Page::Repositories => repositories::build(editor).upcast(),
        Page::Packages => packages::build(editor).upcast(),
        Page::Review => review::build(editor).upcast(),
        Page::Output => output::build(editor),
    }
}

pub(super) fn show_error(parent: &impl IsA<gtk::Widget>, heading: &str, body: &str) {
    let dialog = adw::AlertDialog::new(Some(heading), Some(body));
    dialog.add_response("ok", "OK");
    dialog.present(Some(parent));
}

fn new_page(title: &str, description: &str) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();
    page.add(&new_group(title, description));
    page
}

fn new_group(title: &str, description: &str) -> adw::PreferencesGroup {
    adw::PreferencesGroup::builder()
        .title(glib::markup_escape_text(title))
        .description(glib::markup_escape_text(description))
        .build()
}

/// The issues of some fields.
fn issues(editor: &Editor, fields: &'static [Field]) -> adw::PreferencesGroup {
    list_issues(editor, |issue| fields.contains(&issue.field))
}

fn list_issues(
    editor: &Editor,
    is_shown: impl Fn(&Issue) -> bool + 'static,
) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::new();
    let list = gtk::Box::new(gtk::Orientation::Vertical, 4);
    group.add(&list);
    editor.follow(glib::clone!(
        #[weak]
        group,
        move |checked, _| {
            while let Some(row) = list.first_child() {
                list.remove(&row);
            }
            for issue in checked.issues().iter().filter(|issue| is_shown(issue)) {
                list.append(&issue_row(issue));
            }
            group.set_visible(list.first_child().is_some());
        }
    ));
    group
}

fn issue_row(issue: &Issue) -> gtk::Box {
    let (icon, class) = if issue.is_error {
        ("dialog-error-symbolic", "error")
    } else {
        ("dialog-warning-symbolic", "warning")
    };
    let label = gtk::Label::builder()
        .label(&issue.message)
        .wrap(true)
        .xalign(0.0)
        .build();
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    row.add_css_class(class);
    row.append(&gtk::Image::from_icon_name(icon));
    row.append(&label);
    row
}
