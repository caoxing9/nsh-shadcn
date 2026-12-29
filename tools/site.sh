#!/bin/sh
set -eu
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
python3 "$ROOT/tools/blocks.py" --check
rm -rf "$ROOT/site"
mkdir -p "$ROOT/site"
package_for_web() {
  (cd "$ROOT/examples/$1" && nsh package --target web -o "$ROOT/site/.web")
  mv "$ROOT/site/.web/"* "$ROOT/site/$2"
  rmdir "$ROOT/site/.web"
}
package_for_web gallery demo
package_for_web blocks blocks-demo
uv run --no-project --with pillow python3 "$ROOT/tools/thumbs.py"
uv run --no-project --with pillow python3 "$ROOT/tools/og.py"
uv run --no-project --with pillow python3 "$ROOT/tools/comparisons.py"
(cd "$ROOT/examples/tsx" && nsh check)
python3 "$ROOT/tools/preview.py"
cp "$ROOT/tools/new.sh" "$ROOT/site/new.sh"
touch "$ROOT/site/.nojekyll"
echo "site: $ROOT/site"
