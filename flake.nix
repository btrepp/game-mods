{
  description = "game-mods: small mods for PC games, made on Linux / SteamOS";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";

  outputs = { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      steam-input-bridge = pkgs.callPackage ./src/apps/steam-input-bridge { };
      steam-input-layout = pkgs.callPackage ./src/apps/steam-input-layout { };
      steam-input-mod = pkgs.callPackage ./src/apps/steam-input-layout/mod.nix { inherit steam-input-bridge steam-input-layout; };
      # One file each, for computers without nix.
      modset-static = pkgs.pkgsStatic.callPackage ./src/apps/modset { };
      modset-windows = pkgs.pkgsCross.mingw-msvcrt-x86_64.callPackage ./src/apps/modset { };
      modset-mac = pkgs.callPackage ./src/apps/modset/mac.nix { modset = pkgs.callPackage ./src/apps/modset { }; };
      # What the modset.toml or game.toml of each says, if modset can install it.
      toml-files = dir: file: pkgs.lib.filterAttrs (_: builtins.pathExists)
        (builtins.mapAttrs (name: _: dir + "/${name}/${file}") (builtins.readDir dir));
      # Like in modset, a mod is for any build of the game unless it says.
      read-mod = _: file: requires ({ platform.any = { }; } // pkgs.lib.importTOML file);
      # Just the addresses, and apart from that the folders that some go in.
      requires = p: p // {
        requires = builtins.mapAttrs (_: r: r.mod or r) (p.requires or { });
        places = pkgs.lib.mapAttrs' (_: r: pkgs.lib.nameValuePair r.mod r."in")
          (pkgs.lib.filterAttrs (_: r: r ? "in") (p.requires or { }));
      };
      read-game = _: file:
        let game = pkgs.lib.importTOML file; in
        requires (removeAttrs game [ "steam" "anti-cheat" ]) // { game = removeAttrs game [ "description" "tags" "settings" ]; };
      definitions = builtins.mapAttrs read-mod (toml-files ./src/mods "modset.toml")
        // builtins.mapAttrs read-game (toml-files ./src/games "game.toml");
      addresses = import ./dist/addresses.nix { inherit (pkgs) lib; inherit definitions; };
      modset-tool = pkgs.callPackage ./src/apps/modset-tool { };
      build = pkgs.lib.callPackageWith (pkgs // { inherit steam-input-mod modset-tool; });
      built = builtins.mapAttrs (_: file: build file { }) (toml-files ./src/mods "default.nix");
      dist = pkgs.callPackage ./dist { inherit built definitions; };
      # A built mod as a folder that doesn't need its zip, to try it before that's released.
      package = name: files: pkgs.runCommand name { } ''
        cp -r --no-preserve=ownership ${files} $out
        chmod -R u+w $out
        sed '/^source\./d' ${./src/mods + "/${name}/modset.toml"} > $out/modset.toml
        for file in ${./src/mods + "/${name}"}/modset.lock; do
          [ ! -e "$file" ] || cp "$file" $out/
        done
      '';
      modset-dist = pkgs.callPackage ./dist/modset.nix { linux = modset-static; windows = modset-windows; mac = modset-mac; };
      releases = pkgs.callPackage ./dist/releases.nix { inherit dist modset-dist; };
    in {
      # nix build .#stage-tour-random-song, then use result/ as the path of an override
      packages.${system} = builtins.mapAttrs package built // {
        steam-input = pkgs.callPackage ./src/apps/steam-input { };
        modset = pkgs.callPackage ./src/apps/modset { };
        inherit modset-static modset-windows modset-mac modset-dist;
        inherit steam-input-bridge steam-input-layout;
        tdb-dump = pkgs.callPackage ./src/apps/re-engine { };
        inherit dist releases;
        links = pkgs.callPackage ./dist/links.nix { inherit definitions built dist releases; };
        docs = pkgs.callPackage ./docs/modset.nix {
          releases = releases.override { dist = null; };
          catalogue = pkgs.callPackage ./docs/catalogue.nix { inherit definitions addresses; };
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
