# Where modset finds each of our packages. One that has files of its own is in a release. The rest are
# only a modset.toml, which modset reads from the repo, so those needn't be released.
{ lib, definitions }:
let
  release = "github:btrepp/game-mods#";
  folder = "git+https://github.com/btrepp/game-mods#src/mods/";
  hasFiles = v: v.files or { } != { } && !(v ? source) || v.patches or { } != { };
in rec {
  isReleased = name: !(definitions ? ${name}) || lib.any hasFiles (lib.attrValues (definitions.${name}.platform or { }));
  address = name: (if isReleased name then release else folder) + name;
  nameOf = to: lib.removePrefix release (lib.removePrefix folder to);
}
