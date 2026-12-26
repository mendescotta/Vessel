// SPDX-License-Identifier: GPL-3.0-or-later
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

const LABEL_LENGTH: usize = 32;

/// One word for bash, with nothing in it expanded.
pub(crate) fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

pub(crate) fn words(items: &[String]) -> String {
    let words: Vec<_> = items.iter().map(|item| quote(item)).collect();
    words.join(" ")
}

/// A volume label that every firmware can read.
pub(crate) fn iso_label(name: &str) -> String {
    let chars = name.chars().take(LABEL_LENGTH).map(|c| {
        if c.is_ascii_alphanumeric() {
            c.to_ascii_uppercase()
        } else {
            '_'
        }
    });
    let label: String = chars.collect();
    if label.is_empty() {
        "VOID_LIVE".into()
    } else {
        label
    }
}

/// A title without the characters that the menus of the bootloaders would expand.
pub(crate) fn menu_title(name: &str) -> String {
    let title = name.replace(['"', '\'', '\\', '$', '`', '\n', '{', '}'], "");
    if title.trim().is_empty() {
        "Void Linux live".into()
    } else {
        title
    }
}
