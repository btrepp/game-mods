# The mod folder as a package. RandomSong.dll isn't in it: compiling needs interop files
# generated from the installed game (build.sh).
{ runCommand }:
runCommand "stage-tour-random-song" { } ''
  cp -r ${./.} $out
  chmod -R u+w $out
  rm $out/default.nix
''
