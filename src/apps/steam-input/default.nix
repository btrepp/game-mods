# The steam-input CLI. Builds from the workspace root (Cargo.toml + lock live there).
{ lib, rustPlatform }:
rustPlatform.buildRustPackage {
  pname = "steam-input";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../../..;
    fileset = lib.fileset.unions [ ../../../Cargo.toml ../../../Cargo.lock ../modset ../steam-input ];
  };
  cargoLock.lockFile = ../../../Cargo.lock;
  cargoBuildFlags = [ "-p" "steam-input" ];
  cargoTestFlags = [ "-p" "steam-input" ];
}
