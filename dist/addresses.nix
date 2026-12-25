# Where modset finds each of our packages. One that has files of its own is in a release. The rest are
# only a modset.toml or game.toml, which modset reads from the repo.
{ lib, definitions }:
let
  release = "github:btrepp/game-mods#";
  repo = "git+https://github.com/btrepp/game-mods#";
  hasFiles = v: v.files or { } != { } && !(v ? source) || lib.any (e: e."with" or { } != { }) (v.edits or [ ]);
in rec {
  isGame = name: builtins.isAttrs (definitions.${name}.game or null);
  folder = name: if isGame name then "src/games" else "src/mods";
  isReleased = name: !(definitions ? ${name}) || definitions.${name} ? tool
    || lib.any hasFiles (lib.attrValues (definitions.${name}.platform or { }));
  address = name: if isReleased name then "${release}${name}" else "${repo}${folder name}/${name}";
  nameOf = to: lib.foldl' (to: prefix: lib.removePrefix prefix to) to
    [ release "${repo}src/mods/" "${repo}src/games/" ];
}
