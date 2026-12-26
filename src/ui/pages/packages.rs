// SPDX-License-Identifier: GPL-3.0-or-later
use super::names::{Names, names_group};
use super::{issues, new_page};
use crate::editor::Editor;
use crate::ui::files::Kind;
use crate::ui::rows::{Location, location_row};
use adw::prelude::*;
use std::rc::Rc;
use vessel_core::check::Field;

const FIELDS: &[Field] = &[
    Field::Packages,
    Field::Services,
    Field::Overlay,
    Field::Hook,
];

const LISTS: [Names; 4] = [
    Names {
        title: "Extra packages",
        description: "Installed in addition to the selected components.",
        are_packages: true,
        get: |profile| &profile.packages.extra,
        get_mut: |profile| &mut profile.packages.extra,
    },
    Names {
        title: "Excluded packages",
        description: "Ignored by xbps, including as dependencies.",
        are_packages: false,
        get: |profile| &profile.packages.exclude,
        get_mut: |profile| &mut profile.packages.exclude,
    },
    Names {
        title: "Enable services",
        description: "Added to the selected components' services.",
        are_packages: false,
        get: |profile| &profile.services.enable,
        get_mut: |profile| &mut profile.services.enable,
    },
    Names {
        title: "Disable services",
        description: "Removed even if a component enables them.",
        are_packages: false,
        get: |profile| &profile.services.disable,
        get_mut: |profile| &mut profile.services.disable,
    },
];

pub(super) fn build(editor: &Rc<Editor>) -> adw::PreferencesPage {
    let page = new_page(
        "Packages & customisation",
        "Add packages and services after choosing the base system. Vanilla profiles leave the \
         package lists empty.",
    );
    page.add(&issues(editor, FIELDS));
    for names in &LISTS {
        page.add(&names_group(editor, names));
    }
    let files = adw::PreferencesGroup::builder().title("Customisation");
    let files = files.build();
    let overlay = Location {
        title: "Overlay folder",
        kind: Kind::Folder,
        get: |profile| &profile.overlay_dir,
        get_mut: |profile| &mut profile.overlay_dir,
    };
    files.add(&location_row(editor, overlay));
    let hook = Location {
        title: "Post-rootfs hook script",
        kind: Kind::File,
        get: |profile| &profile.post_rootfs_hook,
        get_mut: |profile| &mut profile.post_rootfs_hook,
    };
    files.add(&location_row(editor, hook));
    page.add(&files);
    page
}
