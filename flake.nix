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
      # Everything in src/mods, and what its modset.toml says.
      definitions = builtins.mapAttrs (name: _: pkgs.lib.importTOML (./src/mods + "/${name}/modset.toml"))
        (builtins.readDir ./src/mods);
      by-hand = import ./dist/by-hand.nix { inherit (pkgs) lib writeText; inherit definitions; };
      build = pkgs.lib.callPackageWith (pkgs // { inherit steam-input-bridge uevr-loader; });
      package = name: _:
        let
          dir = ./src/mods + "/${name}";
          built = if builtins.pathExists (dir + "/default.nix") then build dir { } else dir;
        in pkgs.runCommand name { } (''
          cp -r --no-preserve=ownership ${built} $out
          chmod -R u+w $out
        '' + pkgs.lib.optionalString (by-hand ? ${name}) "cp ${by-hand.${name}} $out/INSTALL.md");
      mods = builtins.mapAttrs package definitions;
      dist = pkgs.callPackage ./dist { inherit mods; };
      modset-dist = pkgs.callPackage ./dist/modset.nix { linux = modset-static; windows = modset-windows; };
      releases = pkgs.callPackage ./dist/releases.nix { inherit dist mods modset-dist; };
    in {
      # nix build .#pragmata-suppress-mouse-switch, then follow result/INSTALL.md
      packages.${system} = mods // {
        steam-input = pkgs.callPackage ./src/apps/steam-input { };
        modset = pkgs.callPackage ./src/apps/modset { };
        inherit modset-static modset-windows modset-dist;
        inherit steam-input-bridge;
        tdb-dump = pkgs.callPackage ./src/apps/re-engine { };
        inherit uevr-loader;
        inherit dist releases;
        docs = pkgs.callPackage ./docs/modset.nix {
          inherit releases by-hand;
          catalogue = pkgs.callPackage ./docs/catalogue.nix { inherit definitions by-hand; };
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
