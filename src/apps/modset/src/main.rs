//! modset: make a game's folder match a set of mods.
//!
//!     modset add    SET MOD   # put a mod in a set
//!     modset plan   SET       # show what would change
//!     modset apply  SET       # change it
//!     modset update SET       # pick the newest versions
//!     modset launch COMMAND   # what Steam starts instead of the game
//!
//! A set is `~/.config/modset/sets/<name>.toml`, with a `.lock` beside it with exactly what was
//! picked. Packages come from wherever their names say. See docs/modset/ in the repo.

/// `println!` that ends quietly when stdout closes instead of panicking.
macro_rules! say {
    ($($t:tt)*) => {{
        use std::io::Write as _;
        if writeln!(std::io::stdout(), $($t)*).is_err() {
            std::process::exit(0);
        }
    }};
}

mod agreed;
mod anti_cheat;
mod app_data;
mod app_id;
mod archive;
mod args;
mod ask;
mod auto_update;
mod bisect;
mod browser;
mod browser_downloads;
mod by_hand;
#[cfg(target_os = "linux")]
mod canvas;
mod chain;
mod channel;
mod choice;
mod collect;
mod config;
mod content;
mod control;
mod copies;
mod definition;
mod dest;
mod detect;
mod difference;
mod digest;
mod dirs;
mod download;
mod edit;
mod edit_set;
mod edits;
mod fetch;
mod folder;
mod game;
mod game_dir;
mod game_files;
mod git;
mod git_files;
mod git_folder;
mod git_history;
mod git_object;
mod git_pack;
mod github;
mod held;
mod hide;
mod home;
mod launch;
mod launch_debug;
mod launch_file;
mod layers;
mod levels;
mod link;
mod lock;
mod lock_folder;
mod manage;
mod manifest;
mod manual;
#[cfg(target_os = "linux")]
mod menu;
#[cfg(target_os = "linux")]
mod menu_look;
mod moment;
mod moving;
mod narrow;
mod newer;
mod nexus_file;
mod old_locks;
mod over;
mod own_files;
mod package_id;
#[cfg(target_os = "linux")]
mod pads;
mod pick;
mod pkt_line;
mod plan;
mod platform;
#[cfg(target_os = "linux")]
mod popup;
mod program;
mod proton;
mod rel_path;
mod report;
mod resolve;
mod sandbox;
mod sandbox_files;
mod self_update;
mod set_name;
mod settings;
mod shipped_lock;
mod start;
mod state;
mod steam;
mod steam_client;
mod tag;
mod takes;
mod tools;
mod tree;
mod tweaks;
mod undo;
mod undone;
mod unpack;
mod update_sets;
mod vdf;
mod version;
mod versions;
#[cfg(target_os = "linux")]
mod which_set;
#[cfg(target_os = "linux")]
mod window;
mod write;
mod written;
mod written_game;
mod written_game_place;
mod written_requires;
mod written_settings;
mod written_variant;

use anyhow::{Context, Result, bail};
use args::{Args, Asked, Command};
use choice::{Choices, GamePlace};
use game::Game;
use home::Homes;
use moving::Leaving;
use package_id::PackageId;
use resolve::Packages;
use set_name::SetName;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq)]
enum How {
    /// Only say what would change.
    Plan,
    /// Nobody's there to ask, so stop at whatever needs them. Otherwise like `Plan`.
    Check,
    Apply,
    /// As Steam starts the game, so it isn't running yet and its launch option is right.
    AtStart,
}

fn main() -> Result<()> {
    match args::parse(std::env::args().skip(1))? {
        Asked::Run(args) => {
            let (config, applied) = (args.config.clone(), args.command == Command::Apply);
            run(args)?;
            if applied {
                auto_update::start(&config);
            }
            Ok(())
        }
        Asked::Manage(asked) => manage::run(&asked),
        Asked::Launch(game) => start::run(&game),
        Asked::Help => {
            say!("{}", args::USAGE);
            Ok(())
        }
    }
}

fn run(args: Args) -> Result<()> {
    let steam = steam::installed(args.steam.as_deref())?;
    run_set(&args, &steam).with_context(|| args.set.to_string())
}

