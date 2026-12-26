# What gets released: a zip for each mod that has something to build. Its modset.toml points at that like it would
# at anyone else's download.
{ lib, runCommand, zip, built }:
let
  pack = name: files: ''
    (
      cp -r --no-preserve=mode ${files} ${name}
      cd ${name}
      rm -f *.md
      # The same files make the same zip, wherever it's made. A zip's oldest time is 1980.
      find . -exec touch -d 1980-01-01 {} +
      find . -type f | sort | zip -qX $out/${name}.zip -@
    )
  '';
in
runCommand "game-mods-dist" { nativeBuildInputs = [ zip ]; } ''
  export TZ=UTC LC_ALL=C
  mkdir -p $out
  ${lib.concatStrings (lib.mapAttrsToList pack built)}
''
