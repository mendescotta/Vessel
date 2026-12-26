// SPDX-License-Identifier: GPL-3.0-or-later
//! The profile of a live image and the script that builds it, without an operating
//! system.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod bootloader;
pub mod check;
pub mod contents;
pub mod host;
pub mod option;
pub mod profile;
pub mod repository;
pub mod script;
mod shell;

pub use check::{Checked, ValidProfile};
pub use profile::Profile;
