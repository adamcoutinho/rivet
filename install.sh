#!/bin/sh
# Builds rivet and installs it into $PREFIX/bin (default: ~/.local/bin). Linux and macOS.
set -eu

cd "$(dirname "$0")"
command -v cargo >/dev/null || { echo "error: cargo not found, install Rust from https://rustup.rs" >&2; exit 1; }

bin_dir="${PREFIX:-$HOME/.local}/bin"
cargo build --release --locked
mkdir -p "$bin_dir"
install -m 755 "${CARGO_TARGET_DIR:-target}/release/rivet" "$bin_dir/rivet"
echo "installed $bin_dir/rivet"

case ":$PATH:" in
    *":$bin_dir:"*) ;;
    *) echo "add it to your PATH: export PATH=\"$bin_dir:\$PATH\"" ;;
esac
