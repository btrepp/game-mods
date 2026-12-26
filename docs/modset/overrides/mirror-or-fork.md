# A mirror or a fork

`from` gets the package from another address:

```toml
[override]
"git+https://github.com/someone/their-mod" = { from = "git+https://github.com/me/their-mod" }
```

If a package points at someone else's download, `source` replaces only that. The checksum still has to
match:

```toml
[override]
"git+https://github.com/btrepp/game-mods#dist/mods/bepinex-il2cpp" = { source = "https://my.host/bepinex.zip" }
```
