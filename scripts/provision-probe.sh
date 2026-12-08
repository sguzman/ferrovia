#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/../toolchains/releases.env"
root="$(realpath -m "${1:?new provisioning directory required}")"
mkdir "$root"
export FORGE_HOME="$root/forge"
mkdir "$FORGE_HOME" "$root/mbx"
curl --fail --location --silent --show-error "$FORGE_URL" -o "$root/forge.tar.gz"
echo "$FORGE_SHA256  $root/forge.tar.gz" | sha256sum -c -
curl --fail --location --silent --show-error "$MBX_URL" -o "$root/mbx.tar.gz"
echo "$MBX_SHA256  $root/mbx.tar.gz" | sha256sum -c -
tar -xzf "$root/forge.tar.gz" -C "$FORGE_HOME"
tar -xzf "$root/mbx.tar.gz" -C "$root/mbx"
# CI or the private Rustup home supplied by local-qa.sh.
rustup toolchain install "$RUST_VERSION" --profile minimal --component llvm-tools
export RUSTUP_TOOLCHAIN="$RUST_VERSION"
export PATH="$FORGE_HOME/bin:$(dirname "$(rustup which --toolchain "$RUST_VERSION" cargo)"):$PATH"
mbx="$(find "$root/mbx" -type f -name mbx -print -quit)"
test -n "$mbx"
rustc -vV
cargo --version
"$mbx" --version
"$mbx" build --help
forge --forge-version
forge setup
forge doctor
forge build --help
