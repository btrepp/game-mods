# The tool, as WebAssembly.
{ lib, runCommand, cargo, rustc, lld, stdenv }:
runCommand "bps" {
  nativeBuildInputs = [ cargo rustc lld stdenv.cc ];
  src = lib.fileset.toSource { root = ./.; fileset = lib.fileset.unions [ ./Cargo.toml ./Cargo.lock ./src ]; };
} ''
  export HOME=$TMPDIR CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER=lld
  cp -r --no-preserve=mode $src source
  cd source
  cargo test --offline --locked
  cargo build --offline --locked --release --target wasm32-unknown-unknown
  install -Dm644 -t $out target/wasm32-unknown-unknown/release/bps.wasm
  cp ${./modset.toml} $out/modset.toml
  cp ${./README.md} $out/README.md
''
