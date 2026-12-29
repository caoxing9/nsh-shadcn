#!/bin/sh
set -eu
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
rm -rf "$ROOT/site"
mkdir -p "$ROOT/site"
(cd "$ROOT/examples/gallery" && nsh package --target web -o "$ROOT/site/.web")
mv "$ROOT/site/.web/"* "$ROOT/site/demo"
rmdir "$ROOT/site/.web"
uv run --no-project --with pillow python3 "$ROOT/tools/thumbs.py"
uv run --no-project --with pillow python3 "$ROOT/tools/og.py"
uv run --no-project --with pillow python3 "$ROOT/tools/comparisons.py"
(cd "$ROOT/examples/tsx" && nsh check)
python3 "$ROOT/tools/preview.py"
cp "$ROOT/tools/new.sh" "$ROOT/site/new.sh"
touch "$ROOT/site/.nojekyll"
echo "site: $ROOT/site"