fn run_set(args: &Args, steam: &BTreeMap<app_id::AppId, Game>) -> Result<()> {
    let lock_file = config::lock_file(&args.config, &args.set);
    let lock = lock::load(&lock_file)?;
    match args.command {
        Command::Update | Command::Undo => bisect::check_none(&args.config, &args.set)?,
        Command::Plan | Command::Apply | Command::Unapply | Command::Bisect(_) => {}
    }
    let picked = match args.command {
        Command::Unapply => return unapply(args, lock.game, steam),
        Command::Undo => return undo::run(&args.config, &args.set, &lock),
        Command::Bisect(answer) => return bisect(args, answer, steam),
        Command::Update => newer::pick(&args.config, &args.set, &lock.packages, &[])?,
        Command::Plan | Command::Apply => pick::set(&args.config, &args.set, &lock.packages)?,
    };
    known_game(&args.set, &picked.packages)?;
    if args.command == Command::Update && picked.lock.packages != lock.packages {
        old_locks::keep(&args.config, &args.set, &lock)?;
    }
    if args.command != Command::Plan && picked.lock != lock {
        lock::save(&lock_file, &picked.lock)?;
    }
    if args.command == Command::Update {
        undone::forget(&args.config, &args.set)?;
        held::forget(&args.set)?;
        report::updated(&args.set, &lock.packages, &picked.lock.packages);
        return Ok(());
    }
    let place = picked.lock.game.context(
        "its game isn't on Steam, so say where it is, with a game-path in your set's [override]",
    )?;
    let game = game::locate(&args.set, place, steam)?;
    let how = match args.command {
        Command::Plan => How::Plan,
        Command::Apply
        | Command::Unapply
        | Command::Update
        | Command::Undo
        | Command::Bisect(_) => How::Apply,
    };
    let (config, set) = (&args.config, &args.set);
    update(config, set, how, &game, &picked.overrides, &picked.packages)
}

/// Puts what's next in the game too, as there's nothing to say about it before that.
fn bisect(
    args: &Args,
    answer: Option<bisect::Answer>,
    steam: &BTreeMap<app_id::AppId, Game>,
) -> Result<()> {
    let (config, set) = (&args.config, &args.set);
    let apply = Args {
        command: Command::Apply,
        set: set.clone(),
        config: config.clone(),
        steam: args.steam.clone(),
    };
    loop {
        let lock = lock::load(&config::lock_file(config, set))?;
        let before = bisect::in_game(set, &lock, steam)?;
        let after = bisect::run(config, set, answer, &lock, steam)?;
        let applied = run_set(&apply, steam);
        if applied.is_ok()
            && answer.is_some()
            && bisect::is_on(config, set)
            && bisect::in_game(set, &lock, steam)? == before
        {
            say!("  that's the same as before to play, so your answer is too");
            continue;
        }
        say!("\n{after}");
        return applied.with_context(|| {
            format!("it isn't in the game yet, so first sort this out and run `modset apply {set}`")
        });
    }
}

/// Stops if neither the set nor any of its mods says which game it's for.
fn known_game(set: &SetName, packages: &Packages) -> Result<()> {
    match resolve::game(packages) {
        Some(_) => Ok(()),
        None => bail!(
            "its mods work with several games, so say which: `modset add {set} GAME`, with the game's address"
        ),
    }
}

/// Gives a game that's about to start another set, or none in place of `now`.
#[cfg(target_os = "linux")]
fn switch(game: &Game, now: Option<&SetName>, to: Option<&SetName>) -> Result<()> {
    let config = &dirs::config()?;
    let (nothing, none) = (Packages::new(), Choices::new());
    match (now, to) {
        (_, Some(set)) => {
            let lock = lock::load(&config::lock_file(config, set))?;
            let picked = pick::set(config, set, &lock.packages)?;
            lock::save(&config::lock_file(config, set), &picked.lock)?;
            update(
                config,
                set,
                How::AtStart,
                game,
                &picked.overrides,
                &picked.packages,
            )
        }
        (Some(set), None) => update(config, set, How::AtStart, game, &none, &nothing),
        (None, None) => Ok(()),
    }
}

