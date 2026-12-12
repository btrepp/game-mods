# RE Engine reverse-engineering helpers

`tdb_dump.c` is a REFramework plugin. At startup it writes `tdb_dump.txt` into the game folder:
every method (`M Type::name @address`) and field (`F Type::name +offset`), plus `BASE` (the
exe's load address). Build it (no MSVC needed):

```
nix shell nixpkgs#zig -c zig cc -target x86_64-windows-gnu -O2 -shared -o tdb_dump.dll tdb_dump.c
```

Put it in `<game>/reframework/plugins/`, launch the game once, and remove it again (the dump is
large). `API.h` is from [REFramework](https://github.com/praydog/REFramework) (MIT).

`dis.py` disassembles a function from the game exe, with calls labelled by TDB name:

```
EXE=PRAGMATA.exe DUMP=tdb_dump.txt python3 dis.py app.PlayerCameraController::updateInput
```
