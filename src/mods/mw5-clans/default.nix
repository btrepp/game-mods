# The mod folder as a package: README, FINDINGS, install.sh.
{ runCommand }:
runCommand "mw5-clans" { } ''
  cp -r ${./.} $out
  chmod -R u+w $out
  rm $out/default.nix
''
