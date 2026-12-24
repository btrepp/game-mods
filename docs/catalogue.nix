# The catalogue as Markdown, from the modset.toml of everything in src/mods: a page for each, a
# list of them (index.md) and their part of the sidebar (summary.md).
{ lib, linkFarm, writeText, definitions, addresses, by-hand }:
let
  repo = "https://github.com/btrepp/game-mods";
  inherit (addresses) address nameOf isReleased;
  packages = definitions;

  isGame = _: p: builtins.isAttrs (p.game or null);
  isMod = name: p: !isGame name p;

  # Ours has a page to link to; anyone else's is only an address.
  link = to: if packages ? ${nameOf to} then "[${nameOf to}](${nameOf to}.md)" else "`${to}`";
  links = to: lib.concatMapStringsSep ", " link to;
  usedBy = test: links (map address (lib.attrNames (lib.filterAttrs (_: test) packages)));
  needs = p: lib.attrValues (p.requires or { });
  builds = p: lib.concatMapStringsSep ", "
    (b: if b == "any" then "any" else "`${b}`") (lib.attrNames p.platform);

  row = title: text: lib.optional (text != "") "- **${title}:** ${text}";
  hasReadme = name: builtins.pathExists (../src/mods + "/${name}/README.md");
  files = name: lib.concatStringsSep ", " (
    lib.optional (isReleased name) "[download](${repo}/releases?q=${name}-&expanded=true)"
    ++ [ "[modset.toml](${repo}/blob/main/src/mods/${name}/modset.toml)" ]
    ++ lib.optional (by-hand ? ${name}) "[installing it by hand](../by-hand/${name}.md)"
    ++ lib.optional (hasReadme name) "[README](${repo}/blob/main/src/mods/${name}/README.md)");

  settingsFiles = p: lib.concatStringsSep ", "
    (lib.mapAttrsToList (file: f: "`${file}` is `${f.path}`") (p.settings or { }));

  # A set named after the game, as an example.
  install = name: p:
    if !(p ? game) then [ "You don't have to add this one. It comes with the mods that need it." ]
    else [
      "```sh"
      "modset add ${nameOf p.game} ${address name}"
      "modset apply ${nameOf p.game}"
      "```"
    ];
  page = body: name: p: lib.concatStringsSep "\n" (
    [ "# ${name}" "" p.description "" ] ++ body name p ++ row "Files" (files name) ++ [ "" ]);

  mod = name: p:
    install name p ++ [ "" ]
    ++ row "Address" (lib.optionalString (!(p ? game)) "`${address name}`")
    ++ row "Game" (if p ? game then link p.game else "any that it works with")
    ++ row "Builds of the game" (builds p)
    ++ row "Needs" (if needs p == [ ] then "nothing else" else links (needs p))
    ++ row "Settings files" (settingsFiles p)
    ++ row "Used by" (usedBy (other: lib.elem (address name) (needs other)));
  game = name: p:
    row "Address" "`${address name}`"
    ++ row "Steam ID" (toString (p.game.steam or ""))
    ++ row "Settings files" (settingsFiles p)
    ++ row "Mods" (usedBy (other: (other.game or null) == address name));

  list = title: test: "## ${title}\n\n" + lib.concatStrings
    (lib.mapAttrsToList (name: p: "- [${name}](${name}.md): ${p.description}\n") (lib.filterAttrs test packages));
  sidebar = name: _: "  - [${name}](catalogue/${name}.md)\n"
    + lib.optionalString (by-hand ? ${name}) "    - [By hand](by-hand/${name}.md)\n";
  inSidebar = test: lib.concatStrings (lib.mapAttrsToList sidebar (lib.filterAttrs test packages));

  pages = lib.mapAttrs' (name: p: lib.nameValuePair "${name}.md"
    (page (if isGame name p then game else mod) name p)) packages;
in
linkFarm "catalogue" (lib.mapAttrs writeText (pages // {
  "index.md" = list "Mods" isMod + "\n" + list "Games" isGame;
  "summary.md" = inSidebar isMod + inSidebar isGame;
}))
