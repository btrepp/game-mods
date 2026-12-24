# modset's docs as a website, with the catalogue filled in. A link to a search for a
# package's releases, which works when the pages are read on GitHub, becomes the exact file in
# its newest release.
{ lib, runCommand, mdbook, releases, catalogue, by-hand }:
runCommand "modset-docs" { nativeBuildInputs = [ mdbook ]; } ''
  cp -r --no-preserve=mode ${./modset} src
  grep -qxF "<!-- packages -->" src/catalogue/README.md || { echo "nowhere to put the catalogue"; exit 1; }
  sed -i '/^<!-- packages -->$/,$d' src/catalogue/README.md # what's below is for reading it on GitHub
  cat ${catalogue}/index.md >> src/catalogue/README.md
  cat ${catalogue}/summary.md >> src/SUMMARY.md
  for page in ${catalogue}/*.md; do
    case $page in */index.md | */summary.md) ;; *) cp "$page" src/catalogue/ ;; esac
  done
  mkdir src/by-hand
  ${lib.concatStrings (lib.mapAttrsToList (name: guide: ''
    cp ${guide} src/by-hand/${name}.md
  '') by-hand)}

  # GitHub shows a folder's README.md, and a website its index.html
  find src -name README.md -execdir mv {} index.md \;
  find src -name "*.md" -exec sed -i 's|\](\([^):]*/\)\?README\.md|](\1index.md|g' {} +

  repo=https://github.com/btrepp/game-mods/releases
  while read -r file tag; do
    name=''${tag%-*}
    search="$repo?q=$name-&expanded=true"
    [ "$name" != modset ] || search="$search#$file"
    grep -rqF "($search)" src || { echo "the docs don't link to $file: $search"; exit 1; }
    find src -name "*.md" -exec sed -i "s|($search)|($repo/download/$tag/$file)|g" {} +
  done < ${releases}
  if grep -rnF "$repo?q=" src; then echo "a link to a release that doesn't exist"; exit 1; fi

  cat > book.toml <<'END'
  [book]
  title = "modset"
  src = "src"
  [output.html]
  git-repository-url = "https://github.com/btrepp/game-mods"
  [output.html.fold]
  enable = true
  [output.html.redirect] # where these were when each was one long page
  "/catalogue.html" = "catalogue/index.html"
  "/sets.html" = "sets/index.html"
  "/packages.html" = "packages/index.html"
  "/format.html" = "format/index.html"
  END
  mdbook build -d $out
''
