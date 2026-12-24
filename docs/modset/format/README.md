# Format reference

Packages and sets are [TOML](https://toml.io) files with the same format. Unknown keys are errors.

## Mods and games

There are two kinds of package:

- A **mod** has a `description` and at least one `[platform.<build>]`, which can be empty.
- A **game** has a `description` and `[game]`, and can have `[settings.<file>]`.

Loaders, sets and modpacks are all mods.

## More

- [Top-level keys](keys.md)
- [Platform sections](platform-sections.md)
- [Settings and values](settings.md)
- [Game section](game.md)
- [What only sets have](sets.md)
- [Addresses](addresses.md)
- [Paths](paths.md)
- [Platforms](platforms.md)
- [Archives](archives.md)
- [The lock](lock.md)
- [What it keeps track of](records.md)
