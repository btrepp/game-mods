# Something you installed yourself

If you already have a mod or a loader, mark it as `external`:

```toml
[override]
"git+https://github.com/btrepp/game-mods#dist/mods/ue4ss" = { external = true }
```

modset won't install, update or remove its files, and warns if some seem to be missing. It still handles
its settings, its launch option and what it requires.

If you only want to download it yourself, and let modset do the rest, see
[Mods you download yourself](../sets/manual-downloads.md).

If modset installed it before, apply first so it removes its copy, then install yours.
