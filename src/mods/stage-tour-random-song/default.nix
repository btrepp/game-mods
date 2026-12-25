# The mod folder with RandomSong.dll compiled from source. The game's own classes come from
# the outlines in stubs/, so this needs no game files and builds in CI.
{ runCommand, fetchurl, unzip, dotnet-sdk_8 }:
let
  # The same build that players get, going by modset.lock; only compiled against, not shipped.
  bepinex = fetchurl {
    name = "bepinex-il2cpp-x64.zip";
    url = "https://builds.bepinex.dev/projects/bepinex_be/794/BepInEx-Unity.IL2CPP-linux-x64-6.0.0-be.794%2B54792c7.zip";
    sha256 = "c6ad2a5e26135a683cb80d277ff0e0087784add040c86f27779031211dcb7f7a";
  };
in
runCommand "stage-tour-random-song" { nativeBuildInputs = [ unzip dotnet-sdk_8 ]; } ''
  export HOME=$TMPDIR DOTNET_CLI_TELEMETRY_OPTOUT=1
  unzip -q ${bepinex} -d bepinex
  csc=$(find -L ${dotnet-sdk_8} -path '*Roslyn/bincore/csc.dll' | head -1)
  mkdir refs
  compile() { # OUT SOURCE
    dotnet "$csc" -nologo -noconfig -nostdlib -target:library -langversion:latest -unsafe \
      -optimize -deterministic "-pathmap:$PWD=/build" "-out:$1" "$2" \
      $(printf -- '-r:%s ' bepinex/dotnet/{System,Microsoft,mscorlib,netstandard}*.dll bepinex/BepInEx/core/*.dll) \
      $(find refs -name '*.dll' -printf '-r:%p ')
  }
  for name in RebirthCommon.Package RebirthClient.Common RebirthClient.Scenes; do
    compile "refs/$name.dll" ${./stubs}/$name.cs
  done
  cp ${./RandomSong.cs} RandomSong.cs
  cp -r ${./.} $out
  chmod -R u+w $out
  compile $out/RandomSong.dll RandomSong.cs
  rm $out/default.nix
''
