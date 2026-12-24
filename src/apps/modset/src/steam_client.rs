//! Closing and starting the Steam program.

use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const PATIENCE: Duration = Duration::from_secs(60);

/// Does something while Steam is closed. If it's open, that takes a restart, which `agreed`
/// can refuse: then nothing happens, and this gives `false`.
pub fn while_closed(
    steam: &Path,
    agreed: impl FnOnce() -> bool,
    work: impl FnOnce() -> Result<()>,
) -> Result<bool> {
    let Some(started) = running(steam) else {
        return work().map(|()| true);
    };
    check(steam, &started)?;
    if !agreed() {
        return Ok(false);
    }
    say!("  closing Steam");
    run(steam, true)?;
    if !wait_until(PATIENCE, || running(steam).is_none()) {
        bail!("Steam didn't close");
    }
    // Its helpers take a little longer.
    wait_until(Duration::from_secs(10), || programs(steam).next().is_none());
    let done = work();
    say!("  starting Steam again");
    if run(steam, false).is_err() || !stays_open(steam) {
        say!("  Steam didn't start again, so start it yourself");
    }
    done.map(|()| true)
}

/// Whether it happened in time.
fn wait_until(patience: Duration, happened: impl Fn() -> bool) -> bool {
    let since = Instant::now();
    while !happened() {
        if since.elapsed() > patience {
            return false;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    true
}

/// It can open and close a few times while it's starting.
fn stays_open(steam: &Path) -> bool {
    const ENOUGH: usize = 12; // looks in a row, so 6 seconds
    let since = Instant::now();
    let mut seen = 0_usize;
    while seen < ENOUGH && since.elapsed() < PATIENCE {
        std::thread::sleep(Duration::from_millis(500));
        seen = running(steam).map_or(0, |_| seen.saturating_add(1));
    }
    seen >= ENOUGH
}

pub fn is_flatpak(steam: &Path) -> bool {
    steam
        .components()
        .any(|part| part.as_os_str() == "com.valvesoftware.Steam")
}

/// What Steam was started with, as far as that can be known.
struct Running(Vec<String>);

fn check(steam: &Path, running: &Running) -> Result<()> {
    if is_flatpak(steam) {
        bail!("modset can't restart Steam from Flatpak");
    }
    let game_mode = |arg: &String| arg.starts_with("-steamos") || arg == "-gamepadui";
    if running.0.iter().any(game_mode) {
        bail!("Steam is in Game Mode, so restarting it would restart everything");
    }
    let display = ["DISPLAY", "WAYLAND_DISPLAY"]
        .iter()
        .any(|v| std::env::var_os(v).is_some());
    if cfg!(target_os = "linux") && !display {
        bail!("Steam can only be started from the desktop");
    }
    if is_playing() {
        bail!("a game is running");
    }
    Ok(())
}

fn running(steam: &Path) -> Option<Running> {
    if cfg!(windows) {
        let list = output("tasklist", &["/FI", "IMAGENAME eq steam.exe", "/NH"]);
        return list
            .to_lowercase()
            .contains("steam.exe")
            .then(|| Running(Vec::new()));
    }
    if cfg!(target_os = "macos") {
        let programs = output("/bin/ps", &["-axo", "comm="]);
        let found = programs
            .lines()
            .any(|program| program.ends_with("/steam_osx"));
        return found.then(|| Running(Vec::new()));
    }
    let process = programs(steam).find(|process| {
        std::fs::read_link(process.join("exe"))
            .is_ok_and(|exe| exe.file_name().is_some_and(|name| name == "steam"))
    })?;
    Some(Running(strings(&process.join("cmdline"))))
}

/// Whether any Steam game is.
fn is_playing() -> bool {
    if cfg!(windows) {
        let key = [r"HKCU\Software\Valve\Steam", "/v", "RunningAppID"];
        let found = output("reg", &[["query"].as_slice(), &key].concat());
        return found
            .split_whitespace()
            .last()
            .is_some_and(|id| id != "0x0");
    }
    if cfg!(target_os = "macos") {
        return output("/bin/ps", &["-axo", "comm="]).contains("/steamapps/common/");
    }
    processes().any(|process| {
        strings(&process.join("environ")).iter().any(|var| {
            var.strip_prefix("SteamAppId=")
                .is_some_and(|app| !["", "0"].contains(&app))
        })
    })
}

/// Processes of programs in Steam's own folder, except games.
fn programs(steam: &Path) -> impl Iterator<Item = PathBuf> {
    let steam = steam.canonicalize().unwrap_or_else(|_| steam.to_owned());
    let games = steam.join("steamapps");
    processes().filter(move |process| {
        std::fs::read_link(process.join("exe"))
            .is_ok_and(|exe| exe.starts_with(&steam) && !exe.starts_with(&games))
    })
}

fn processes() -> impl Iterator<Item = PathBuf> {
    let all = std::fs::read_dir("/proc").into_iter().flatten().flatten();
    all.map(|entry| entry.path())
}

/// A file from `/proc`, or nothing if it's someone else's.
fn strings(file: &Path) -> Vec<String> {
    let bytes = std::fs::read(file).unwrap_or_default();
    let parts = bytes.split(|b| *b == 0);
    parts
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect()
}

fn output(program: &str, args: &[&str]) -> String {
    let ran = Command::new(program).args(args).output();
    ran.map(|ran| String::from_utf8_lossy(&ran.stdout).into_owned())
        .unwrap_or_default()
}

/// Starts Steam, or tells the one that's running to close.
fn run(steam: &Path, close: bool) -> Result<()> {
    let mut command = if cfg!(target_os = "macos") {
        let mut command = Command::new(if close { "osascript" } else { "open" });
        command.args(if close {
            ["-e", "quit app \"Steam\""]
        } else {
            ["-a", "Steam"]
        });
        command
    } else {
        let mut command = Command::new(if cfg!(windows) {
            steam.join("steam.exe")
        } else {
            "steam".into()
        });
        command.args(close.then_some("-shutdown"));
        command
    };
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        command.process_group(0); // so it isn't stopped along with modset
    }
    let quiet = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    quiet.spawn().context("running Steam")?;
    Ok(())
}
