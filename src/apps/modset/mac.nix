# modset for macOS, Apple and Intel in one program, built on Linux. Zig is only the linker and C
# compiler here: it can target macOS without Apple's SDK. Rust's libraries for macOS are the
# official ones, so the compiler has to be that same official release.
{ lib, stdenv, rust, rustPlatform, fetchurl, cargo-zigbuild, zig, modset }:
let
  inherit (rust.packages.prebuilt) cargo rustc-unwrapped;
  std = target: sha256: fetchurl {
    url = "https://static.rust-lang.org/dist/rust-std-${rustc-unwrapped.version}-${target}.tar.xz";
    inherit sha256;
  };
  libraries = [
    (std "aarch64-apple-darwin" "fe79d6ab5a0321de26463999d8c112b8ad3eafbcbcf822d66a2300b45dde1031")
    (std "x86_64-apple-darwin" "484d5b88b424ddd29df196e1eb9420c8335bb5fac90a3c37140253345a8c65c4")
  ];
in
stdenv.mkDerivation {
  pname = "modset-mac";
  inherit (modset) version src cargoDeps;
  nativeBuildInputs = [ rustPlatform.cargoSetupHook cargo cargo-zigbuild zig ];
  dontStrip = true; # Linux's would break the signature that Zig puts on it
  # It would also link itself as a shared library, which nothing uses and Zig can't do.
  postPatch = ''
    toml=$(find "$NIX_BUILD_TOP" -path '*sevenz-rust2-*/Cargo.toml')
    grep -A4 crate-type "$toml"
    sed -i 's/"cdylib",\?//' "$toml"
  '';
  buildPhase = ''
    export HOME=$TMPDIR MACOSX_DEPLOYMENT_TARGET=11.0 # the first for Apple's own chips
    sysroot=$TMPDIR/rust
    cp -r --no-preserve=mode $(${rustc-unwrapped}/bin/rustc --print sysroot) $sysroot
    for lib in ${lib.escapeShellArgs libraries}; do
      tar -xJf $lib --strip-components=2 -C $sysroot --wildcards '*/rust-std-*/lib'
    done
    mkdir wrapped
    printf '#!%s\nexec %s --sysroot %s "$@"\n' ${stdenv.shell} ${rustc-unwrapped}/bin/rustc $sysroot > wrapped/rustc
    chmod +x wrapped/rustc
    export RUSTC=$PWD/wrapped/rustc PATH=$PWD/wrapped:$PATH
    cargo zigbuild --offline --locked --release -p modset --target universal2-apple-darwin
  '';
  installPhase = "install -Dm755 target/universal2-apple-darwin/release/modset $out/bin/modset";
}
