//! What a package is (`modset.toml`): data only, nothing in it runs at install time.

use crate::app_id::AppId;
use crate::choice::Choices;
use crate::digest::Digest;
use crate::dll_name::DllName;
use crate::link::Link;
use crate::lock::Locked;
use crate::package_id::PackageId;
use crate::platform::Platform;
use crate::rel_path::RelPath;
use crate::settings::Settings;
use crate::written::Written;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub const FILE: &str = "modset.toml";

#[derive(Clone, Debug, Deserialize)]
#[serde(try_from = "Written")]
pub struct Manifest {
    pub description: String,
    /// Missing from a mod loader that works with several.
    pub game: Option<Game>,
    /// Each with the settings to override in it.
    pub requires: BTreeMap<PackageId, Settings>,
    /// Why modset can't install it yet, and what to do instead.
    pub by_hand: Option<String>,
    /// What it has for which builds of the game. Empty for a game, or a
    /// set of mods that has nothing of its own.
    pub platforms: BTreeMap<Platform, Variant>,
    /// Changes to the packages it brings in. Only for a set, and only the one that's applied has
    /// a say.
    pub overrides: Choices,
    /// Its settings file, which is ini-style.
    pub settings_file: Option<RelPath>,
    /// Values for that file, unless something that requires this says otherwise.
    pub settings: Settings,
}

/// What it says about a game, if it's a game's own package.
pub fn game_facts(manifest: &Manifest) -> Option<&GameFacts> {
    match &manifest.game {
        Some(Game::Is(facts)) => Some(facts),
        Some(Game::For(_)) | None => None,
    }
}

/// What a package has for one build of the game.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variant {
    /// Someone else's archive that the files are in, if they're not in the package itself.
    pub source: Option<Source>,
    /// Path in the package → where it goes; folders bring everything in them.
    #[serde(default)]
    pub files: BTreeMap<RelPath, RelPath>,
    #[serde(default)]
    pub launch: Launch,
}

/// What Steam's launch option has to do.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Launch {
    /// Starts the game, which is `%command%`.
    pub command: Option<String>,
    /// DLLs in the game folder that Proton should use over its own.
    #[serde(default)]
    pub dll_overrides: Vec<DllName>,
}

/// Written `game = "github:…"` in a mod, and as a table in the game's own package.
#[derive(Clone, Debug, Deserialize)]
#[serde(
    untagged,
    expecting = "expected the game's package, or a table with steam and exe-dir if this is it"
)]
pub enum Game {
    For(PackageId),
    Is(GameFacts),
}

/// What mods need to know about a game.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct GameFacts {
    pub steam: Option<AppId>,
    /// The folder with the game's program, which `%EXE_DIR%` stands for in every package.
    pub exe_dir: Option<RelPath>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub url: Link,
    pub sha256: Digest,
}

#[derive(Clone, Debug)]
pub enum Origin {
    Download {
        locked: Box<Locked>,
        /// Only a `modset.toml` when absent.
        archive: Option<OwnArchive>,
    },
    /// A folder.
    Local(PathBuf),
}

/// The archive that a package came in.
#[derive(Clone, Debug)]
pub struct OwnArchive {
    /// The folder in it that has the manifest.
    pub root: RelPath,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct Package {
    pub origin: Origin,
    pub manifest: Manifest,
}
