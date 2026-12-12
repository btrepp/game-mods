# Steam Input layouts

Our controller layouts per game, kept here so their changes have history. They're not part
of any mod package or release, and no mod depends on them: input mods work with the stock
Gamepad template + **Gyro → Mouse**.

Files are Steam's `controller_mappings` VDF, with personal fields (`creator`, `url`) removed.
To use one, copy it over the game's autosave layout in
`<Steam>/steamapps/common/Steam Controller Configs/<account>/config/<appid>/` and restart Steam.

| file | what |
|---|---|
| `pragmata/gamepad-gyro-hacking.vdf` | Gamepad + gyro mouse; right trackpad is a touch D-pad sending Y/X/A/B, for hacking while aiming |
