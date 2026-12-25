# A tool

A tool changes files for other mods, while modset installs them. These are ours:

- [bps](https://github.com/btrepp/game-mods/tree/main/src/mods/bps) applies patches
- [pak-drop](https://github.com/btrepp/game-mods/tree/main/src/mods/pak-drop) drops files from Unreal paks
- [ini](https://github.com/btrepp/game-mods/tree/main/src/mods/ini) and
  [json](https://github.com/btrepp/game-mods/tree/main/src/mods/json) set values in settings files

A tool is a package like any other: publish it the same way, and mods require it to use it. modset has none built in,
so yours can do whatever ours can.

```toml
description = "Sets values in YAML files."
tags = ["tool"]
tool = "yaml.wasm"

[args."*"]
description = "any name, with its new value"
example = { display = { size = 3 } }
```

`tool` is a WebAssembly program in the package. Mods use it for [edits](building-on.md#compatibility-fixes) of files that
mods install or of the game itself, or for [settings files](../format/settings.md).

## Saying what it takes

Say what mods can give it, so that people can see how to use it. The
[catalogue](https://btrepp.github.io/game-mods/catalogue/#pak-drop) shows that for ours, with an example made from it.

```toml
[args.drop]
description = "files to drop, or folders to drop everything in, by their paths in the pak"
example = ["TheirGame/Content/Old"]

[with.patch]
description = "the patch"
example = "their-file.bps"
```

- `args` are values and `with` are files, by the names that mods use. `"*"` is for any name, like in a settings file.
- Each needs a `description`, and an `example` of what a mod would write.
- modset stops if a mod gives anything else, and shows this list. If you say nothing, it leaves that to the tool.

## Requests

modset runs the tool once for each request: one thing that a mod wants done to a file. Each time, it gets the file as
the one before it left it, so it never has to know about other mods.

| Used for | It gets |
|---|---|
| edits | the values that the mod has in `args`, and the files in `with` |
| settings | the mod's values for that file, as `args` |

What a mod wants goes over what the packages it requires want, so the set's own requests come last.

**A request says what has to be true of the file, so doing it again has to change nothing.** "Set this to 3" and "add this
if it isn't there" are fine. "Add one" isn't. That's how modset finds mods that disagree: if doing an earlier request
again would change the file, a later one went against it. Unless something that requires both has settled it, modset
stops and shows the lines.

Patches can't be done twice, so only one mod can patch a file, or one that requires the other.

## Functions

The program exports its memory as `memory`, and these, which have no parameters:

| Function | Does |
|---|---|
| `edit` | makes the new file |
| `undo` | makes the file as it was before. Only needed for settings |

Both make a file from start to end, out of inputs that have names:

| Input | Is |
|---|---|
| `file` | the file to change |
| `args` | the values, as a JSON object. Only there if the mod has some |
| `with.patch` | the file that the mod has as `with.patch`, and the same for any other name |
| `note` | for `undo`, instead of the two above: the note |
| `made` | what it's made so far |

If a mod gives `args` or a file that `edit` never asks for, modset stops, as the name is likely misspelled. For names
in `args`, the tool has to check that itself, unless it [says what it takes](#saying-what-it-takes).

The program does all of it by calling these, imported from `modset`:

| Function | Does |
|---|---|
| `input(name: i32, len: i32) -> i32` | gives the number of an input, for the functions below. It's -1 if there's none by that name |
| `size(input: i32) -> i64` | says how big an input is |
| `read(input: i32, at: i64, to: i32, len: i32)` | puts a piece of an input in the tool's memory, at `to` |
| `copy(input: i32, at: i64, len: i64)` | adds a piece of an input to the new file |
| `write(from: i32, len: i32)` | adds something from the tool's memory to the new file |
| `crc32(input: i32, at: i64, len: i64) -> i32` | gives a checksum of a piece of an input |
| `note(from: i32, len: i32)` | adds to the note, in UTF-8 |
| `fail(why: i32, len: i32)` | stops, and tells the player why, in UTF-8 |

Files stay on disk. Use `copy` for whatever stays the same, and a file of many gigabytes takes seconds. A `copy` of
what it's made so far can go past the end of that, which repeats it.

## Undoing

Settings files are often the game's or the player's, so modset can't just remove them. In `edit`, write a note with
whatever `undo` needs, like the old values. modset keeps the note and the tool, and runs `undo` with it when nothing
wants that any more, the last request first.

The file can have changed since. Leave alone what isn't as `edit` made it, as that's the player's choice now.

## What it can't do

That's all there is. A tool can't open files, use the network or tell the time, so the same inputs always make the
same file. modset stops one that asks for any other function, needs more than 64 MB of memory, works for too long,
or makes a file much bigger than its inputs.

## In Rust

Our tools use [modset-tool](https://github.com/btrepp/game-mods/tree/main/src/apps/modset-tool), and so can yours:

```toml
[lib]
crate-type = ["cdylib"]

[dependencies]
modset-tool = { git = "https://github.com/btrepp/game-mods", features = ["values"] }
```

It has the functions above, and a stand-in for them in tests. With `values`, a tool for another format of settings only
has to say how to write a value, set one and put one back.
[format.rs](https://github.com/btrepp/game-mods/blob/main/src/mods/ini/src/format.rs) in ini is an example. Build it with
`--target wasm32-unknown-unknown`.

Any language that makes WebAssembly will do, if it doesn't need a system like WASI.
