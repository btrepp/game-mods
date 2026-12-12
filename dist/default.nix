# Release archives: one zip per mod, without vendor/ (install.sh downloads its
# pinned, checksum-verified dependencies itself).
{ runCommand, zip, mods }:
runCommand "game-input-fixes-dist" { nativeBuildInputs = [ zip ]; } ''
  mkdir -p $out
  ${builtins.concatStringsSep "\n" (map (name: ''
    cp -r --no-preserve=mode ${mods.${name}} ${name}
    chmod +x ${name}/*.sh
    rm -rf ${name}/vendor
    zip -qr $out/${name}.zip ${name}
  '') (builtins.attrNames mods))}
''
