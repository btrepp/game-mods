# The mod folder as a package, with the steam-input-bridge DLL built in.
{ runCommand, steam-input-bridge }:
runCommand "mw5-clans-steam-input" { } ''
  cp -r ${./.} $out
  chmod -R u+w $out
  rm $out/default.nix
  cp ${steam-input-bridge}/xinput1_4.dll $out/
''
