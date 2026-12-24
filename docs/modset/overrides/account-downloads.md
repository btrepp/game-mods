# A download that needs an account

modset can't log in to sites like Nexus. If a mod has a download from one, `apply` says which page it's
on. Get the file from there, and say where it is:

```toml
[override]
"github:someone/their-mod" = { source = "file:///home/me/Downloads/their-mod.zip" }
```

It has to be the exact version that the package is for, so modset checks it. It keeps its own copy with
its downloads, and installs and removes the mod like any other.
