# Two mods with the same file

If two mods install the same file, modset stops, as it can't know which one you want. Say so with `over`:

```toml
[override]
"git+https://github.com/someone/better-skins".over = ["git+https://github.com/someone/all-skins"]
```

Where both have a file, modset uses the one from `better-skins`. The rest of `all-skins` is installed as
usual. `plan` lists the files it leaves out.

The order in `[requires]` doesn't matter.
