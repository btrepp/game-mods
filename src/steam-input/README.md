# Steam Input layouts

Controller layouts that go with the fixes in `src/mods/`, kept here so their changes have
history. They're not part of any mod package or release: the mods work with any layout that
sends gamepad input plus **Gyro → Mouse** (the Gamepad template + gyro is enough).

Files are Steam's `controller_mappings` VDF, with personal fields (`creator`, `url`) removed.
To use one, copy it over the game's autosave layout in
`<Steam>/steamapps/common/Steam Controller Configs/<account>/config/<appid>/` and restart Steam.

| file | what |
|---|---|
| `pragmata/gamepad-gyro-hacking.vdf` | Gamepad + gyro mouse; right trackpad is a touch D-pad sending Y/X/A/B, for hacking while aiming |
