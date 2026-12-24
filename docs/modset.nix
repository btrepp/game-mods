# modset's docs as a website, with the catalogue next to them, in catalogue/. A link to a search for a
# package's releases, which works when the pages are read on GitHub, becomes the exact file in
# its newest release.
{ lib, runCommand, mdbook, releases, catalogue }:
runCommand "modset-docs" { nativeBuildInputs = [ mdbook ]; } ''
  cp -r --no-preserve=mode ${./modset} src
  cp ${./modset.css} modset.css
  cp ${./modset.js} modset.js
  cp --no-preserve=mode ${catalogue} catalogue.html

  # GitHub shows a folder's README.md, and a website its index.html
  find src -name README.md -execdir mv {} index.md \;
  find src -name "*.md" -exec sed -i 's|\](\([^):]*/\)\?README\.md|](\1index.md|g' {} +

  repo=https://github.com/btrepp/game-mods/releases
  while read -r file tag; do
    name=''${tag%-*}
    search="$repo?q=$name-&expanded=true"
    [ "$name" != modset ] || search="$search#$file"
    grep -rqF -e "($search)" -e "\"$search\"" src catalogue.html || { echo "the docs don't link to $file: $search"; exit 1; }
    find src -name "*.md" -exec sed -i "s|($search)|($repo/download/$tag/$file)|g" {} +
    sed -i "s|\"$search\"|\"$repo/download/$tag/$file\"|g" catalogue.html
  done < ${releases}
  if grep -rnF "$repo?q=" src catalogue.html; then echo "a link to a release that doesn't exist"; exit 1; fi

  cat > book.toml <<'END'
  [book]
  title = "modset"
  src = "src"
  [output.html]
  git-repository-url = "https://github.com/btrepp/game-mods"
  additional-css = ["modset.css"]
  additional-js = ["modset.js"]
  [output.html.fold]
  enable = true
  [output.html.redirect] # where these were when each was one long page
  "/sets.html" = "sets/index.html"
  "/packages.html" = "packages/index.html"
  "/format.html" = "format/index.html"
  END
  mdbook build -d $out
  mkdir $out/catalogue
  mv catalogue.html $out/catalogue/index.html
  # The one in the sidebar goes straight there.
  echo '<!doctype html><meta http-equiv="refresh" content="0; url=catalogue/">' > $out/catalogue.html
''
