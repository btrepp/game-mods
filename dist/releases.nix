# Each released file and the release it's in, as lines of `file tag`. The release job makes its
# tags from this, and the docs their links, so a link is known before its release exists.
#
# A tag is a hash: for a mod, of the files it ships. For modset, of what it's built from, since
# its Mac build isn't nix's.
{ lib, runCommand, nix, dist, mods, modset-dist }:
let
  modsetSource = builtins.unsafeDiscardStringContext modset-dist.drvPath;
in
runCommand "releases" { nativeBuildInputs = [ nix ]; } ''
  tag() { echo "$1-$(printf %s "$2" | sha256sum | cut -c1-10)"; }
  mod() { echo "$(cd ${dist} && ls "$1".*) $(tag "$1" "$(nix-hash --type sha256 --sri "$2")")"; }
  {
    ${lib.concatStringsSep "\n    " (lib.mapAttrsToList (name: mod: "mod ${name} ${mod}") mods)}
    for file in $(ls ${modset-dist}) modset-macos.tar.gz; do
      echo "$file $(tag modset ${modsetSource})"
    done
  } > $out
''
