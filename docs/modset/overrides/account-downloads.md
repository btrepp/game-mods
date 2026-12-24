# A download that needs an account

modset can't log in to sites like Nexus. `apply` says which page the file is on. Download it, then say
where it is:

```toml
[override]
"github:someone/their-mod" = { source = "file:///home/me/Downloads/their-mod.zip" }
```

It has to be the exact version that the package is for. modset keeps its own copy.
