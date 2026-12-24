# Format reference

Packages and sets are [TOML](https://toml.io) files with the same format. Unknown keys are errors.

## Mods and games

There are two kinds of package:

- A **mod** is a `modset.toml` with a `description`. Everything else is optional.
- A **game** is a `game.toml` with [a few facts](game.md) for mods to use.

Loaders, sets and modpacks are all mods.

## More

- [Keys of a mod](keys.md)
- [Platform sections](platform-sections.md)
- [Settings and values](settings.md)
- [Keys of a game](game.md)
- [What only sets have](sets.md)
- [Addresses](addresses.md)
- [Paths](paths.md)
- [Platforms](platforms.md)
- [Archives](archives.md)
- [The lock](lock.md)
- [What it keeps track of](records.md)
