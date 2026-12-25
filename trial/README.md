# Trial: tools as WebAssembly

Not part of modset. It runs modset's own BPS code as a tool that gets bytes and gives bytes, and can't ask for
anything else, to see whether tools could work like that. `tool` is that, `bad` has tools that misbehave, and `host`
runs them with `wasmi` (feature `small`) or `wasmtime` (`fast`), next to the built-in code.
