// SPDX-License-Identifier: GPL-3.0-or-later
use super::new_page;
use crate::editor::Editor;
use crate::error::Error;
use crate::ui::files::{self, Kind};
use crate::{build, output, voidlab};
use adw::prelude::*;
use gtk::{gio, glib};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

/// Checks a copy of the folder and runs its script. The policy of polkit names this path.
const LAUNCHER: &str = "/usr/libexec/vessel/run-build";
/// What pkexec returns if the user is not authorized or the launcher is missing.
const NOT_AUTHORIZED: [i32; 2] = [126, 127];

struct OutputPage {
    editor: Rc<Editor>,
    toasts: adw::ToastOverlay,
    folder: adw::ActionRow,
    run: gtk::Button,
    log_group: adw::PreferencesGroup,
    status: gtk::Label,
    log: gtk::TextView,
    chosen: RefCell<Option<PathBuf>>,
    /// The folder with the script of the profile as it is now, and the checksum of what was
    /// saved there.
    saved: RefCell<Option<(PathBuf, String)>>,
}

pub(super) fn build(editor: &Rc<Editor>) -> gtk::Widget {
    let page = Rc::new(OutputPage {
        editor: editor.clone(),
        toasts: adw::ToastOverlay::new(),
        folder: adw::ActionRow::builder().title("Folder").build(),
        run: gtk::Button::with_label("Build now"),
        log_group: adw::PreferencesGroup::builder().title("Build log").build(),
        status: gtk::Label::builder().xalign(0.0).build(),
        log: gtk::TextView::builder()
            .editable(false)
            .monospace(true)
            .build(),
        chosen: RefCell::default(),
        saved: RefCell::default(),
    });
    page.arrange();
    let weak = Rc::downgrade(&page);
    page.run.connect_clicked(move |_| {
        if let Some(page) = weak.upgrade() {
            page.start_build();
        }
    });
    let toasts = page.toasts.clone();
    // The listener keeps the page.
    editor.follow(move |_, _| {
        page.show_folder();
        page.forget_saved();
    });
    toasts.upcast()
}

impl OutputPage {
    fn arrange(self: &Rc<Self>) {
        let page = new_page(
            "Output & build",
            "Save writes profile.toml, build.sh and its helper files to a folder you can keep, \
             copy or run later with `sudo ./build.sh`. Build now runs a private copy in /var/tmp \
             and puts the ISO into the folder.",
        );
        self.toasts.set_child(Some(&page));

        let choose = gtk::Button::builder()
            .label("Choose…")
            .valign(gtk::Align::Center)
            .build();
        let weak = Rc::downgrade(self);
        choose.connect_clicked(move |button| {
            let weak = weak.clone();
            files::choose("Choose output folder", &Kind::Folder, button, move |path| {
                if let Some(page) = weak.upgrade() {
                    page.chosen.replace(Some(path));
                    page.show_folder();
                    page.forget_saved();
                }
            });
        });
        self.folder.set_use_markup(false);
        self.folder.add_suffix(&choose);
        let group = adw::PreferencesGroup::builder().title("Output folder");
        let group = group.build();
        group.add(&self.folder);
        page.add(&group);

        let save = gtk::Button::with_label("Save");
        save.add_css_class("suggested-action");
        let weak = Rc::downgrade(self);
        save.connect_clicked(move |_| {
            if let Some(page) = weak.upgrade() {
                page.save();
            }
        });
        let buttons = gtk::Box::builder()
            .spacing(12)
            .halign(gtk::Align::Center)
            .build();
        for button in [&save, &self.run] {
            button.add_css_class("pill");
            buttons.append(button);
        }
        let group = adw::PreferencesGroup::new();
        group.add(&buttons);
        page.add(&group);

        let scroller = gtk::ScrolledWindow::builder()
            .min_content_height(360)
            .child(&self.log)
            .css_classes(["card"])
            .build();
        self.log_group.set_visible(false);
        self.log_group.add(&self.status);
        self.log_group.add(&scroller);
        page.add(&self.log_group);
    }

    fn target(&self) -> PathBuf {
        if let Some(folder) = self.chosen.borrow().as_ref() {
            return folder.clone();
        }
        let name = self.editor.current().profile().file_name();
        glib::home_dir().join("vessel").join(name)
    }

    fn show_folder(&self) {
        let folder = self.target();
        self.folder.set_subtitle(&folder.to_string_lossy());
    }

    /// What was saved is not what the page shows any more.
    fn forget_saved(&self) {
        self.saved.take();
        self.run.set_sensitive(false);
    }

    fn save(&self) {
        let current = self.editor.current();
        let Some(valid) = current.valid() else {
            self.toast("The profile has errors; see Review.");
            return;
        };
        let folder = self.target();
        self.forget_saved();
        match output::save(valid, &folder, &voidlab()) {
            Ok(saved) => {
                self.toast(&format!("Saved {}", saved.script.display()));
                match saved.checksum {
                    Ok(checksum) => {
                        self.saved.replace(Some((folder, checksum)));
                        self.run.set_sensitive(true);
                    }
                    Err(error) => self.toast(&format!("Build now can't use it: {error}")),
                }
            }
            Err(error) => {
                let folder = folder.display();
                self.toast(&format!("Couldn't save to {folder}: {error}"));
            }
        }
    }

    fn toast(&self, text: &str) {
        let toast = adw::Toast::builder().use_markup(false).title(text);
        self.toasts.add_toast(toast.build());
    }

    fn start_build(self: &Rc<Self>) {
        let Some((folder, checksum)) = self.saved.borrow().clone() else {
            return;
        };
        self.run.set_sensitive(false);
        self.log_group.set_visible(true);
        self.status.set_text("Building… (authentication required)");
        self.log.buffer().set_text("");

        let mut command = Command::new("pkexec");
        command.arg(LAUNCHER).arg(&folder).arg(checksum);
        let (sender, lines) = async_channel::unbounded();
        let build = gio::spawn_blocking(move || {
            build::run(command, |line| {
                // Without a window there is nobody to tell.
                let _ = sender.send_blocking(line);
            })
        });
        let page = self.clone();
        glib::spawn_future_local(async move {
            while let Ok(line) = lines.recv().await {
                page.print(&line);
            }
            let result = build.await.unwrap_or(Err(Error::Panic));
            page.status.set_text(&describe(&result, &folder));
            page.run.set_sensitive(page.saved.borrow().is_some());
        });
    }

    fn print(&self, line: &str) {
        let buffer = self.log.buffer();
        buffer.insert(&mut buffer.end_iter(), &format!("{line}\n"));
        let end = buffer.create_mark(None, &buffer.end_iter(), false);
        self.log.scroll_to_mark(&end, 0.0, false, 0.0, 1.0);
        buffer.delete_mark(&end);
    }
}

fn describe(result: &Result<(), Error>, folder: &Path) -> String {
    match result {
        Ok(()) => {
            let images = folder.join("out");
            format!("Build finished. The ISO is in {}", images.display())
        }
        Err(Error::Exit(Some(status))) if NOT_AUTHORIZED.contains(status) => format!(
            "Not authorized, or {LAUNCHER} isn't installed. You can run it yourself: cd {} && \
             sudo ./build.sh",
            folder.display()
        ),
        Err(error) => format!("Build failed ({error}); see the log."),
    }
}
