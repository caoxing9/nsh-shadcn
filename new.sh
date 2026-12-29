#!/bin/sh
set -eu

die() {
  echo "error: $*" >&2
  exit 1
}

main() {
  [ $# -eq 1 ] || [ $# -eq 2 ] || die "name the new app's directory, and a template if not app: new.sh my-app chat"
  template=${2:-app}
  case $template in
    app) named="Cargo.toml nsh.json README.md src/main.rs src/lib.rs" ;;
    chat) named="nsh.json README.md" ;;
    *) die "\"$template\": the templates are app and chat" ;;
  esac
  dir=$1
  name=$(basename "$dir")
  case $name in
    *[!A-Za-z0-9\ _-]*) die "\"$name\": use letters, digits, spaces, - and _ only" ;;
    [A-Za-z]*) ;;
    *) die "\"$name\": start with a letter" ;;
  esac
  slug=$(printf %s "$name" | tr 'A-Z _' 'a-z--')
  if [ -e "$dir" ] && [ -n "$(ls -A "$dir" 2>/dev/null || echo file)" ]; then
    die "$dir is there already and not empty"
  fi

  mkdir -p "$dir"
  if [ -n "${NSH_SHADCN_TEMPLATE:-}" ]; then
    (cd "$NSH_SHADCN_TEMPLATE" && tar cf - --exclude ./target --exclude ./.nsh .) | tar xf - -C "$dir"
  else
    archive=$(mktemp)
    trap 'rm -f "$archive"' EXIT
    curl -fsSL https://codeload.github.com/caoxing9/nsh-shadcn/tar.gz/refs/heads/main -o "$archive" ||
      die "could not download the template from GitHub"
    root=$(tar tzf "$archive" | sed -n '1s|/.*||p')
    tar xzf "$archive" -C "$dir" --strip-components 3 "$root/templates/$template"
  fi

  id=$(printf %s "$slug" | tr -d -- -)
  for file in $named; do
    sed -e "s/com\.example\.myapp/com.example.$id/g" -e "s/my-app/$slug/g" -e "s/My App/$name/g" \
      "$dir/$file" >"$dir/$file.new"
    mv "$dir/$file.new" "$dir/$file"
  done

  echo "Created $dir"
  command -v cargo >/dev/null 2>&1 || echo "Install Rust first: https://rustup.rs"
  command -v nsh >/dev/null 2>&1 || echo "Install NSH first: https://nsh.dev/docs/installation"
  echo "Run it:  cd \"$dir\" && nsh run"
}

main "$@"
