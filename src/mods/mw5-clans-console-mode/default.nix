# The mod folder as a package: README, FINDINGS, install.sh.
{ runCommand }:
runCommand "mw5-clans-console-mode" { } ''
  cp -r ${./.} $out
  chmod -R u+w $out
  rm $out/default.nix
''
