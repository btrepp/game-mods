# INSTALL.md for each mod: what modset would do, as steps to do by hand. Made from the same
# modset.toml, so it can't fall behind.
{ lib, writeText, src, definitions, addresses }:
let
  inherit (addresses) address nameOf;
  define = to: definitions.${nameOf to};
  needs = p: lib.attrValues (p.requires or { });

  # What it requires first, then itself.
  everything = name:
    lib.unique (lib.concatMap (a: everything (nameOf a)) (needs definitions.${name}) ++ [ name ]);

  # Whether its modset.lock has the others as they are here, which is what the steps are for.
  isCurrent = name:
    let
      dir = name: src + "/${if addresses.isGame name then "games" else "mods"}/${name}";
      files = name: lib.filter builtins.pathExists
        (map (file: dir name + "/${file}") [ "game.toml" "modset.lock" "modset.toml" ]); # like modset, for the checksum
      sum = name: builtins.hashString "sha256" (lib.concatMapStrings builtins.readFile (files name));
      lock = dir name + "/modset.lock";
      locked = if builtins.pathExists lock then (lib.importTOML lock).package else [ ];
    in lib.all (l: !(l ? commit) || l.sha256 == sum (nameOf l.name)) locked;

  # The builds of the game that all of them have something for.
  variant = build: name:
    let
      p = definitions.${name}.platform;
      both = build != "any" && p ? ${build} && p ? any;
    in
    if both && (p.any ? source || p.${build} ? source)
    then throw "${name}: the steps by hand can't tell files from several places apart yet"
    else if both then lib.recursiveUpdate p.any p.${build} // { edits = p.any.edits or [ ] ++ p.${build}.edits or [ ]; }
    else p.${build} or p.any or null;
  builds = names:
    let
      own = lib.unique (lib.concatMap (n: lib.attrNames definitions.${n}.platform) names);
      all = lib.filter (b: lib.all (n: variant b n != null) names) (lib.remove "any" own);
    in if all == [ ] then [ "any" ] else all;
  buildNames = {
    linux-x64 = "The game's Linux build";
    windows-x64 = "The game's Windows build (also on Linux, with Proton)";
  };

  # The folder that a package's paths start in, like modset's home.rs. Ours never disagree on it.
  join = folder: path: if folder == "." then path else if path == "." then folder else "${folder}/${path}";
  home = names: name:
    let
      by = lib.filter (other: definitions.${other}.places ? ${address name}) names;
      said = map (other: join (home names other) definitions.${other}.places.${address name}) by;
    in if said == [ ] then "." else lib.last said;
  full = names: name: path: if lib.hasPrefix "%" path then path else join (home names name) path;

  # Paths as the player sees them.
  place = names: name: path:
    let its = full names name path; in
    if its == "." then "the top of the game folder" else "`${its}`";
  file = path: if path == "." then "everything" else "`${path}`";

  # A file on Nexus is written nxm://game/mods/12/files/345, which has a page to get it from.
  download = source:
    let nexus = builtins.match "nxm://([a-z0-9]+)/mods/([0-9]+)/files/([0-9]+)" source.url; in
    if source.interactive or false then "Get the file from <${source.url}>"
    else if nexus != null then
      "Get the file from <https://www.nexusmods.com/${lib.elemAt nexus 0}/mods/${lib.elemAt nexus 1}?tab=files&file_id=${lib.elemAt nexus 2}>"
    else "Download <${source.url}>";

  copy = names: build: mod: number: name:
    let v = variant build name; p = definitions.${name}; in
    ''
      ### ${toString number}. ${if name == mod then "The mod" else name}

    '' + (if v ? source then ''
      ${p.description}

      ${download v.source} and unpack it.
      Its SHA-256 checksum should be `${v.source.sha256}`.
    '' else if name == mod then ''
      These are in the zip that this file came in.
    '' else ''
      Download the zip from <https://github.com/btrepp/game-mods/releases?q=${name}-> and unpack it.
    '') + ''

      | Copy | To |
      |---|---|
      ${lib.concatStringsSep "\n" (lib.mapAttrsToList
        (from: to: "| ${file from} | ${place names name to} |") v.files)}
    '';

  asks = e: lib.concatStringsSep ", " (
    lib.mapAttrsToList (name: path: "${name}: `${path}`") (e."with" or { })
    ++ lib.mapAttrsToList (name: value: "${name}: `${builtins.toJSON value}`") (e.args or { }));

  # A tool's README says how to do the same without modset.
  edit = names: build: name:
    map (e:
      let its = nameOf definitions.${name}.requires.${e.tool}; in
      "| ${place names name e.file} | ${asks e} | [${its}](https://github.com/btrepp/game-mods/blob/main/src/mods/${its}/README.md) |")
      ((variant build name).edits or [ ]);
  edits = rows: lib.optional (rows != [ ]) ''
    ### Changes to those files

    Change these where you've copied them to. Files in the second column are in the zip of the mod, and the last
    column says how to use them.

    | File | With | How |
    |---|---|---|
    ${lib.concatStringsSep "\n" rows}
  '';

  hide = rows: lib.optional (rows != [ ]) ''
    ### The game's own files

    Rename these in the game folder, by adding `.modset-off` to the end:

    ${lib.concatMapStringsSep "\n" (path: "- ${path}") rows}
  '';

  # What's set in each of a package's settings files. Whatever requires a package goes over it.
  values = names: name:
    let
      calls = other: (definitions.${other}.requires or { })
        // lib.optionalAttrs (definitions.${other} ? game) { inherit (definitions.${other}) game; };
      said = other: lib.concatLists (lib.mapAttrsToList
        (as: address: lib.optional (nameOf address == name) (definitions.${other}.values.${as} or { }))
        (calls other));
      own = definitions.${name}.values.self or { };
    in lib.foldl' lib.recursiveUpdate own (lib.concatMap said names);
  value = v: if lib.isBool v then lib.boolToString v else toString v;
  lines = lib.mapAttrsToList (k: v: "${k} = ${value v}");
  ini = all:
    let sections = lib.filterAttrs (_: lib.isAttrs) all; in
    lib.concatStringsSep "\n" (lines (removeAttrs all (lib.attrNames sections))
      ++ lib.concatLists (lib.mapAttrsToList (s: keys: [ "[${s}]" ] ++ lines keys) sections));
  # Names in names, like the file has them. The rest of the file isn't shown.
  json = nested "";
  nested = indent: all: "{\n" + lib.concatStringsSep ",\n" (lib.mapAttrsToList
    (k: v: "${indent}  ${builtins.toJSON k}: ${if lib.isAttrs v then nested "${indent}  " v else builtins.toJSON v}") all)
    + "\n${indent}}";
  setting = names: name:
    lib.mapAttrsToList (file: all: ''
      In ${place names name definitions.${name}.settings.${file}.path}, set:

      ```${format name file}
      ${(written.${format name file} or (throw "the steps by hand can't show ${format name file} yet")) all}
      ```
    '') (values names name);
  written = { inherit ini json; };
  # Our tools for settings are named after the format.
  format = name: file: nameOf definitions.${name}.requires.${definitions.${name}.settings.${file}.tool};

  # The DLLs that go next to the game's program, which Proton has to be told about. That's at the top, or where
  # a mod for the game puts a loader. If a whole folder goes there, there's no telling what's in it, so our
  # packages have to name the files.
  dlls = build: names: name:
    let
      forGame = lib.filter (other: definitions.${other} ? game) names;
      beside = [ "." ] ++ lib.concatMap (other: map (join (home names other)) (lib.attrValues definitions.${other}.places)) forGame;
      to = map (full names name) (lib.attrValues ((variant build name).files or { }));
      whole = lib.intersectLists beside to;
    in
    if build != "windows-x64" then [ ]
    else if whole != [ ] then throw "${name} has to name the files that go in ${lib.head whole}"
    else map (path: lib.removeSuffix ".dll" (lib.toLower (baseNameOf path)))
      (lib.filter (path: lib.elem (dirOf path) beside && lib.hasSuffix ".dll" (lib.toLower path)) to);

  launch = build: names:
    let
      commands = lib.unique (lib.concatMap (n: lib.toList ((variant build n).launch.command or [ ])) names);
      command = if commands == [ ] then "%command%" else lib.concatStringsSep " " commands;
      proxies = lib.unique (lib.concatMap (dlls build names) names);
      script = lib.head (lib.splitString " " command);
      env = lib.optionalString (proxies != [ ]) "WINEDLLOVERRIDES=\"${lib.concatStringsSep "," (lib.sort lib.lessThan proxies)}=n,b\" ";
    in lib.optional (env + command != "%command%") (''
      ${if env == "" then "In Steam, open the game's Properties and set its launch options to:"
        else "On Linux, open the game's Properties in Steam and set its launch options to this. On Windows, there's\nnothing to set."}

      ```
      ${env}${command}
      ```
    '' + lib.optionalString (lib.hasPrefix "./" script) ''

      That script has to be executable. In a terminal in the game folder: `chmod +x ${lib.removePrefix "./" script}`
    '');

  steps = names: build:
    let
      copied = lib.filter (n: (variant build n).files or { } != { }) names;
      copies = lib.imap1 (copy names build (lib.last names)) copied;
      sets = lib.concatMap (setting names) ([ (nameOf definitions.${lib.last names}.game) ] ++ names);
    in lib.concatStringsSep "\n" (
      lib.optional (build != "any") "## ${buildNames.${build}}\n"
      ++ copies
      ++ edits (lib.concatMap (edit names build) names)
      ++ hide (lib.concatMap (n: map (place names n) ((variant build n).hide or [ ])) names)
      ++ lib.optional (sets != [ ]) ''
        ### Settings

        Note the old values first, to put them back later. If the file or section doesn't exist, make it.
      ''
      ++ sets
      ++ map (l: "### Launch options\n\n" + l) (launch build names));

  guide = name: p:
    let
      names = everything name;
      game = (define p.game).game;
      text = if !isCurrent name then ''
        It was made with an older version of another mod, so there are no steps for this one. Use modset.
      '' else lib.concatMapStringsSep "\n" (steps names) (builds names);
      appData = lib.hasInfix "APPDATA%" text;
    in writeText "INSTALL.md" ''
      # Installing ${name}

      ${p.description}

      ## The easy way

      [modset](https://btrepp.github.io/game-mods/) installs this mod and what it needs, updates it, and
      takes it out again:

      ```
      modset add ${nameOf p.game} ${address name}
      modset apply ${nameOf p.game}
      ```

      ## By hand

      For ${(define p.game).description}.

      ${lib.optionalString (game ? anti-cheat) "This game has ${game.anti-cheat}, and any mod can get you banned, even one that doesn't cheat.\n"}${if appData then "Start the game once so that it makes its settings folders, then quit it." else "Quit the game first."} To find its folder, right-click it in Steam, then Manage > Browse local files.
      Paths below are in there. If a folder already exists, add to it.
      ${lib.optionalString appData ''

        On Windows, type `%LOCALAPPDATA%` or `%APPDATA%` in Explorer to open it. With Proton, they're `Local` and `Roaming` in
        `compatdata/${toString game.steam}/pfx/drive_c/users/steamuser/AppData`, in the `steamapps` folder that has the game.
      ''}
      ${text}
      ## Taking it out

      Quit the game, ${lib.optionalString (lib.hasInfix "### Launch options" text) "clear the launch options, "}${lib.optionalString (lib.hasInfix "### Settings" text) "put the settings back, "}${lib.optionalString (lib.hasInfix "### The game's own files" text) "name the game's files as they were, "}${if lib.hasInfix "| Copy |" text then "then delete what you copied. Keep anything that another mod still uses." else "and that's it."}
    '';
in
lib.mapAttrs guide
  (lib.filterAttrs (_: p: builtins.isString (p.game or null)) definitions)
