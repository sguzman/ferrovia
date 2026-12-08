#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
test "$(uname -m)" = x86_64
test "$(id -u)" != 0
test -z "$(git status --porcelain --untracked-files=no)" || { echo "Tracked checkout must be clean" >&2; exit 1; }
for tool in rustup cargo curl sha256sum sccache cc git; do command -v "$tool" >/dev/null; done
test -x /usr/bin/time
# Do not touch the default rustup home, Cargo cache, or existing Forge setup.
root="$(realpath -m "$HOME/.cache/ferrovia/qa-$(date -u +%Y%m%dT%H%M%SZ)-$$")"
mkdir -p "$(dirname "$root")"
mkdir "$root"
export RUSTUP_HOME="$root/rustup" CARGO_HOME="$root/cargo"
export FORGE_HOME="$root/tools/forge"
export FERROVIA_LOCAL_QA=1 FERROVIA_BLOCKS=1 FERROVIA_SEED=42
export FERROVIA_COMMIT="$(git rev-parse HEAD)"
unset FERROVIA_RESUME FERROVIA_PAUSE_AFTER
# Private toolchain setup uses the same pinned release probe as CI.
bash scripts/provision-probe.sh "$root/tools" >"$root/provision.log" 2>&1
source toolchains/releases.env
cargo +"$RUST_VERSION" build --locked --offline --target-dir "$root/harness"
mbx="$(find "$root/tools/mbx" -type f -name mbx -print -quit)"
"$root/harness/debug/ferrovia" adapter-smoke "$root/tools" "$root/run" \
  "$(rustup which --toolchain "$RUST_VERSION" cargo)" "$(rustup which --toolchain "$RUST_VERSION" rustc)" \
  "$mbx" "$(command -v sccache)" "$RUSTUP_HOME"
test "$(grep -c ',true$' "$root/run/measurements.csv")" = 20
echo "QA passed: $root/run"
