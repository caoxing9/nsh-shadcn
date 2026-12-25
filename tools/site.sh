#!/bin/sh
# Builds the docs site in site/: the gallery's web build in site/demo/ and
# the docs page (tools/preview.py) that runs it live, with a card per component
# made from the gallery's screenshots (tools/thumbs.py), and the image links
# to it show on social sites (tools/og.py), and new.sh, which makes an app from
# templates/app. Needs the NSH CLI 0.11,
# uv (for Pillow) and an LLVM with wasm32 support on PATH for C dependencies
# (macOS: `brew install llvm`, then PATH="$(brew --prefix llvm)/bin:$PATH").
set -eu
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
rm -rf "$ROOT/site"
mkdir -p "$ROOT/site"
(cd "$ROOT/examples/gallery" && nsh package --target web -o "$ROOT/site/.web")
mv "$ROOT/site/.web/"* "$ROOT/site/demo"
rmdir "$ROOT/site/.web"
uv run --no-project --with pillow python3 "$ROOT/tools/thumbs.py"
uv run --no-project --with pillow python3 "$ROOT/tools/og.py"
# The TSX examples must hold, and this writes the types the Markdown pages show.
(cd "$ROOT/examples/tsx" && nsh check)
python3 "$ROOT/tools/preview.py"
cp "$ROOT/tools/new.sh" "$ROOT/site/new.sh"
touch "$ROOT/site/.nojekyll"
echo "site: $ROOT/site"
