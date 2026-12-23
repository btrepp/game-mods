//! modset: make a game's folder match a list of mods.
//!
//!     modset plan   [GAME…]   # show what would change
//!     modset apply  [GAME…]   # change it
//!     modset update [GAME…]   # pick the newest releases
//!
//! Each game has a list, `~/.config/modset/games/<name>.toml`, and a `.lock` beside it with
//! exactly what was picked. Packages come from wherever their names say. See README.md.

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
mod fetch;
mod folder;
mod game;
mod game_dir;
mod game_id;
mod github;
mod ini;
mod launch;
mod lock;
mod manifest;
mod package_id;
mod plan;
mod rel_path;
mod report;
mod resolve;
mod settings;
mod state;
mod steam;
mod write;

use anyhow::{Context, Result, bail};
use args::{Args, Command};
use game::Game;
use game_id::GameId;
use std::collections::BTreeMap;

/// What every game's run needs.
struct Setup {
    args: Args,
    steam: BTreeMap<app_id::AppId, Game>,
}

fn main() -> Result<()> {
    let args = args::parse(std::env::args().skip(1))?;
    let listed = config::games(&args.config)?;
    let games = if args.games.is_empty() {
        listed
    } else {
        args.games.clone()
    };
    let steam = steam::installed(args.steam.as_deref())?;
    let setup = Setup { args, steam };
    let mut dirs = Vec::new();
    for id in games {
        dirs.extend(run_game(&setup, &id).with_context(|| id.to_string())?);
    }
    if setup.args.games.is_empty() && setup.args.command != Command::Update {
        let modded = setup
            .steam
            .values()
            .filter(|game| game.dir.join(state::FILE).exists());
        modded
            .filter(|game| !dirs.contains(&game.dir))
            .for_each(report::unlisted);
    }
    Ok(())
}

/// Carries out the command for one game, and returns its folder if that was looked at.
fn run_game(setup: &Setup, id: &GameId) -> Result<Option<std::path::PathBuf>> {
    let Setup { args, steam } = setup;
    let list = config::list(&args.config, id)?;
    let lock_file = config::lock_file(&args.config, id);
    let lock = lock::load(&lock_file)?;
    let keep = match args.command {
        Command::Update => &lock::Lock::default(),
        Command::Plan | Command::Apply => &lock,
    };
    let packages = resolve::packages(config::enabled(&list), |id| match list.patch.get(id) {
        Some(patch) => folder::package(&patch.path),
        None => fetch::package(id, keep),
    })?;
    let app = match (resolve::steam_app(&packages)?, list.game.steam) {
        (Some(mods), Some(listed)) if mods != listed => {
            bail!("its mods are for {mods}, not {listed}")
        }
        (Some(app), _) | (None, Some(app)) => Some(app),
        (None, None) if packages.is_empty() => lock.steam,
        (None, None) => None,
    };
    let picked = lock::of(app, &packages);
    if args.command != Command::Plan && picked != lock {
        lock::save(&lock_file, &picked)?;
    }
    if args.command == Command::Update {
        report::updated(id, &lock, &picked);
        return Ok(None);
    }
    let game = game::locate(id, list.game.path.as_deref(), app, steam)?;
    update(&setup.args, &game, &list, &packages)?;
    Ok(Some(game.dir))
}

/// Makes one game match its list, or for `plan`, says what that would change.
fn update(
    args: &Args,
    game: &Game,
    list: &config::ModList,
    packages: &resolve::Packages,
) -> Result<()> {
    report::game(game, packages);
    game::check(game, packages)?;
    // With every mod off, their settings and launch option go too.
    let none = settings::Settings::new();
    let (settings, launch) = if packages.is_empty() {
        (&none, None)
    } else {
        (&list.settings, list.game.launch.as_ref())
    };
    let state = state::load(&game.dir)?;
    let mut wanted = collect::files(packages)?;
    settings::overlay(settings, &mut wanted)?;
    let plan = plan::make(wanted, settings, &state.files, |path| {
        game_dir::read(&game.dir, path)
    })?;
    report::plan(&plan);
    let launch = launch::wanted(launch, packages);
    let apply = args.command == Command::Apply;
    let mut after = if apply {
        write::apply(&game.dir, &plan, &state)?
    } else {
        state
    };
    let ours = launch::update(
        game,
        &launch,
        after.launch.as_ref(),
        args.cdp.as_ref(),
        apply,
    );
    if apply {
        after.launch = ours;
        state::save(&game.dir, &after)?;
        say!("  done");
    }
    Ok(())
}
