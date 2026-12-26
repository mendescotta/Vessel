// SPDX-License-Identifier: GPL-3.0-or-later
use crate::option::{Arch, Bootloader, Desktop, DisplayManager, Init, Preset, Userland};
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use serde::{Deserialize, Serialize};

const VERSION: i64 = 1;

/// What a live image contains, as its TOML file describes it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    version: i64,
    pub name: String,
    #[serde(default = "default_arch")]
    pub arch: Arch,
    pub init: Init,
    pub userland: Userland,
    /// Only packages of Void and those that the init system needs.
    #[serde(default)]
    pub vanilla: bool,
    pub bootloaders: Vec<Bootloader>,
    #[serde(default)]
    pub uefi_only: bool,
    #[serde(default)]
    pub desktops: Vec<Desktop>,
    #[serde(default = "default_display_manager")]
    pub display_manager: DisplayManager,
    #[serde(default = "default_kernel")]
    pub kernel: String,
    /// A folder that is copied over the root filesystem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overlay_dir: Option<String>,
    /// A script that runs inside the root filesystem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post_rootfs_hook: Option<String>,
    #[serde(default)]
    pub repos: Repositories,
    #[serde(default)]
    pub packages: Packages,
    #[serde(default)]
    pub services: Services,
    #[serde(default)]
    pub live: Live,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Repositories {
    pub presets: Vec<Preset>,
    /// Addresses or folders.
    pub custom: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Packages {
    /// In place of the base packages of the init system, unless empty.
    pub base: Vec<String>,
    /// In place of the packages of the desktops, unless empty.
    pub desktop: Vec<String>,
    pub extra: Vec<String>,
    pub exclude: Vec<String>,
    /// Keeps the downloaded packages in the image, to install without network.
    pub include_cache: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Services {
    pub enable: Vec<String>,
    pub disable: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Live {
    /// Kernel messages above this level are not shown on the console.
    pub loglevel: u8,
    pub hostname: String,
    pub locale: String,
    pub keymap: String,
    pub timezone: String,
    pub user: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_password: Option<String>,
}

#[derive(Debug)]
pub enum Error {
    Syntax(toml::de::Error),
    NoVersion,
    VersionType,
    Version(i64),
}

impl Profile {
    pub fn parse(text: &str) -> Result<Self, Error> {
        let table: toml::Table = text.parse().map_err(Error::Syntax)?;
        match table.get("version") {
            None => Err(Error::NoVersion),
            Some(toml::Value::Integer(VERSION)) => toml::from_str(text).map_err(Error::Syntax),
            Some(toml::Value::Integer(version)) => Err(Error::Version(*version)),
            Some(_) => Err(Error::VersionType),
        }
    }

    pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }

    /// The name as that of a file or folder, which never leads elsewhere.
    pub fn file_name(&self) -> String {
        match self.name.as_str() {
            "" | "." | ".." => "vessel".into(),
            name => name.replace('/', "-"),
        }
    }

    pub fn has_secret(&self) -> bool {
        self.live.root_password.is_some()
    }

    pub fn set_init(&mut self, init: Init) {
        self.init = init;
        if self.vanilla {
            self.repos.presets.clear();
        }
        self.add_required_presets();
    }

    pub fn set_arch(&mut self, arch: Arch) {
        self.arch = arch;
        if arch == Arch::X86_64Musl {
            let presets = &mut self.repos.presets;
            presets.retain(|preset| *preset != Preset::Multilib);
        }
    }

    pub fn set_vanilla(&mut self, is_vanilla: bool) {
        self.vanilla = is_vanilla;
        if is_vanilla {
            self.repos.presets = self.required_presets().into();
            self.repos.custom.clear();
            self.packages.extra.clear();
            self.packages.exclude.clear();
        }
    }

    pub fn add_required_presets(&mut self) {
        for preset in self.required_presets() {
            if !self.repos.presets.contains(preset) {
                self.repos.presets.push(*preset);
            }
        }
    }

    pub fn lacks_required_presets(&self) -> bool {
        let mut required = self.required_presets().iter();
        required.any(|preset| !self.repos.presets.contains(preset))
    }

    /// The repositories with the packages of the init system.
    pub fn required_presets(&self) -> &'static [Preset] {
        match self.init {
            Init::Runit => &[],
            Init::Dinit => &[Preset::Voidlab],
        }
    }
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            version: VERSION,
            name: "void-live".into(),
            arch: default_arch(),
            init: Init::Runit,
            userland: Userland::Gnu,
            vanilla: false,
            bootloaders: [Bootloader::Grub].into(),
            uefi_only: false,
            desktops: Vec::new(),
            display_manager: default_display_manager(),
            kernel: default_kernel(),
            overlay_dir: None,
            post_rootfs_hook: None,
            repos: Repositories::default(),
            packages: Packages::default(),
            services: Services::default(),
            live: Live::default(),
        }
    }
}

impl Default for Live {
    fn default() -> Self {
        Self {
            loglevel: 4,
            hostname: "void-live".into(),
            locale: "en_US.UTF-8".into(),
            keymap: "us".into(),
            timezone: "UTC".into(),
            user: "anon".into(),
            root_password: None,
        }
    }
}

fn default_arch() -> Arch {
    Arch::X86_64
}

fn default_display_manager() -> DisplayManager {
    DisplayManager::None
}

fn default_kernel() -> String {
    "linux".into()
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax(error) => write!(f, "invalid profile: {error}"),
            Self::NoVersion => write!(f, "invalid profile: missing `version`"),
            Self::VersionType => write!(f, "invalid profile: `version` must be an integer"),
            Self::Version(version) => write!(
                f,
                "unsupported profile version {version} (this vessel reads version {VERSION})"
            ),
        }
    }
}

impl core::error::Error for Error {}
