# Principles

What to go by when it isn't obvious how to do something.

## modset

- **Say what you want, not how to get there.** A set is the whole answer to what's installed. Applying it
  twice changes nothing the second time.
- **Packages are data.** Nothing in one runs when it's installed, so you can read what it'll do. Only tools
  do, and all they can do is make a file out of the ones they're given.
- **You can override anything.** Nobody should have to fork a mod to change a setting or a download.
- **There's no central list.** A package's name is where it is. Ours have no special place in modset, and
  get nothing that others can't have.
- **One way to do each thing.** A mod, a loader and a modpack are the same kind of thing, used differently.
- **modset knows about mods, tools know about files.** Who wants what and who wins is modset's. What's in a file is
  up to a tool, so a new kind of file never needs a new modset.
- **Work out what can be worked out**, instead of asking for it twice. Docs, links and versions all come from the
  packages.
- **Leave no trace.** Uninstalling puts back what was there before.
- **modset does it all.** Steps by hand and scripts are temporary, for what it can't do yet. Fix that by teaching
  modset, not by writing more steps.

## Code

- **Make wrong states impossible to write down.** Use an enum or a type of its own before a flag and a comment.
- **Parse, don't validate.** A type's constructor checks it, so whoever has one knows it's good.
- **Handle every case.** Nothing panics: use `get`, `checked_…`, and a `match` that names each case. Clippy
  enforces this, and there's no `#[allow]`. If that seems to be in the way, the design is probably wrong.
- **Plain data and free functions.** A method is for keeping a type's own rules, not for everything that
  uses it.
- **Effects at the edges.** Work out what to do in functions that only calculate, then do it in a thin layer
  that touches files and the network. The first kind is easy to test.
- **Small functions and files.** One idea in each. A long one usually has a type in it that needs a name.
- **Generalise on the third use**, not the first.

## Words

- Short and plain. Say what it does, and leave out what the reader doesn't need.
- Comments say why, not what.
