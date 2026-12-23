//! modset: make a Steam game's folder match a list of mods.
//!
//!     modset plan  [--config FILE] [--steam DIR]   # show what would change
//!     modset apply [--config FILE] [--steam DIR]   # change it
//!
//! The list is `~/.config/modset/mods.toml`; packages come from an index of
//! `owner/name.toml` files. See README.md.

/// `println!` that ends quietly when stdout closes instead of panicking.
macro_rules! say {
    ($($t:tt)*) => {{
        use std::io::Write as _;
        if writeln!(std::io::stdout(), $($t)*).is_err() {
            std::process::exit(0);
        }
    }};
}

mod app_id;
mod archive;
mod args;
mod collect;
mod config;
mod dependency;
mod digest;
mod dirs;
mod download;
mod folder;
mod game;
mod game_dir;
mod index;
mod package_id;
mod plan;
mod recipe;
mod rel_path;
mod report;
mod resolve;
mod state;
mod write;

use anyhow::{Context, Result, bail};
use args::Command;

fn main() -> Result<()> {
    let args = args::parse(std::env::args().skip(1))?;
    let config = config::load(&args.config)?;
    let mut wanted = resolve::by_game(config::enabled(&config.mods), |id| {
        index::package(&config.index, &config.overrides, id)
    })?;
    let games = game::installed(args.steam.as_deref())?;
    if let Some(app) = wanted.keys().find(|app| !games.contains_key(app)) {
        bail!("your list has mods for {app}, which isn't installed");
    }
    for (app, game) in games {
        let packages = wanted.remove(&app).unwrap_or_default();
        // A game with no mods listed still needs a look if modset put files in it before.
        if !packages.is_empty() || game.dir.join(state::FILE).exists() {
            update(args.command, &game, &packages).with_context(|| app.to_string())?;
        }
    }
    Ok(())
}

fn update(command: Command, game: &game::Game, packages: &resolve::Packages) -> Result<()> {
    report::game(game, packages);
    game::check(game, packages)?;
    let owned = state::load(&game.dir)?;
    let wanted = collect::files(packages)?;
    let plan = plan::make(wanted, &owned, |path| game_dir::digest(&game.dir, path))?;
    report::plan(&plan);
    match command {
        Command::Plan => return Ok(()),
        Command::Apply => write::apply(&game.dir, &plan, &owned)?,
    }
    report::done(packages);
    Ok(())
}
