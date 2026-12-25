# The catalogue: src/apps/catalogue with what every modset.toml and game.toml here says.
{ lib, writeText, definitions, addresses }:
let
  repo = "https://github.com/btrepp/game-mods";
  inherit (addresses) address nameOf isReleased isGame folder;

  package = name: p:
    let
      file = if isGame name then "game.toml" else "modset.toml";
      path = "${folder name}/${name}";
    in {
      inherit name;
      inherit (p) description;
      isGame = isGame name;
      address = address name;
      tags = p.tags or [ ];
      game = if isGame name || !(p ? game) then null else nameOf p.game;
      needs = map nameOf (lib.attrValues (p.requires or { }));
      builds = lib.attrNames (p.platform or { });
      steam = if isGame name then p.game.steam or null else null;
      isTool = p ? tool;
      goesIn = p.folder or null;
      places = lib.mapAttrs' (to: lib.nameValuePair (nameOf to)) p.places;
      args = p.args or { };
      "with" = p."with" or { };
      settings = lib.mapAttrs (_: file: file.path) (p.settings or { });
      links = lib.optionalAttrs (builtins.pathExists (../. + "/${path}/README.md")) {
        README = "${repo}/blob/main/${path}/README.md";
      } // {
        ${file} = "${repo}/blob/main/${path}/${file}";
      } // lib.optionalAttrs (isReleased name) {
        download = "${repo}/releases?q=${name}-&expanded=true";
      };
    };
  # In a page, the only thing in JSON that needs care is what could end the script.
  data = lib.replaceStrings [ "<" ] [ "\\u003c" ] (builtins.toJSON (lib.mapAttrsToList package definitions));
in
writeText "catalogue.html"
  (lib.replaceStrings [ "@data@" ] [ data ] (builtins.readFile ../src/apps/catalogue/index.html))
