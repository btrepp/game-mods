# modset's docs as a website, with the catalogue's entries filled in. A link to a search for a
# package's releases, which works when the pages are read on GitHub, becomes the exact file in
# its newest release.
{ lib, runCommand, mdbook, releases, catalogue, by-hand }:
runCommand "modset-docs" { nativeBuildInputs = [ mdbook ]; } ''
  cp -r --no-preserve=mode ${./modset} src
  grep -qxF "<!-- packages -->" src/catalogue.md || { echo "nowhere to put the catalogue"; exit 1; }
  sed -i '/^<!-- packages -->$/,$d' src/catalogue.md # what's below is for reading it on GitHub
  cat ${catalogue} >> src/catalogue.md
  mkdir src/by-hand
  ${lib.concatStrings (lib.mapAttrsToList (name: guide: ''
    cp ${guide} src/by-hand/${name}.md
    echo "  - [${name} by hand](by-hand/${name}.md)" >> src/SUMMARY.md
  '') by-hand)}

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
  END
  mdbook build -d $out
''
