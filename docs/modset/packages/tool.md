# A tool

A tool changes files for other mods, while modset installs them. [bps](https://github.com/btrepp/game-mods/tree/main/src/mods/bps)
applies patches, for example. It's a package like any other: publish it the same way, and mods
[require it to use it](building-on.md#compatibility-fixes). modset has none built in.

```toml
description = "Applies BPS patches."
tags = ["tool"]
tool = "bps.wasm"
```

`tool` is a WebAssembly program in the package. It exports its memory as `memory`, and a function `edit` without
parameters, which modset runs for each edit. It has two inputs:

| Input | Is |
|---|---|
| `0` | the file to change |
| `1` | the file that the mod gives in `with` |
| `0xffffffff` | what it's made so far |

It makes the new file from start to end, by calling these. Import them from `modset`:

| Function | Does |
|---|---|
| `size(input: i32) -> i64` | says how big an input is |
| `read(input: i32, at: i64, to: i32, len: i32)` | puts a piece of an input in the tool's memory, at `to` |
| `copy(input: i32, at: i64, len: i64)` | adds a piece of an input to the new file |
| `write(from: i32, len: i32)` | adds something from the tool's memory to the new file |
| `crc32(input: i32, at: i64, len: i64) -> i32` | gives a checksum of a piece of an input |
| `fail(why: i32, len: i32)` | stops, and tells the player why, in UTF-8 |

Files stay on disk. Use `copy` for whatever stays the same, and a file of many gigabytes takes seconds. A `copy` of
what it's made so far can go past the end of that, which repeats it.

## What it can't do

That's all there is. A tool can't open files, use the network or tell the time, so the same inputs always make the
same file. modset stops one that asks for any other function, needs more than 64 MB of memory, works for too long,
or makes a file much bigger than its inputs.

## In Rust

Build a `cdylib` for `wasm32-unknown-unknown`. The [source of bps](https://github.com/btrepp/game-mods/tree/main/src/mods/bps/src)
is a small example: `modset.rs` has the functions above, to copy into yours. Any language that makes WebAssembly will do,
if it doesn't need a system like WASI.
