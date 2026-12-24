# A mirror or a fork

`from` gets the package from another address:

```toml
[override]
"github:someone/their-mod" = { from = "https://my.host/their-mod.zip" }
```

`source` is for a package that points at someone else's download. It gets only that download from
elsewhere, and its checksum still has to match:

```toml
[override]
"git+https://github.com/btrepp/game-mods#src/mods/bepinex-il2cpp" = { source = "https://my.host/bepinex.zip" }
```
