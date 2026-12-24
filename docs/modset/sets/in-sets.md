# Modpacks and sets in sets

A modpack is somebody's set, online. Add it like a mod:

```
modset add mercs git+https://github.com/someone/song-mods#their-pack
modset apply mercs
```

To use one of your sets in another, put `set:` before its name:

```
modset add mercs-vr set:mercs
```

If they disagree on a [setting](settings.md) or a [launch command](launch-options.md), the outermost
wins: your set over a pack, and the pack over its mods.

To share a set, see [A modpack](../packages/modpack.md).
