# Builds a tool in Rust to WebAssembly, after its tests.
{ lib, stdenv, rustPlatform, cargo, rustc, lld }:
name: dir:
let
  root = ../../..;
  folder = lib.path.removePrefix root dir;
in
stdenv.mkDerivation {
  inherit name;
  src = lib.fileset.toSource {
    inherit root;
    fileset = lib.fileset.unions [ ./Cargo.toml ./src (dir + "/Cargo.toml") (dir + "/Cargo.lock") (dir + "/src") ];
  };
  cargoRoot = folder;
  cargoDeps = rustPlatform.importCargoLock { lockFile = dir + "/Cargo.lock"; };
  nativeBuildInputs = [ rustPlatform.cargoSetupHook cargo rustc lld ];
  env.CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER = "lld";
  buildPhase = ''
    cd ${folder}
    cargo test --offline --locked
    cargo build --offline --locked --release --target wasm32-unknown-unknown
  '';
  installPhase = ''
    install -Dm644 target/wasm32-unknown-unknown/release/${lib.replaceStrings [ "-" ] [ "_" ] name}.wasm $out/${name}.wasm
    cp ${dir + "/modset.toml"} $out/modset.toml
    cp ${dir + "/README.md"} $out/README.md
  '';
  dontFixup = true;
}
