#!/usr/bin/env bash
set -euo pipefail

# Links a downloaded ruspring toolchain with rustup.
#
# Download a `ruspring-toolchain-<rust>-<platform>.tar.gz` asset from the
# ruspring-framework releases, then run:
#
#   ./link_toolchain.sh ruspring-toolchain-1.100.0-aarch64-apple-darwin.tar.gz
#
# Usage: ./link_toolchain.sh [tar] [name]
#
# Variables:
#   RUSPRING_TOOLCHAIN_DIR  installation directory
#                          (default: ~/.ruspring/toolchain)

root="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

tar_file="${1:-}"
name="${2:-ruspring}"

if [ -z "$tar_file" ] || [ ! -f "$tar_file" ]; then
    echo "usage: $0 [tar] [name]" >&2
    echo "no tar found" >&2
    exit 1
fi

if ! command -v rustup > /dev/null 2>&1; then
    echo "error: rustup is required; install it from https://rustup.rs" >&2
    exit 1
fi

install_dir="${RUSPRING_TOOLCHAIN_DIR:-$HOME/.ruspring/toolchain}"

echo "==> Extracting $tar_file"
# Extract into a fresh directory and only then replace the previous one.
staging="$install_dir.new"
rm -rf "$staging"
mkdir -p "$staging"
tar -xzf "$tar_file" -C "$staging" --strip-components=1
rm -rf "$install_dir"
mv "$staging" "$install_dir"

registry="$install_dir/share/ruspring/registry"
if [ -d "$registry/index/.git" ]; then
    echo "==> Updating internal registry"
    printf '{"dl":"file://%s/{crate}-{version}.crate","api":null}\n' "$registry/crates" \
        > "$registry/index/config.json"
    git -C "$registry/index" add -A
    if ! git -C "$registry/index" diff --cached --quiet; then
        git -C "$registry/index" -c user.email=ruspring@local -c user.name=ruspring \
            commit -qm "registry location"
    fi
fi

if rustup toolchain list | awk '{print $1}' | grep -qx "$name"; then
    echo "==> Replacing existing toolchain '$name'"
    rustup toolchain uninstall "$name"
fi
rustup toolchain link "$name" "$install_dir"

subcommand="$install_dir/share/ruspring/bin/cargo-ruspring"
if [ -f "$subcommand" ]; then
    cargo_bin="${CARGO_HOME:-$HOME/.cargo}/bin"
    mkdir -p "$cargo_bin"
    ln -sfn "$subcommand" "$cargo_bin/cargo-ruspring"
    echo "==> cargo ruspring installed"
fi

echo "==> Toolchain '$name' linked -> $install_dir"
cat <<EOF

    In the consuming project:

        cargo ruspring init .

    Do not declare ruspring in Cargo.toml.

    src/main.rs
        #[cfg(rust_analyzer)]
        extern crate ruspring_dev as ruspring;
        #[cfg(not(rust_analyzer))]
        extern crate ruspring;

    Also avoid depending on crates ruspring already exposes (serde, axum,
    tokio...): the app would compile a second copy and its types would not
    unify with the sysroot ones. Use the re-exports instead, e.g.:

        use ruspring::web::serde::Serialize;

        #[derive(Serialize)]
        #[serde(crate = "ruspring::web::serde")]
        struct User { /* ... */ }
EOF
