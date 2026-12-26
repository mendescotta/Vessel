// SPDX-License-Identifier: GPL-3.0-or-later
use super::files;
use super::page::Page;
use super::pages::{self, Navigate};
use crate::editor::Editor;
use adw::prelude::*;
use gtk::glib;
use std::rc::Rc;

const SIZE: (i32, i32) = (1000, 720);

/// The buttons that go through the pages.
struct Navigation {
    editor: Rc<Editor>,
    stack: gtk::Stack,
    back: gtk::Button,
    next: gtk::Button,
}

pub(super) fn open(app: &adw::Application) {
    let editor = Editor::new();
    let next = gtk::Button::with_label("Next");
    next.add_css_class("suggested-action");
    let navigation = Rc::new(Navigation {
        editor: editor.clone(),
        stack: gtk::Stack::builder()
            .transition_type(gtk::StackTransitionType::Crossfade)
            .build(),
        back: gtk::Button::with_label("Back"),
        next,
    });
    let stack = &navigation.stack;
    let navigate: Navigate = Rc::new(glib::clone!(
        #[weak]
        stack,
        move |page| stack.set_visible_child_name(page.title())
    ));
    for page in Page::ALL {
        let content = pages::build(page, &editor, &navigate);
        stack.add_titled(&content, Some(page.title()), page.title());
    }
    navigation.connect();

    let content = adw::ToolbarView::new();
    content.add_top_bar(&new_header(&editor, &navigate));
    content.set_content(Some(stack));
    content.add_bottom_bar(&navigation.bar());
    let split = adw::NavigationSplitView::builder()
        .sidebar(&adw::NavigationPage::new(&new_sidebar(stack), "vessel"))
        .content(&adw::NavigationPage::new(&content, "Profile"))
        .build();
    let (width, height) = SIZE;
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("vessel")
        .default_width(width)
        .default_height(height)
        .content(&split)
        .build();
    window.present();
}

impl Navigation {
    fn connect(self: &Rc<Self>) {
        let navigation = self.clone();
        self.editor.follow(move |_, _| navigation.refresh());
        let weak = Rc::downgrade(self);
        self.stack.connect_visible_child_name_notify(move |_| {
            if let Some(navigation) = weak.upgrade() {
                navigation.refresh();
            }
        });
        self.connect_step(&self.back, Page::previous);
        self.connect_step(&self.next, Page::next);
    }

    fn connect_step(self: &Rc<Self>, button: &gtk::Button, step: fn(Page) -> Option<Page>) {
        let weak = Rc::downgrade(self);
        button.connect_clicked(move |_| {
            if let Some(navigation) = weak.upgrade()
                && let Some(page) = step(navigation.page())
            {
                navigation.stack.set_visible_child_name(page.title());
            }
        });
    }

    fn page(&self) -> Page {
        let title = self.stack.visible_child_name();
        let page = title.and_then(|title| Page::from_title(&title));
        page.unwrap_or(Page::Start)
    }

    fn refresh(&self) {
        let page = self.page();
        self.back.set_sensitive(page.previous().is_some());
        self.next.set_visible(page.next().is_some());
        let is_valid = self.editor.current().valid().is_some();
        self.next.set_sensitive(page != Page::Review || is_valid);
    }

    fn bar(&self) -> gtk::Box {
        let bar = gtk::Box::builder()
            .spacing(6)
            .margin_top(6)
            .margin_bottom(6)
            .margin_start(12)
            .margin_end(12)
            .build();
        bar.append(&self.back);
        bar.append(&gtk::Box::builder().hexpand(true).build());
        bar.append(&self.next);
        bar
    }
}

fn new_header(editor: &Rc<Editor>, navigate: &Navigate) -> adw::HeaderBar {
    let button = |icon, tooltip| {
        let button = gtk::Button::from_icon_name(icon);
        button.set_tooltip_text(Some(tooltip));
        button
    };
    let open = button("document-open-symbolic", "Open profile");
    let save = button("document-save-symbolic", "Save profile");
    let save_as = button("document-save-as-symbolic", "Save profile as…");
    let (target, navigate) = (editor.clone(), navigate.clone());
    open.connect_clicked(move |button| {
        let navigate = navigate.clone();
        files::open(&target, button, move || navigate(Page::System));
    });
    let target = editor.clone();
    save.connect_clicked(move |button| files::save(&target, button));
    let target = editor.clone();
    save_as.connect_clicked(move |button| files::save_as(&target, button));
    let header = adw::HeaderBar::new();
    header.pack_start(&open);
    header.pack_end(&save_as);
    header.pack_end(&save);
    header
}

fn new_sidebar(stack: &gtk::Stack) -> adw::ToolbarView {
    let list = gtk::StackSidebar::builder().stack(stack).vexpand(true);
    let sidebar = adw::ToolbarView::new();
    sidebar.add_top_bar(&adw::HeaderBar::builder().show_title(false).build());
    sidebar.set_content(Some(&list.build()));
    sidebar
}
