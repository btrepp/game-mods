# Where modset finds each of our packages: in this repo.
{ lib, folders }:
rec {
  isGame = name: lib.hasPrefix "src/games/" folders.${name};
  folder = name: folders.${name};
  address = name: "git+https://github.com/btrepp/game-mods#${folder name}";
  nameOf = to: lib.last (lib.splitString "/" to);
}
