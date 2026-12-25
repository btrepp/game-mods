# Stops if a mod's link to its zip isn't to the one that's built now.
{ lib, runCommand, definitions, built, dist, releases }:
let
  repo = "https://github.com/btrepp/game-mods/releases/download/";
  sources = name: lib.catAttrs "source" (lib.attrValues definitions.${name}.platform);
  check = name: ''
    tag=$(sed -n 's/^${name}\.zip //p' ${releases})
    sha256=$(sha256sum < ${dist}/${name}.zip | cut -d' ' -f1)
    now="${repo}$tag/${name}.zip $sha256"
    [ "${lib.concatMapStringsSep " " (s: "${s.url} ${s.sha256}") (sources name)}" = "$now" ] || {
      echo "${name} doesn't use what's built now: run python3 dist/update-mods.py built"
      exit 1
    }
  '';
in
runCommand "links" { } (lib.concatMapStrings check (lib.attrNames built) + "touch $out")
