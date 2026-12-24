# What gets released: a zip for each of these mods.
{ runCommand, zip, mods }:
runCommand "game-mods-dist" { nativeBuildInputs = [ zip ]; } ''
  mkdir -p $out
  ${builtins.concatStringsSep "\n" (map (name: ''
    cp -r --no-preserve=mode ${mods.${name}} ${name}
    find ${name} -maxdepth 1 -name "*.sh" -exec chmod +x {} +
    zip -qr $out/${name}.zip ${name}
  '') (builtins.attrNames mods))}
''
