# steam-input

Drive Steam Input **live**: read and switch a game's controller layout without restarting
Steam, through the same `SteamClient.Input` API that Steam's own controller UI calls.

Steam's UI is a CEF (Chromium) app. With remote debugging on, its `SharedJSContext` accepts
Chrome DevTools Protocol commands on `localhost:8080`, the mechanism Decky Loader uses too.

## Setup (once per machine)

```
touch ~/.local/share/Steam/.cef-enable-remote-debugging   # then restart Steam once
```

The port only listens on localhost, but it gives full control of the Steam client to
anything running locally. From another machine, tunnel it: `ssh -L 8080:localhost:8080 deck@<host>`.

## Use

```
steam-input targets                            # is debugging on? (lists CEF targets)
steam-input api                                # SteamClient.Input functions in this build
steam-input current APPID [--controller N]     # the layout a game uses now (JSON)
steam-input select APPID URL [--controller N]  # switch layout, no restart
steam-input path APPID [--controller N]        # file behind the current (autosave) layout
steam-input reload APPID [--controller N]      # make Steam re-read that file, live
steam-input eval 'JS'                          # anything else, for exploring
```

Apply a layout file live (Steam on another machine, tunnelled to local port 18080):

```
C="--cdp 127.0.0.1:18080 --controller 1"
scp my-layout.vdf deck@host:"$(steam-input path 3357650 $C)"
steam-input reload 3357650 $C
```

To write a layout, see [the layout reference](../../../docs/steam-input-layouts.md).

Steam only takes layouts from its own files. `select` with any other `autosave://` path is
silently ignored, so you write the game's autosave file and reload it. Back up that file first.

Layout URLs are `template://…` (Valve templates), `workshop://…` (community/personal) and
`autosave:///path/file.vdf` (a game's own edited layout).

**Status:** verified against a live Dec 2026 Steam client (SteamOS, 2026 Steam Controller):
`targets`, `api`, `eval`, `current`, `select`, `path`, and `reload`. Pragmata was switched to
a Valve template and back, and a rewritten autosave file was reloaded, all with no Steam
restart. Steam fired its "active config loaded" event each time, and the file was
byte-identical afterwards.

Notes from testing:
- **Controller index:** it's per connection, not per type. On a Steam Machine with one
  Steam Controller it was `1`, and `current` on other indexes reports
  `bConfigurationEnabled: false`. Try `--controller 0..3`.
- **Asleep controller:** while the controller sleeps there's no layout to read or set.
- **Reload by re-selecting:** selecting the *same* URL reloads it from disk, so there's no need
  to switch away and back.
- **`select`'s fifth argument:** it must pass the selection type (`1`, user-selected).
  Without it, Steam accepts the call and silently does nothing.

## Code

Pure parts (one concept per file, unit-tested): `args`, `endpoint`/`app_id`/`controller`/
`config_url` (domain types, valid on construction), `cdp/{targets,pick,request,reply}`, and
`js/*` (expression builders). Effects live only in `cdp/fetch.rs` (HTTP) and
`cdp/session.rs` (websocket); `steam.rs` composes them, and `cmd/*` wire one subcommand each.
