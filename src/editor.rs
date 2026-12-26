// SPDX-License-Identifier: GPL-3.0-or-later
use crate::files;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use vessel_core::{Checked, Profile};

/// The profile that the window edits.
pub struct Editor {
    current: RefCell<Rc<Checked>>,
    path: RefCell<Option<PathBuf>>,
    listeners: RefCell<Vec<Listener>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Edit,
    /// Another profile: every widget has to show it.
    Replace,
}

type Listener = Rc<dyn Fn(&Checked, Change)>;

impl Editor {
    pub fn new() -> Rc<Self> {
        let checked = files::check(Profile::default());
        Rc::new(Self {
            current: RefCell::new(Rc::new(checked)),
            path: RefCell::default(),
            listeners: RefCell::default(),
        })
    }

    pub fn current(&self) -> Rc<Checked> {
        self.current.borrow().clone()
    }

    /// The file of the profile, if it has one.
    pub fn path(&self) -> Option<PathBuf> {
        self.path.borrow().clone()
    }

    pub fn set_path(&self, path: PathBuf) {
        self.path.replace(Some(path));
    }

    pub fn edit(&self, change: impl FnOnce(&mut Profile)) {
        let current = self.current();
        let mut profile = current.profile().clone();
        change(&mut profile);
        if profile != *current.profile() {
            self.set(profile, Change::Edit);
        }
    }

    pub fn open(&self, profile: Profile, path: Option<PathBuf>) {
        self.path.replace(path);
        self.set(profile, Change::Replace);
    }

    /// Calls `listener` now and after every change. It may edit the profile.
    pub fn follow(&self, listener: impl Fn(&Checked, Change) + 'static) {
        listener(&self.current(), Change::Replace);
        self.listeners.borrow_mut().push(Rc::new(listener));
    }

    fn set(&self, profile: Profile, change: Change) {
        self.current.replace(Rc::new(files::check(profile)));
        let listeners = self.listeners.borrow().clone();
        for listener in listeners {
            listener(&self.current(), change);
        }
    }
}
