# Each released file and the release it's in, as lines of `file tag`. The release job makes its
# tags from this, and the docs their links, so a link is known before its release exists.
#
# A tag is a hash of the files that are shipped.
{ lib, runCommand, nix, dist, mods, modset-dist }:
runCommand "releases" { nativeBuildInputs = [ nix ]; } ''
  tag() { echo "$1-$(nix-hash --type sha256 --sri "$2" | tr -d '\n' | sha256sum | cut -c1-10)"; }
  mod() { echo "$(cd ${dist} && ls "$1".*) $(tag "$1" "$2")"; }
  {
    ${lib.concatStringsSep "\n    " (lib.mapAttrsToList (name: mod: "mod ${name} ${mod}") mods)}
    for file in $(ls ${modset-dist}); do
      echo "$file $(tag modset ${modset-dist})"
    done
  } > $out
''
