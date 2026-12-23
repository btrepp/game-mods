# Release archives: one zip per mod, without vendor/ (install.sh downloads its
# pinned, checksum-verified dependencies itself).
{ runCommand, zip, mods }:
runCommand "game-mods-dist" { nativeBuildInputs = [ zip ]; } ''
  mkdir -p $out
  ${builtins.concatStringsSep "\n" (map (name: ''
    cp -r --no-preserve=mode ${mods.${name}} ${name}
    find ${name} -maxdepth 1 -name "*.sh" -exec chmod +x {} +
    rm -rf ${name}/vendor
    zip -qr $out/${name}.zip ${name}
  '') (builtins.attrNames mods))}
''
