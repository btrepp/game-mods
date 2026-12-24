# Something you installed yourself

If you already have a mod or a loader, mark it as `external`:

```toml
[override]
"git+https://github.com/btrepp/game-mods#src/mods/ue4ss" = { external = true }
```

modset won't install, update or remove its files, and warns if some seem to be missing. It still handles
its settings, its launch option and what it requires.

If modset installed it before, apply first so it removes its copy, then install yours.
