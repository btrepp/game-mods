# modset for people without nix: one program per download. The Mac one is built on a Mac, in CI.
{ runCommand, zip, linux, windows }:
runCommand "modset-dist" { nativeBuildInputs = [ zip ]; } ''
  mkdir -p $out linux windows
  install -m755 ${linux}/bin/modset linux/
  install -m755 ${windows}/bin/modset.exe windows/
  tar -C linux --sort=name --mtime=@1 --owner=0 --group=0 -czf $out/modset-linux-x64.tar.gz modset
  (cd windows && zip -qX $out/modset-windows-x64.zip modset.exe)
''
