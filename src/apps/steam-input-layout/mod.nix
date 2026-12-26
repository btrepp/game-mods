# A game's Steam Input mod: its own files, the bridge under the name that the game loads, and the controller_config
# from its steam-input.toml.
{ runCommand, steam-input-bridge, steam-input-layout }:
{ name, src, dll }:
runCommand name { nativeBuildInputs = [ steam-input-layout ]; } ''
  cp -r ${src} $out
  chmod -R u+w $out
  steam-input-layout $out/steam-input.toml $out/controller_config
  rm $out/default.nix $out/steam-input.toml
  cp ${steam-input-bridge}/${dll} $out/
''
