# Leaving something out

A package can bring in others that you don't want. Turn one off, by its address:

```toml
[override]
"git+https://github.com/someone/their-mod" = { off = true }
```

What only that one required stays out too. `plan` says what's off. Check that the rest works without it: a mod that needs
it may not say so until you play.

## A game's own guard

Some games bring in a mod that keeps you out of multiplayer, as they have
[anti-cheat](../packages/game.md#anti-cheat). You can turn that off like any other. Your set then says that you chose to.
