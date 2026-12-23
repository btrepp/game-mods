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

use anyhow::{Context, Result};
use args::Command;

fn main() -> Result<()> {
    let args = args::parse(std::env::args().skip(1))?;
    let config = config::load(&args.config)?;
    for (app_id::AppId(app_id), mods) in &config.games {
        run_game(&args, &config, *app_id, mods).with_context(|| format!("Steam app {app_id}"))?;
    }
    Ok(())
}

fn run_game(
    args: &args::Args,
    config: &config::Config,
    app_id: u32,
    mods: &config::Mods,
) -> Result<()> {
    let game = game::find(args.steam.as_deref(), app_id)?;
    let packages = resolve::closure(config::enabled(mods), |id| {
        index::package(&config.index, &config.overrides, id)
    })?;
    report::game(&game, &packages);
    game::check(&game, app_id, &packages)?;
    let wanted = collect::files(&packages)?;
    let owned = state::load(&game.dir)?;
    let plan = plan::make(wanted, &owned, |path| game_dir::digest(&game.dir, path))?;
    report::plan(&plan);
    match args.command {
        Command::Plan => return Ok(()),
        Command::Apply => write::apply(&game.dir, &plan, &owned)?,
    }
    report::done(&packages);
    Ok(())
}
