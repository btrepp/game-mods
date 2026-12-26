# Two mods with the same file

If one mod requires the other, its file is used, so a mod can
[change what it builds on](../packages/building-on.md#changing-a-file-of-theirs). Your set's own files go over every mod's.

Otherwise modset stops, as it can't know which one you want. Say so with `over`:

```toml
[override]
"git+https://github.com/someone/better-skins".over = ["git+https://github.com/someone/all-skins"]
```

Where both have a file, modset uses the one from `better-skins`. The rest of `all-skins` is installed as
usual. `plan` lists the files it leaves out.

`over` also works the other way around, to use the file of a mod that another one replaces.

The order in `[requires]` doesn't matter.