/// The same as applying a set with nothing in it.
fn unapply(
    args: &Args,
    place: Option<GamePlace>,
    steam: &BTreeMap<app_id::AppId, Game>,
) -> Result<()> {
    let place = place.context("it hasn't been applied")?;
    let game = game::locate(&args.set, place, steam)?;
    match state::load(&game)?.set {
        Some(set) if set == args.set => {}
        Some(other) => bail!("{} has {other} applied instead", game.name),
        None => bail!("{} has no set applied", game.name),
    }
    let (nothing, none) = (Packages::new(), Choices::new());
    update(&args.config, &args.set, How::Apply, &game, &none, &nothing)
}

/// Makes a game match a set, or for `plan`, says what that would change.
fn update(
    config: &Path,
    set: &SetName,
    how: How,
    game: &Game,
    overrides: &Choices,
    packages: &Packages,
) -> Result<()> {
    report::game(game, packages, overrides);
    report::clashes(&versions::settle(packages, overrides, newer::has).1);
    anti_cheat::warn(game, packages);
    let homes = &home::find(packages)?;
    let platform = detect::platform(&game.dir);
    let chosen = platform::choose(packages, overrides, platform)?;
    let mut tools = tools::Tools::default();
    let settings = settings::collect(packages, &mut tools, homes)?;
    let preferences = config::preferences(config)?;
    let (state, any_mods) = (state::load(game)?, !resolve::no_mods(packages));
    let apply = match how {
        How::Plan | How::Check => false,
        How::Apply | How::AtStart => true,
    };
    if let Some(other) = state.set.as_ref().filter(|other| *other != set) {
        say!("  instead of {other}");
    }
    if game::is_updated(game, state.build) {
        say!(
            "  {} has updated since you last applied, so if a mod misbehaves, that may be why",
            game.name
        );
    }
    let before = in_layer(game, state.overlay)?;
    let overlay = if any_mods {
        layers::suit(preferences.files, game)
    } else {
        state.overlay
    };
    let game = &in_layer(game, overlay)?;
    warn_missing(game, overrides, &chosen, homes)?;
    let commands = launch::commands(&chosen, packages);
    agreed::show(&commands);
    by_hand::get(&chosen, overrides, how == How::Apply)?;
    let collect::Collected {
        mut wanted,
        replaced,
    } = collect::files(&chosen, packages, homes, overrides)?;
    report::replaced(&replaced);
    let shipped = tweaks::shipped(&wanted);
    edits::make(
        &mut wanted,
        &chosen,
        packages,
        &mut tools,
        homes,
        overrides,
        |path| game_files::original(&before, &state, &settings, path),
    )?;
    settings::overlay(packages, &settings, &mut wanted)?;
    settings::mark(packages, homes, &mut wanted)?;
    let shipped = tweaks::still_shipped(shipped, &wanted);
    let hidden = hide::wanted(&chosen, homes, overrides)?;
    hide::check(&hidden, &wanted)?;
    game::check_roots(game, wanted.keys())?;
    let theirs = collect::external(&chosen, homes, overrides)?;
    let env = proton::overrides(wanted.keys().chain(&theirs), &game.dir, platform);
    let launch = launch::wanted(&PackageId::Set(set.clone()), &chosen, packages, env);
    let (launch, command) = if overlay {
        launch::through_modset(launch, any_mods)?
    } else {
        (launch, None)
    };
    if overlay && apply && any_mods {
        if how == How::Apply && game::is_running(game) {
            bail!("nothing changed: quit the game first"); // or trying the layers would fail
        }
        layers::command(game).context(
            "to copy them into its folder instead, put files = \"copy\" in modset's config.toml",
        )?;
    }
    let moves = state.overlay != overlay && state::is_installed(&state);
    let leaving = moves.then(|| take_out(&before, &state)).transpose()?;
    let still = match leaving {
        Some(_) => &state::State::default(),
        None => &state,
    };
    let plan = plan(game, wanted, &settings, hidden, still, leaving.as_ref())?;
    if let Some(leaving) = &leaving {
        report::moving(overlay);
        report::plan(leaving.from, &leaving.plan);
    }
    report::plan(game, &plan);
    if how == How::Check {
        write::check(&plan)?;
        return agreed::check(&commands, false);
    }
    let can_keep = how == How::Apply && any_mods && leaving.is_none();
    if can_keep && tweaks::offer(config, set, game, &plan, &shipped, &state.files)? {
        let lock = lock::load(&config::lock_file(config, set))?;
        let picked = pick::set(config, set, &lock.packages)?;
        return update(config, set, how, game, &picked.overrides, &picked.packages);
    }
    let mut after = if apply {
        write::check(&plan)?;
        let leaves = leaving
            .as_ref()
            .is_some_and(|leaving| write::changes_any(&leaving.plan));
        let changes = leaves || write::changes_any(&plan);
        if how == How::Apply && changes && game::is_running(game) {
            bail!("nothing changed: quit the game first");
        }
        agreed::check(&commands, how == How::Apply)?;
        let state = match &leaving {
            Some(leaving) => write::apply(leaving.from, &leaving.plan, &state, state.set.clone())?,
            None => state,
        };
        for step in settings.values().flatten() {
            tools::keep(&step.tool)?;
        }
        let set = any_mods.then(|| set.clone());
        write::apply(game, &plan, &state, set)?
    } else {
        state
    };
    if how != How::AtStart {
        let control = preferences.launch_options;
        after.launch = launch::update(game, &launch, after.launch.as_ref(), control, apply);
    }
    if apply {
        after.command = command;
        after.overlay = overlay && any_mods;
        after.lock = any_mods
            .then(|| state::lock_digest(&lock::of(None, packages).packages))
            .transpose()?;
        after.build = game::build(game).filter(|_| any_mods);
        state::save(game, &after)?;
        if overlay && !any_mods {
            report::leftovers(layers::leftovers(game).as_deref());
        }
        say!("  done");
    }
    Ok(())
}

