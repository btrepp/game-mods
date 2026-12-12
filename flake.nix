{
  description = "game-mods: small mods for PC games, made on Linux / SteamOS";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";

  outputs = { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      mods = {
        mw5-clans-console-mode = pkgs.callPackage ./src/mods/mw5-clans-console-mode { };
        pragmata-suppress-mouse-switch = pkgs.callPackage ./src/mods/pragmata-suppress-mouse-switch { };
      };
    in {
      # nix build .#pragmata-suppress-mouse-switch && ./result/install.sh
      packages.${system} = mods // {
        tdb-dump = pkgs.callPackage ./src/apps/re-engine { };
        dist = pkgs.callPackage ./dist { inherit mods; };
      };

      # Tools for finding fixes: cross-compiling REFramework plugins (zig),
      # disassembly (binutils, pefile), archives, script linting.
      devShells.${system}.default = pkgs.mkShell {
        packages = [
          pkgs.zig
          pkgs.binutils
          pkgs.unzip
          pkgs.shellcheck
          (pkgs.python3.withPackages (p: [ p.pefile ]))
        ];
      };
    };
}
