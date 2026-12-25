# Trial: tools as WebAssembly

Not part of modset. It's to see whether modset's own patches could be a tool like any other.

`tool` applies BPS patches, `bad` has tools that misbehave, and `host` is what modset would do. A tool never has a
whole file. It says what the result is made of, and the host copies, so a big file costs a tool nothing.

All a tool can ask for, from `modset`:

| | |
|---|---|
| `size(input)` | how big an input is |
| `read(input, at, to, len)` | a piece of it, in the tool's memory |
| `copy(input, at, len)` | add a piece of it to the result |
| `write(from, len)` | add something of the tool's own to the result |
| `crc32(input, at, len)` | a checksum of a piece |
| `fail(why, len)` | stop, and say why |

Input `0xffffffff` is the result so far. Anything else that a tool asks for, and it isn't started. It has a limit on work,
memory and how much it makes.
