# modset for people without nix: one program per download.
{ runCommand, zip, linux, windows, mac }:
runCommand "modset-dist" { nativeBuildInputs = [ zip ]; } ''
  mkdir -p $out linux windows mac
  install -m755 ${linux}/bin/modset linux/
  install -m755 ${windows}/bin/modset.exe windows/
  install -m755 ${mac}/bin/modset mac/
  pack() { tar -C "$1" --sort=name --mtime=@1 --owner=0 --group=0 -czf "$out/$2" modset; }
  pack linux modset-linux-x64.tar.gz
  pack mac modset-macos.tar.gz
  # A zip has times in it, in local time, and its oldest is 1980.
  export TZ=UTC
  touch -d 1980-01-01 windows/modset.exe
  (cd windows && zip -qX $out/modset-windows-x64.zip modset.exe)
''
