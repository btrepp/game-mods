# The modset CLI. Builds from the workspace root (Cargo.toml + lock live there).
{ lib, rustPlatform }:
rustPlatform.buildRustPackage {
  pname = "modset";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../../..;
    fileset = lib.fileset.unions [ ../../../Cargo.toml ../../../Cargo.lock (lib.fileset.difference ../modset ../modset/README.md) ../steam-input ];
  };
  cargoLock.lockFile = ../../../Cargo.lock;
  cargoBuildFlags = [ "-p" "modset" ];
  cargoTestFlags = [ "-p" "modset" ];
}
