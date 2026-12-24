{
  description = "game-mods: small mods for PC games, made on Linux / SteamOS";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";

  outputs = { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      steam-input-bridge = pkgs.callPackage ./src/apps/steam-input-bridge { };
      uevr-loader = pkgs.callPackage ./src/apps/uevr-loader { };
      # One file each, for computers without nix.
      modset-static = pkgs.pkgsStatic.callPackage ./src/apps/modset { };
      modset-windows = pkgs.pkgsCross.mingw-msvcrt-x86_64.callPackage ./src/apps/modset { };
      # Everything in src/mods. One with only a modset.toml points at someone else's download.
      build = pkgs.lib.callPackageWith (pkgs // { inherit steam-input-bridge uevr-loader; });
      package = name: _:
        let dir = ./src/mods + "/${name}"; in
        if builtins.pathExists (dir + "/default.nix") then build dir { }
        else pkgs.runCommand name { } "install -Dm644 ${dir + "/modset.toml"} $out/modset.toml";
      mods = builtins.mapAttrs package (builtins.readDir ./src/mods);
      dist = pkgs.callPackage ./dist { inherit mods; };
      modset-dist = pkgs.callPackage ./dist/modset.nix { linux = modset-static; windows = modset-windows; };
      releases = pkgs.callPackage ./dist/releases.nix { inherit dist mods modset-dist; };
    in {
      # nix build .#pragmata-suppress-mouse-switch && ./result/install.sh
      packages.${system} = mods // {
        steam-input = pkgs.callPackage ./src/apps/steam-input { };
        modset = pkgs.callPackage ./src/apps/modset { };
        inherit modset-static modset-windows modset-dist;
        inherit steam-input-bridge;
        tdb-dump = pkgs.callPackage ./src/apps/re-engine { };
        inherit uevr-loader;
        inherit dist releases;
        docs = pkgs.callPackage ./docs/modset.nix {
          inherit releases;
          catalogue = pkgs.callPackage ./docs/catalogue.nix { inherit mods; };
        };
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
