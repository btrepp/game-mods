//! What a package is (`modset.toml`): data only, nothing in it runs at install time.

use crate::app_id::AppId;
use crate::digest::Digest;
use crate::dll_name::DllName;
use crate::link::Link;
use crate::lock::Locked;
use crate::package_id::PackageId;
use crate::rel_path::RelPath;
use crate::settings::Settings;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub const FILE: &str = "modset.toml";

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Manifest {
    pub description: String,
    #[serde(default)]
    pub target: Target,
    #[serde(default)]
    pub requires: BTreeMap<PackageId, Requirement>,
    #[serde(default)]
    pub executable: Vec<RelPath>,
    /// Steam launch option.
    pub launch: Option<String>,
    /// DLLs in the game folder that Proton should use over its own.
    #[serde(default)]
    pub dll_overrides: Vec<DllName>,
    /// Why modset can't install it yet, and what to do instead.
    pub by_hand: Option<String>,
    /// Someone else's zip that the files are in, if they're not in the package itself.
    pub source: Option<Source>,
    /// Path in the package → where it goes; folders bring everything in them.
    #[serde(default)]
    pub files: BTreeMap<RelPath, RelPath>,
    /// Its settings file, which is ini-style.
    pub config: Option<RelPath>,
    /// Values for that file, unless a mod that requires this or the player's list says otherwise.
    #[serde(default)]
    pub settings: Settings,
}

/// Written `true`, or `{ settings = … }` to override some of its settings.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(try_from = "Written")]
pub struct Requirement {
    pub settings: Settings,
}

#[derive(Deserialize)]
#[serde(untagged, expecting = "expected true, or a table with settings")]
enum Written {
    Required(bool),
    With(With),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct With {
    settings: Settings,
}

impl TryFrom<Written> for Requirement {
    type Error = &'static str;
    fn try_from(written: Written) -> Result<Self, Self::Error> {
        match written {
            Written::Required(true) => Ok(Self::default()),
            Written::Required(false) => Err("leave it out if it isn't required"),
            Written::With(With { settings }) => Ok(Self { settings }),
        }
    }
}

/// The game it's for. A mod loader for many games leaves out what it doesn't know.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Target {
    pub steam: Option<AppId>,
    /// The Steam build it was tested on. Others only get a warning.
    pub tested_build: Option<u32>,
    /// The folder with the game's program, which `%EXE_DIR%` stands for in every package.
    pub exe_dir: Option<RelPath>,
    /// Files the game must have, such as ones that only its Linux build has.
    #[serde(default)]
    pub has: Vec<RelPath>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub url: Link,
    pub sha256: Digest,
}

#[derive(Clone, Debug)]
pub enum Origin {
    /// `root` is the folder in the zip that has the manifest.
    Download {
        locked: Box<Locked>,
        root: RelPath,
        zip: Vec<u8>,
    },
    /// A folder.
    Local(PathBuf),
}

#[derive(Clone, Debug)]
pub struct Package {
    pub origin: Origin,
    pub manifest: Manifest,
}
