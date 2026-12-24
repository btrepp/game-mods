# The catalogue's entries, as Markdown, from the modset.toml of everything in src/mods.
{ lib, writeText, definitions, by-hand }:
let
  repo = "https://github.com/btrepp/game-mods";
  address = name: "github:btrepp/game-mods#${name}";
  nameOf = lib.removePrefix (address "");
  packages = definitions;

  isGame = _: p: builtins.isAttrs (p.game or null);
  isMod = _: p: builtins.isString (p.game or null);
  isLoader = name: p: !isGame name p && !isMod name p;

  # Ours has an entry to link to; anyone else's is only an address.
  link = to: if packages ? ${nameOf to} then "[${nameOf to}](#${nameOf to})" else "`${to}`";
  links = to: lib.concatMapStringsSep ", " link to;
  usedBy = test: links (map address (lib.attrNames (lib.filterAttrs (_: test) packages)));
  needs = p: lib.attrValues (p.requires or { });
  builds = p: lib.concatMapStringsSep ", "
    (b: if b == "any" then "any" else "`${b}`") (lib.attrNames p.platform);

  row = title: text: lib.optional (text != "") "- **${title}:** ${text}";
  hasReadme = name: builtins.pathExists (../src/mods + "/${name}/README.md");
  files = name: lib.concatStringsSep ", " (
    [ "[download](${repo}/releases?q=${name}-&expanded=true)" ]
    ++ [ "[modset.toml](${repo}/blob/main/src/mods/${name}/modset.toml)" ]
    ++ lib.optional (by-hand ? ${name}) "[installing it by hand](by-hand/${name}.md)"
    ++ lib.optional (hasReadme name) "[README](${repo}/blob/main/src/mods/${name}/README.md)");

  # A set named after the game, as an example.
  install = name: p:
    if p ? by-hand then [ "modset can't install this one: ${p.by-hand}." ]
    else [
      "```sh"
      "modset add ${nameOf p.game} ${address name}"
      "modset apply ${nameOf p.game}"
      "```"
    ];
  entry = body: name: p: lib.concatStringsSep "\n" (
    [ "### ${name}" "" p.description "" ] ++ body name p ++ row "Files" (files name) ++ [ "" ]);

  mod = name: p:
    install name p ++ [ "" ]
    ++ row "Game" (link p.game)
    ++ row "Builds of the game" (builds p)
    ++ lib.optionals (!p ? by-hand)
      (row "Needs" (if needs p == [ ] then "nothing else" else links (needs p)));
  loader = name: p:
    row "Address" "`${address name}`"
    ++ row "Builds of the game" (builds p)
    ++ row "Needs" (links (needs p))
    ++ row "Used by" (usedBy (other: lib.elem (address name) (needs other)));
  game = name: p:
    row "Address" "`${address name}`"
    ++ row "Steam ID" (toString (p.game.steam or ""))
    ++ row "Mods" (usedBy (other: (other.game or null) == address name));

  section = title: test: body:
    "## ${title}\n\n" + lib.concatStringsSep "\n"
      (lib.mapAttrsToList (entry body) (lib.filterAttrs test packages));
in
writeText "catalogue.md" (lib.concatStringsSep "\n" [
  (section "Mods" isMod mod)
  (section "Loaders" isLoader loader)
  (section "Games" isGame game)
])
