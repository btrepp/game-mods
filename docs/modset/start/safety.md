# Is it safe?

- Installing a package doesn't run anything from it. The mods do run in the game, so only use ones you
  trust.
- On Linux, the game's folder [isn't changed](../sets/where-files-go.md) at all.
- modset only changes files it wrote, and single settings in your files. Some mods need a file of the game's out
  of the way. Then modset hides it, or renames it where it copies mods,
  and puts it back later. That includes Steam's file for
  [launch options](../sets/launch-options.md), which you can turn off.
- If another file is in the way, it stops and names it.
- Every download is checked against its checksum.
- It won't touch a game that's running. On Windows it can't tell, so quit the game yourself there.
