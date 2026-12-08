#!/usr/bin/env bash
set -Eeuo pipefail
trap 'echo "ERROR: line $LINENO: $BASH_COMMAND" >&2' ERR
echo "[1/5] Checking desktop prerequisites"
cd "$(dirname "$0")/.."
test "$(uname -m)" = x86_64 || { echo "ERROR: x86_64 required" >&2; exit 1; }
test "$(id -u)" != 0 || { echo "ERROR: do not run as root" >&2; exit 1; }
test -z "$(git status --porcelain --untracked-files=no)" || { echo "Tracked checkout must be clean" >&2; exit 1; }
missing=0
for tool in rustup cargo curl sha256sum sccache cc git; do
  if command -v "$tool" >/dev/null; then echo "  OK: $tool"; else echo "  MISSING: $tool" >&2; missing=1; fi
done
if (( missing )); then exit 1; fi
test -x /usr/bin/time || { echo "ERROR: GNU time required at /usr/bin/time" >&2; exit 1; }
# Do not touch the default rustup home, Cargo cache, or existing Forge setup.
root="$(realpath -m "$HOME/.cache/ferrovia/qa-$(date -u +%Y%m%dT%H%M%SZ)-$$")"
mkdir -p "$(dirname "$root")"
mkdir "$root"
echo "QA directory: $root"
trap 'echo "ERROR: line $LINENO: $BASH_COMMAND; evidence retained at $root" >&2' ERR
# Unix sockets have a short kernel path limit; fail before provisioning.
if (( ${#root} + 36 >= 108 )); then echo "QA directory path too long for private sccache socket" >&2; exit 1; fi
export RUSTUP_HOME="$root/rustup" CARGO_HOME="$root/cargo"
export FORGE_HOME="$root/tools/forge"
unset RUSTC RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_TARGET CARGO_TARGET_DIR
export RUSTUP_TOOLCHAIN=1.100.1
export FERROVIA_LOCAL_QA=1 FERROVIA_BLOCKS=1 FERROVIA_SEED=42
export FERROVIA_COMMIT="$(git rev-parse HEAD)"
unset FERROVIA_RESUME FERROVIA_PAUSE_AFTER
# Private toolchain setup uses the same pinned release probe as CI.
echo "[2/5] Provisioning pinned tools (downloads required)"
bash scripts/provision-probe.sh "$root/tools" 2>&1 | tee "$root/provision.log"
source toolchains/releases.env
echo "[3/5] Compiling benchmark harness"
"$(rustup which --toolchain "$RUST_VERSION" cargo)" build --locked --offline --target-dir "$root/harness"
mbx="$(find "$root/tools/mbx" -type f -name mbx -print -quit)"
echo "[4/5] Executing 20 validation builds"
"$root/harness/debug/ferrovia" adapter-smoke "$root/tools" "$root/run" \
  "$(rustup which --toolchain "$RUST_VERSION" cargo)" "$(rustup which --toolchain "$RUST_VERSION" rustc)" \
  "$mbx" "$(command -v sccache)" "$RUSTUP_HOME"
test "$(grep -c ',true$' "$root/run/measurements.csv")" = 20
echo "[5/5] Packaging evidence"
bundle="$root/qa-evidence.tar.gz"
# Only evidence, no source trees, binaries, toolchains or caches.
(
  cd "$root"
  find run -type f \( -name "*.stdout" -o -name "*.stderr" -o -name "*.exit" -o -name "*.tsv" -o -name "*.csv" -o -name status \) ! -path "*/target/*" ! -path "*/fresh-target/*" ! -path "*/forge/*" ! -path "*/cache/*" ! -path "*/cargo/*" ! -path "*/home/*" -print0 | tar --null -T - -czf "$bundle"
)
echo "QA passed: $root/run"
echo "Evidence bundle: $bundle"
