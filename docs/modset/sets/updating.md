# Updating and going back

```
modset update mercs
modset apply mercs
```

Nothing updates until you do this, unless you let the set [update by itself](#by-itself). The exact downloads are in
`mercs.lock`, next to `mercs.toml`.

## By itself

On Linux, sets can keep themselves up to date. Name them in `config.toml`, next to your
[`sets` folder](README.md#where-sets-are):

```toml
auto-update-sets = ["mercs"]
```

Once a day at most, modset gets newer versions in the background when you start the game. They go in the next time you
start it.

If modset can't do that without you, the set stays as it is, and `modset list` says why. A mod may start the game with a
new command, for example, or have a file that you need to download yourself.

It updates all that the set brings in, including from other sets in it. It only does this while the set is applied, and
if mods are [layered over the game](where-files-go.md), which is the default.

New versions run without you looking at them first, so only use it with mods you trust. Going back doesn't undo what a
mod did to your saves.

## Going back

If a new version doesn't work, go back to the ones from before the last `update`:

```
modset undo mercs
modset apply mercs
```

A set that updates by itself goes back the next time you start the game, even without `apply`. It skips the versions you
went back from until there are newer ones.

Run `undo` again to go back another update. Mods you added since keep their versions, and your set's own
file isn't changed. To have the newest again, use `update`.

modset keeps what it downloads, so this works offline. If you've cleared its cache, the old files have to be online still.

## One mod's version

You get the newest version of the mods in your set. What those need, like a loader, comes in the version that their
authors tried them with.

To have another version of any of them, say so in your set:

```toml
[override]
"git+https://github.com/btrepp/game-mods#src/mods/ue4ss".at = "newest"
"github:someone/big-notes".at = "v1.2"
```

| For | `at` is |
|---|---|
| any | `"newest"`, as of your last `update` |
| `git+https://…` | a commit, with all 40 digits |
| `github:…` | the release's tag, like `v1.2` |

`update` leaves an exact version there, and updates the rest. Take it out once you don't need it.

If two mods were made with different versions of another, you get the newer one, and `plan` says so. If that doesn't work,
pick one here.

## What isn't locked

The lock doesn't cover packages from a local folder, or the sets themselves.

If Steam has updated the game since your last `apply`, `plan` and `apply` say so.
