# What gets released: a zip for each mod that has something to build. Its modset.toml stays here in git, and
# points at the zip like it would at anyone else's download. So only what the modset.toml names goes in.
{ lib, runCommand, zip, built, definitions }:
let
  names = mod: lib.unique (lib.toList (mod.tool or [ ])
    ++ lib.concatMap (p: lib.attrNames (p.files or { })) (lib.attrValues mod.platform));
  pack = name: files: ''
    (
      mkdir ${name}
      cd ${files}
      cp -r --no-preserve=mode --parents ${lib.escapeShellArgs (names definitions.${name})} $OLDPWD/${name}
      cd $OLDPWD/${name}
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
