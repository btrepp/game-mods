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
mod choice;
mod collect;
mod config;
mod dest;
mod detect;
mod digest;
mod dirs;
mod dll_name;
mod download;
mod edit;
mod edit_game;
mod edit_set;
mod fetch;
mod folder;
mod game;
mod game_choice;
mod game_dir;
mod github;
mod ini;
mod launch;
mod link;
mod list_name;
mod lock;
mod manage;
mod manifest;
mod package_id;
mod plan;
mod platform;
mod program;
mod rel_path;
mod report;
mod resolve;
mod settings;
mod state;
mod steam;
mod unpack;
mod write;
mod written;

use anyhow::{Context, Result, bail};
use args::{Args, Asked, Command};
use game::Game;
use list_name::ListName;
use std::collections::BTreeMap;

/// What every game's run needs.
struct Setup {
    args: Args,
    steam: BTreeMap<app_id::AppId, Game>,
}

fn main() -> Result<()> {
    match args::parse(std::env::args().skip(1))? {
        Asked::Run(args) => run(args),
        Asked::Manage(asked) => manage::run(&asked),
        Asked::Help => {
            say!("{}", args::USAGE);
            Ok(())
        }
    }
}

fn run(args: Args) -> Result<()> {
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
fn run_game(setup: &Setup, id: &ListName) -> Result<Option<std::path::PathBuf>> {
    let Setup { args, steam } = setup;
    let list = config::list(&args.config, id)?;
    let lock_file = config::lock_file(&args.config, id);
    let lock = lock::load(&lock_file)?;
    let set = list.set.as_ref();
    let picks = lock::picks(&lock, set);
    let keep = match args.command {
        Command::Update => &[],
        Command::Plan | Command::Apply => picks,
    };
    let package = |id: &package_id::PackageId| {
        let place = list.mods.get(id).and_then(|choice| choice.place.as_ref());
        fetch::package(id, place, keep, &args.config)
    };
    let game = list.game.package.as_ref();
    let packages = resolve::packages(config::enabled(&list), game, package)?;
    let place = game::which(&list, &lock, &packages);
    let picked = lock::with(&lock, set, place.clone(), &packages);
    if args.command != Command::Plan && picked != lock {
        lock::save(&lock_file, &picked)?;
    }
    if args.command == Command::Update {
        report::updated(id, picks, lock::picks(&picked, set));
        return Ok(None);
    }
    let place = place.context(
        "which game is this? None of its mods say, so put game = and its package, or game.steam = and its app ID, at the top",
    )?;
    let game = game::locate(id, place, steam)?;
    update(&setup.args, id, &game, &list, &packages)?;
    Ok(Some(game.dir))
}

/// Makes one game match its list, or for `plan`, says what that would change.
fn update(
    args: &Args,
    id: &ListName,
    game: &Game,
    list: &config::ModList,
    packages: &resolve::Packages,
) -> Result<()> {
    report::game(game, packages, list);
    let exe_dir = match &list.game.exe_dir {
        Some(dir) => Some(dir),
        None => resolve::game(packages).and_then(|facts| facts.exe_dir.as_ref()),
    };
    let platform = detect::platform(&game.dir, exe_dir);
    let chosen = platform::choose(packages, &list.mods, platform)?;
    // With every mod off, their settings and launch option go too.
    let (settings, launch) = if resolve::no_mods(packages) {
        (settings::Fixed::new(), None)
    } else {
        (
            settings::merge(&list.mods, packages, exe_dir)?,
            list.launch.command.as_ref(),
        )
    };
    let state = state::load(&game.dir)?;
    one_list(args, id, &state)?;
    if game::is_updated(game, state.build) {
        say!(
            "  {} has updated since you last applied, so if a mod misbehaves, that may be why",
            game.name
        );
    }
    warn_missing(game, &list.mods, &chosen, exe_dir)?;
    let mut wanted = collect::files(&chosen, exe_dir, &list.mods)?;
    settings::overlay(&settings, &mut wanted)?;
    game::check_roots(game, wanted.keys())?;
    let plan = plan::make(wanted, &settings, &state, |dest| {
        game_dir::read(game::root(game, dest.root)?, &dest.path)
    })?;
    report::plan(&plan);
    let launch = launch::wanted(launch, &chosen, packages);
    let apply = args.command == Command::Apply;
    let mut after = if apply {
        write::apply(game, &plan, &state)?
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
        after.list = (!packages.is_empty()).then(|| id.clone());
        after.build = game::build(game).filter(|_| !packages.is_empty());
        state::save(&game.dir, &after)?;
        say!("  done");
    }
    Ok(())
}

/// Two lists for one game would keep removing each other's mods.
fn one_list(args: &Args, id: &ListName, state: &state::State) -> Result<()> {
    match &state.list {
        Some(other) if other != id && config::list_file(&args.config, other).exists() => bail!(
            "this game already follows your list {other}, and it can only follow one; put the \
             mods in there, or delete that list"
        ),
        Some(_) | None => Ok(()),
    }
}

/// Only a warning: another version of the same mod may have other files.
fn warn_missing(
    game: &Game,
    choices: &choice::Choices,
    packages: &platform::AllChosen,
    exe_dir: Option<&rel_path::RelPath>,
) -> Result<()> {
    let exists = |dest: &dest::Dest| {
        game::root(game, dest.root).is_ok_and(|root| root.join(dest.path.as_str()).exists())
    };
    for (id, chosen) in packages {
        if choices.get(id).is_some_and(|choice| choice.external) {
            for dest in collect::missing(chosen.variant, exe_dir, exists)? {
                say!("  warning: your list says {id} is already installed, but {dest} isn't there");
            }
        }
    }
    Ok(())
}