/// The game with its mods in modset's folder over it, or in its own.
fn in_layer(game: &Game, overlay: bool) -> Result<Game> {
    let layer = overlay.then(|| layers::folder(game)).transpose()?;
    Ok(Game {
        layer,
        ..game.clone()
    })
}

fn plan(
    game: &Game,
    wanted: collect::WantedFiles,
    settings: &settings::Settings,
    hidden: hide::Hidden,
    state: &state::State,
    leaving: Option<&Leaving>,
) -> Result<plan::Plan> {
    let root = |dest: &dest::Dest| game::root(game, dest.root);
    let hiding = hide::plan(
        hidden,
        &state.hidden,
        |dest| match leaving {
            Some(leaving) => moving::is_there(leaving, game, dest),
            None => game_dir::is_there(&root(dest)?, &dest.path),
        },
        |dest| game_dir::is_aside(&root(dest)?, &dest.path),
    )?;
    let stale = copies::stale(game, &state.copies, settings)?;
    let mut state = state.clone();
    state.notes.retain(|file, _| !stale.contains(file));
    let mut plan = plan::make(
        wanted,
        settings,
        &state,
        &tools::kept,
        |dest| match leaving {
            Some(leaving) => moving::read(leaving, game, dest),
            None if stale.contains(dest) => game_dir::read_below(&root(dest)?, &dest.path),
            None => hide::read(game, &hiding, dest),
        },
    )?;
    plan.copies = copies::after(game, &state.copies, &stale, &plan.edit)?;
    plan.stale = stale;
    // With layers, the original is there as soon as the copy isn't.
    if game.layer.is_none() {
        let restore = state.changed.difference(&plan.changed);
        plan.restore = restore.cloned().collect();
    }
    plan.hiding = hiding;
    Ok(plan)
}

/// Taking all of modset's out of where it was put before.
fn take_out<'a>(game: &'a Game, state: &state::State) -> Result<Leaving<'a>> {
    let nothing = (collect::WantedFiles::new(), settings::Settings::new());
    let hidden = hide::Hidden::new();
    let plan = plan(game, nothing.0, &nothing.1, hidden, state, None)?;
    Ok(Leaving { from: game, plan })
}

/// Only a warning: another version of the same mod may have other files.
fn warn_missing(
    game: &Game,
    choices: &Choices,
    packages: &platform::AllChosen,
    homes: &Homes,
) -> Result<()> {
    let exists = |dest: &dest::Dest| {
        game::root(game, dest.root).is_ok_and(|root| game_dir::exists(&root, &dest.path))
    };
    for (id, chosen) in packages {
        if choices.get(id).is_some_and(|choice| choice.external) {
            for dest in collect::missing(id, chosen, homes, exists)? {
                say!("  warning: your set says {id} is already installed, but {dest} isn't there");
            }
        }
    }
    Ok(())
}
