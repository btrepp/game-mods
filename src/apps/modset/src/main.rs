//! modset: make a game's folder match a list of mods.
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
mod game_id;
mod index;
mod package_id;
mod plan;
mod recipe;
mod rel_path;
mod report;
mod resolve;
mod state;
mod steam;
mod targets;
mod write;

use anyhow::{Context, Result};
use args::Command;

fn main() -> Result<()> {
    let args = args::parse(std::env::args().skip(1))?;
    let config = config::load(&args.config)?;
    let wanted = resolve::by_game(config::enabled(&config.mods), |id| {
        index::package(&config.index, &config.overrides, id)
    })?;
    let steam = steam::installed(args.steam.as_deref())?;
    for (game, packages) in
        targets::find(wanted, &config.index, &config.overrides, &steam)?.values()
    {
        update(args.command, game, packages).with_context(|| game.name.clone())?;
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
