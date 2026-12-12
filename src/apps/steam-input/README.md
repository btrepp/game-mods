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
steam-input eval 'JS'                          # anything else, for exploring
```

Layout URLs are `template://…` (Valve templates), `workshop://…` (community/personal) and
`autosave:///path/file.vdf` (a game's own edited layout).

**Status (Dec 2026 Steam client):**
- Verified against a live client: `targets`, `api` (99 `SteamClient.Input` functions) and
  `eval`.
- `current` answers, but with no controller connected it only says the configuration is off.
- `select` is still untested: it needs a connected controller. The calls follow how Steam's
  UI makes them (read from its `steamui/*.js`).

## Code

Pure parts (one concept per file, unit-tested): `args`, `endpoint`/`app_id`/`controller`/
`config_url` (domain types, valid on construction), `cdp/{targets,pick,request,reply}`, and
`js/*` (expression builders). Effects live only in `cdp/fetch.rs` (HTTP) and
`cdp/session.rs` (websocket); `steam.rs` composes them, and `cmd/*` wire one subcommand each.
