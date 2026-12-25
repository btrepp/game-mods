# Each released file and the release it's in, as lines of `file tag`. The release job makes its tags from
# this, and the docs and mods their links, so a link is known before its release exists.
#
# A tag is a hash of the files.
{ lib, runCommand, nix, dist, modset-dist }:
runCommand "releases" { nativeBuildInputs = [ nix ]; } ''
  tag() { echo "$1-$(nix-hash --type sha256 --sri "$2" | tr -d '\n' | sha256sum | cut -c1-10)"; }
  {
    ${lib.optionalString (dist != null) ''
      for file in $(ls ${dist}); do
        echo "$file $(tag "''${file%.zip}" "${dist}/$file")"
      done
    ''}
    for file in $(ls ${modset-dist}); do
      echo "$file $(tag modset ${modset-dist})"
    done
  } > $out
''
