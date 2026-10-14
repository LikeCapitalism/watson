#!/usr/bin/env bash
set -euo pipefail

if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo not found. Install Rust first: https://rustup.rs" >&2
  exit 1
fi

if ! command -v git >/dev/null 2>&1; then
  echo "git not found. Install git first." >&2
  exit 1
fi

repo_url="${WATSON_REPO_URL:-https://codeberg.org/LikeCapitalism/watson.git}"
work_dir="$(mktemp -d)"
trap 'rm -rf "$work_dir"' EXIT

git clone --depth 1 "$repo_url" "$work_dir"
cd "$work_dir"
cargo build --release

bin_dir="${WATSON_INSTALL_DIR:-$HOME/.local/bin}"
mkdir -p "$bin_dir"
cp target/release/watson "$bin_dir/watson"

echo "Installed watson to $bin_dir/watson"

case ":$PATH:" in
  *":$bin_dir:"*) ;;
  *)
    echo "$bin_dir is not on your PATH. Add this to your shell profile:"
    echo "  export PATH=\"$bin_dir:\$PATH\""
    ;;
esac
