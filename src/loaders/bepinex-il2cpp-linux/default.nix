# Only the package file: it points at BepInEx's own download.
{ runCommand }:
runCommand "bepinex-il2cpp-linux" { } "install -Dm644 ${./modset.toml} $out/modset.toml"
