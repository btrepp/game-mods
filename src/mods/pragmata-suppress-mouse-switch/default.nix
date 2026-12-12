# The mod folder as a package, with the pinned REFramework release in vendor/
# so install.sh runs offline.
{ runCommand, fetchurl }:
let
  reframework = fetchurl {
    url = "https://github.com/praydog/REFramework-nightly/releases/download/nightly-01470-dc8a6f97ff939b69c6605fb3d76cbfeb9b72d0fd/REFramework.zip";
    sha256 = "cf93daa78a48a03f2a2e88d33be1b665104983e692559b90b28dee65b31953bc";
  };
in
runCommand "pragmata-suppress-mouse-switch" { } ''
  cp -r ${./.} $out
  chmod -R u+w $out
  rm $out/default.nix
  mkdir -p $out/vendor
  ln -s ${reframework} $out/vendor/REFramework-01470.zip
''
