#!/usr/bin/env bash
set -euo pipefail
source toolchains/releases.env
export FERROVIA_TIME="$(type -P time)"
tools="$RUNNER_TEMP/ferrovia-tools"
cargo build --locked --offline
harness="$PWD/target/debug/ferrovia"
for profile in debug release; do
  root="$RUNNER_TEMP/c02-$profile"
  args=(cold "$tools" "$root" "$(rustup which --toolchain "$RUST_VERSION" cargo)" "$(rustup which --toolchain "$RUST_VERSION" rustc)" "$(find "$tools/mbx" -type f -name mbx -print -quit)" "$(command -v sccache)" "${RUSTUP_HOME:-$HOME/.rustup}" integer 100 "$profile")
  if FERROVIA_BLOCKS=2 FERROVIA_PAUSE_AFTER=2 "$harness" "${args[@]}"; then exit 1; fi
  test "$(grep -c ',true$' "$root/measurements.csv")" = 2
  find "$root" -name rows.csv -exec sha256sum {} + > "$root/completed.sha"
  FERROVIA_BLOCKS=2 FERROVIA_RESUME=1 "$harness" "${args[@]}"
  sha256sum -c "$root/completed.sha"
  test "$(cat "$root/status")" = passed
  test "$(grep -c ',true$' "$root/measurements.csv")" = 10
  for tool in T01 T02 T03 T04 T05; do
    test "$(grep -c ",$tool,cold," "$root/measurements.csv")" = 2
  done
  echo "Profile: $profile"
  grep -E 'Running|forge:.*(thread|LLVM|backend)' "$root"/block-000/T0{1,4,5}/cold.stderr || true
done
