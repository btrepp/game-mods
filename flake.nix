{
  description = "game-input-fixes: controller + gyro fixes for PC games";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";

  outputs = { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      mods = {
        mw5-clans = pkgs.callPackage ./src/mods/mw5-clans { };
        pragmata = pkgs.callPackage ./src/mods/pragmata { };
      };
    in {
      # nix build .#pragmata && ./result/install.sh
      packages.${system} = mods // {
        tdb-dump = pkgs.callPackage ./src/tools/re-engine { };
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
