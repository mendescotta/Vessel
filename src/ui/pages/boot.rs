// SPDX-License-Identifier: GPL-3.0-or-later
use super::{issues, new_page};
use crate::editor::Editor;
use crate::ui::rows::{member_rows, switch_row};
use adw::prelude::*;
use gtk::glib;
use std::rc::Rc;
use vessel_core::Profile;
use vessel_core::bootloader::Owners;
use vessel_core::check::Field;
use vessel_core::option::Bootloader;

pub(super) fn build(editor: &Rc<Editor>) -> adw::PreferencesPage {
    let page = new_page(
        "Boot",
        "Pick one or more bootloaders, or none if you add your own. The first one in the list \
         that supports a firmware path boots it, so rEFInd (UEFI only) needs GRUB for BIOS \
         machines.",
    );
    page.add(&issues(editor, &[Field::Bootloaders]));
    page.add(&bootloaders(editor));
    page.add(&firmware(editor));
    page
}

fn bootloaders(editor: &Rc<Editor>) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title("Bootloaders");
    let group = group.build();
    let rows = member_rows(
        editor,
        &Bootloader::OFFERED,
        Bootloader::label,
        |profile| &profile.bootloaders,
        |profile| &mut profile.bootloaders,
    );
    for (row, bootloader) in rows.iter().zip(Bootloader::OFFERED) {
        row.set_subtitle(if bootloader.boots_bios() {
            "BIOS and UEFI"
        } else {
            "UEFI only"
        });
        group.add(row);
    }
    group
}

fn firmware(editor: &Rc<Editor>) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder().title("Firmware").build();
    let uefi_only = switch_row(
        editor,
        "UEFI-only ISO",
        |profile| profile.uefi_only,
        |profile, is_active| profile.uefi_only = is_active,
    );
    uefi_only.set_subtitle("Skip BIOS boot entirely");
    group.add(&uefi_only);
    let coverage = adw::ActionRow::builder().title("Coverage").build();
    group.add(&coverage);
    editor.follow(glib::clone!(
        #[weak]
        coverage,
        move |checked, _| coverage.set_subtitle(&describe_coverage(checked.profile()))
    ));
    group
}

fn describe_coverage(profile: &Profile) -> String {
    let owners = Owners::of(profile);
    let label = |owner: Option<Bootloader>| owner.map_or("none", Bootloader::label);
    let bios = if profile.uefi_only {
        "skipped"
    } else {
        label(owners.bios)
    };
    format!("BIOS: {bios} · UEFI: {}", label(owners.uefi))
}
