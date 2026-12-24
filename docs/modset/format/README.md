# Format reference

Packages and sets are both [TOML](https://toml.io) files with the same format. A key that isn't here
is an error, so a typo won't go unnoticed.

## Mods and games

There are only two kinds of package:

- A **mod** has a `description` and at least one `[platform.<build>]`, even if that's empty. The rest is
  optional.
- A **game** has a `description` and `[game]`, and can have `[settings.<file>]`. Nothing else.

A mod loader is a mod that other mods require. A set or a modpack is a mod that requires others and has
no files of its own, so it usually has an empty `[platform.any]`. Those are only ways to use a mod, and
follow the same rules.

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
