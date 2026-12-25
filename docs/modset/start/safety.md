# Is it safe?

- Installing a package doesn't run anything from it on your computer. [Tools](../packages/tool.md), which edit files
  for mods, run shut in: they only get the file and the patch, and can only make a new file. The mods do run when you play, and can do whatever a program can,
  so only use ones you trust.
- If a mod starts the game with [a command of its own](../sets/launch-options.md#commands-from-mods), modset shows it
  and asks first.
- On Linux, the game's folder usually [isn't changed](../sets/where-files-go.md). Where modset copies mods in,
  `unapply` takes them out again.
- modset only changes files it wrote, and single settings in your files. Some mods need a file of the game's out
  of the way. Then modset hides it, or renames it where it copies mods,
  and puts it back later. That includes Steam's file for
  [launch options](../sets/launch-options.md), which you can turn off.
- If modset knows that a game has anti-cheat, it warns you. That's a help and not a promise: some can't be seen, and any
  mod can get you banned, even one that doesn't cheat. modset is for playing your own game your way. It does nothing to
  hide mods from anti-cheat, and it isn't for cheating.
- If another file is in the way, it stops and names it.
- modset [updates itself](updating-modset.md) from its GitHub releases, unless you turn that off.
- Every mod you download is checked against its checksum.
- It won't touch a game that's running. On Windows it can't tell, so quit the game yourself there.
