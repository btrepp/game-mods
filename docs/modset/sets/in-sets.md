# Modpacks and sets in sets

A modpack is just a set that's online, and to modset it's a mod like any other. Add it like one:

```
modset add mercs git+https://github.com/someone/song-mods#their-pack
modset apply mercs
```

To use one of your own sets in another, its address is `set:` and its name:

```
modset add mercs-vr set:mercs
```

Or in the file:

```toml
description = "Everything in mercs, and a pack."

[requires]
base = "set:mercs"
pack = "git+https://github.com/someone/song-mods#their-pack"

[platform.any]
```

Sets can go in sets as deep as you like. If they disagree on a [setting](settings.md) or a
[launch command](launch-options.md), the outermost wins: your set over a pack, and the pack over the
mods in it.

To share a set of yours, see [publishing a modpack](../packages/modpack.md).
