# The mod folder as a package, with the steam-input-bridge DLL built in.
{ runCommand, steam-input-bridge }:
runCommand "mw5-mercs-steam-input" { } ''
  cp -r ${./.} $out
  chmod -R u+w $out
  rm $out/default.nix
  cp ${steam-input-bridge}/xinput1_3.dll $out/
''
