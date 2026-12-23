{
  description = "game-mods: small mods for PC games, made on Linux / SteamOS";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";

  outputs = { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      steam-input-bridge = pkgs.callPackage ./src/apps/steam-input-bridge { };
      uevr-loader = pkgs.callPackage ./src/apps/uevr-loader { };
      # Each loader is only a modset.toml that points at the official download.
      loaders = builtins.mapAttrs
        (name: _: pkgs.runCommand name { } "install -Dm644 ${./src/loaders/${name}/modset.toml} $out/modset.toml")
        (builtins.readDir ./src/loaders);
      mods = loaders // {
        mw5-clans-console-mode = pkgs.callPackage ./src/mods/mw5-clans-console-mode { };
        mw5-clans-steam-input = pkgs.callPackage ./src/mods/mw5-clans-steam-input { inherit steam-input-bridge; };
        mw5-mercs-steam-input = pkgs.callPackage ./src/mods/mw5-mercs-steam-input { inherit steam-input-bridge; };
        mw5-mercs-vr = pkgs.callPackage ./src/mods/mw5-mercs-vr { inherit uevr-loader; };
        pragmata-steam-input = pkgs.callPackage ./src/mods/pragmata-steam-input { inherit steam-input-bridge; };
        pragmata-suppress-mouse-switch = pkgs.callPackage ./src/mods/pragmata-suppress-mouse-switch { };
        stage-tour-random-song = pkgs.callPackage ./src/mods/stage-tour-random-song { };
      };
    in {
      # nix build .#pragmata-suppress-mouse-switch && ./result/install.sh
      packages.${system} = mods // {
        steam-input = pkgs.callPackage ./src/apps/steam-input { };
        modset = pkgs.callPackage ./src/apps/modset { };
        # One file each, for computers without nix.
        modset-static = pkgs.pkgsStatic.callPackage ./src/apps/modset { };
        modset-windows = pkgs.pkgsCross.mingwW64.callPackage ./src/apps/modset { };
        inherit steam-input-bridge;
        tdb-dump = pkgs.callPackage ./src/apps/re-engine { };
        inherit uevr-loader;
        dist = pkgs.callPackage ./dist { inherit mods; };
      };

      # Rust (apps), cross-compiling REFramework plugins (zig), disassembly
      # (binutils, pefile), archives, script linting.
      devShells.${system}.default = pkgs.mkShell {
        packages = [
          pkgs.cargo
          pkgs.rustc
          pkgs.clippy
          pkgs.rustfmt
          pkgs.zig
          pkgs.binutils
          pkgs.unzip
          pkgs.shellcheck
          (pkgs.python3.withPackages (p: [ p.pefile ]))
        ];
      };
    };
}
