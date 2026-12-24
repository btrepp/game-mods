# The modset CLI. Builds from the workspace root (Cargo.toml + lock live there).
{ lib, stdenv, rustPlatform }:
rustPlatform.buildRustPackage ({
  pname = "modset";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../../..;
    fileset = lib.fileset.unions [ ../../../Cargo.toml ../../../Cargo.lock ../modset/src ../modset/Cargo.toml ../steam-input ];
  };
  cargoLock.lockFile = ../../../Cargo.lock;
  cargoBuildFlags = [ "-p" "modset" ];
  cargoTestFlags = [ "-p" "modset" ];
} // lib.optionalAttrs stdenv.hostPlatform.isWindows {
  # Nothing in the program that changes with each build, or each would be a new version: when it was
  # built, and the symbols, which have names of temporary files.
  env.CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = "-C link-arg=-Wl,--no-insert-timestamp -C strip=symbols";
})
