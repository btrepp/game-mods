# Makes a game's controller_config from its steam-input.toml.
{ python3, writeShellApplication, runCommand }:
let
  tested = runCommand "steam-input-layout-python" { nativeBuildInputs = [ python3 ]; } ''
    cp -r ${./steam_input_layout} steam_input_layout
    PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=$PWD python3 ${./test.py}
    cp -r steam_input_layout $out
  '';
  module = runCommand "steam-input-layout-module" { } "mkdir $out && ln -s ${tested} $out/steam_input_layout";
in
writeShellApplication {
  name = "steam-input-layout";
  text = ''PYTHONPATH=${module} exec ${python3}/bin/python3 -m steam_input_layout "$@"'';
}
