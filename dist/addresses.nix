# Where modset finds each of our packages: in this repo.
{ lib, definitions }:
let
  repo = "git+https://github.com/btrepp/game-mods#";
in rec {
  isGame = name: builtins.isAttrs (definitions.${name}.game or null);
  folder = name: if isGame name then "src/games" else "src/mods";
  address = name: "${repo}${folder name}/${name}";
  nameOf = to: lib.removePrefix "${repo}src/mods/" (lib.removePrefix "${repo}src/games/" to);
}
