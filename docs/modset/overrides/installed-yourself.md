# Something you installed yourself

If you already have a mod, like a loader, say so instead of installing it twice:

```toml
[override]
"git+https://github.com/btrepp/game-mods#src/mods/ue4ss" = { external = true }
```

Its files are then yours to install, update and remove. modset only warns if some seem to be missing.
It still sees to the settings, the launch option and whatever else the mod requires.

If modset had installed it before, it removes its own copy at the next `apply`. So apply first, then
install yours.
