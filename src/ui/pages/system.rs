// SPDX-License-Identifier: GPL-3.0-or-later
use super::{issues, new_group, new_page};
use crate::editor::Editor;
use crate::ui::rows::{Choice, bind_text, choice_row, switch_row, text_row};
use adw::prelude::*;
use gtk::glib;
use std::rc::Rc;
use vessel_core::check::Field;
use vessel_core::contents::base_packages;
use vessel_core::option::{Arch, Init};
use vessel_core::profile::Profile;

const FIELDS: &[Field] = &[Field::Name, Field::Kernel, Field::Live, Field::Repositories];

pub(super) fn build(editor: &Rc<Editor>) -> adw::PreferencesPage {
    let page = new_page(
        "System",
        "The base system: which init and core userland it ships, and how the live session \
         identifies itself.",
    );
    page.add(&issues(editor, FIELDS));
    page.add(&components(editor));
    page.add(&base(editor));
    page.add(&live(editor));
    page
}

fn components(editor: &Rc<Editor>) -> adw::PreferencesGroup {
    let group = new_group(
        "Base system",
        "Choose the init and which packages may be added to the ISO.",
    );
    let init = Choice {
        all: Init::ALL,
        label: Init::label,
        get: |profile| profile.init,
        set: Profile::set_init,
    };
    group.add(&choice_row(editor, "Init system", &init));
    let userland = adw::ActionRow::builder().title("Core userland").build();
    group.add(&userland);
    let vanilla = switch_row(
        editor,
        "Vanilla package set",
        |profile| profile.vanilla,
        Profile::set_vanilla,
    );
    vanilla.set_subtitle(
        "Runit: official Void console image. Dinit: required boot packages only; no Caerus, \
         Voyage or voidhw.",
    );
    group.add(&vanilla);
    let required = adw::ActionRow::builder()
        .title("Required base packages")
        .use_markup(false)
        .subtitle_selectable(true)
        .build();
    group.add(&required);
    editor.follow(glib::clone!(
        #[weak]
        required,
        #[weak]
        userland,
        move |checked, _| {
            let profile = checked.profile();
            userland.set_subtitle(profile.userland.label());
            required.set_subtitle(&base_packages(profile).join(", "));
        }
    ));
    group
}

fn base(editor: &Rc<Editor>) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title("Base").build();
    group.add(&text_row(
        editor,
        "Profile name",
        |profile| &profile.name,
        |profile, name| profile.name = name,
    ));
    group.add(&text_row(
        editor,
        "Kernel package",
        |profile| &profile.kernel,
        |profile, kernel| profile.kernel = kernel,
    ));
    let arch = Choice {
        all: Arch::ALL,
        label: Arch::label,
        get: |profile| profile.arch,
        set: Profile::set_arch,
    };
    let arch = choice_row(editor, "C library", &arch);
    arch.set_subtitle("glibc supports multilib; musl does not");
    group.add(&arch);
    group
}

fn live(editor: &Rc<Editor>) -> adw::PreferencesGroup {
    let group = new_group(
        "Live session",
        "The live user and root default to password voidlinux. A custom root password is stored \
         in the profile and build script with owner-only permissions.",
    );
    group.add(&text_row(
        editor,
        "Hostname",
        |profile| &profile.live.hostname,
        |profile, hostname| profile.live.hostname = hostname,
    ));
    group.add(&text_row(
        editor,
        "Live user",
        |profile| &profile.live.user,
        |profile, user| profile.live.user = user,
    ));
    let password = adw::PasswordEntryRow::builder()
        .title("Root password (optional)")
        .build();
    bind_text(
        editor,
        &password,
        |profile| profile.live.root_password.as_deref().unwrap_or_default(),
        |profile, text| profile.live.root_password = (!text.is_empty()).then_some(text),
    );
    group.add(&password);
    group.add(&text_row(
        editor,
        "Locale",
        |profile| &profile.live.locale,
        |profile, locale| profile.live.locale = locale,
    ));
    group.add(&text_row(
        editor,
        "Keymap",
        |profile| &profile.live.keymap,
        |profile, keymap| profile.live.keymap = keymap,
    ));
    group.add(&text_row(
        editor,
        "Timezone",
        |profile| &profile.live.timezone,
        |profile, timezone| profile.live.timezone = timezone,
    ));
    group
}
