# What gets released: a zip per mod, or only its modset.toml if it's nothing more.
{ runCommand, zip, mods }:
runCommand "game-mods-dist" { nativeBuildInputs = [ zip ]; } ''
  mkdir -p $out
  ${builtins.concatStringsSep "\n" (map (name: ''
    if [ "$(ls -A ${mods.${name}})" = modset.toml ]; then
      cp --no-preserve=mode ${mods.${name}}/modset.toml $out/${name}.toml
    else
      cp -r --no-preserve=mode ${mods.${name}} ${name}
      find ${name} -maxdepth 1 -name "*.sh" -exec chmod +x {} +
      zip -qr $out/${name}.zip ${name}
    fi
  '') (builtins.attrNames mods))}
''
