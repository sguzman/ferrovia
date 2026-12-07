#!/usr/bin/env bash
# CI-only validation; one sample per driver, no publishable timings.
set -euo pipefail
source "$(dirname "$0")/../toolchains/releases.env"
tools="$(realpath "${1:?provisioned tools}")"
out="$(realpath -m "${2:?new result directory}")"
mkdir "$out"
rustup_home="${RUSTUP_HOME:-$HOME/.rustup}"
cargo="$(rustup which --toolchain "$RUST_VERSION" cargo)"
rustc="$(rustup which --toolchain "$RUST_VERSION" rustc)"
mbx="$(find "$tools/mbx" -type f -name mbx -print -quit)"
forge="$tools/forge/bin/forge"
sccache="$(command -v sccache)"
for id in T01 T02 T03 T04 T05; do
  d="$out/$id"
  mkdir -p "$d"/{home,cargo,cache,fixture/src,fixture/math/src}
  cat > "$d/fixture/Cargo.toml" <<'EOF'
[package]
name = "fixture"
version = "0.1.0"
edition = "2021"
[dependencies]
math = { path = "math" }
[workspace]
EOF
  cat > "$d/fixture/math/Cargo.toml" <<'EOF'
[package]
name = "math"
version = "0.1.0"
edition = "2021"
EOF
  echo '#[inline(never)] pub fn ferrovia_backend_probe(x: u64) -> u64 { x.wrapping_mul(7).wrapping_add(3) }' > "$d/fixture/math/src/lib.rs"
  echo 'fn main() { let x: u64 = std::env::args().nth(1).unwrap().parse().unwrap(); println!("{}", math::ferrovia_backend_probe(x)); }' > "$d/fixture/src/main.rs"
  (
    cd "$d/fixture"
    base=(env -i "HOME=$d/home" "XDG_CACHE_HOME=$d/cache" "CARGO_HOME=$d/cargo" "RUSTUP_HOME=$rustup_home" "RUSTUP_TOOLCHAIN=$RUST_VERSION" "PATH=$(dirname "$cargo"):/usr/bin:/bin" "RUSTC=$rustc" "CARGO=$cargo" "CARGO_NET_OFFLINE=true" "CARGO_INCREMENTAL=0" "LANG=C.UTF-8")
    "${base[@]}" "$cargo" generate-lockfile --offline
    args=(build --locked --offline --jobs 2 --target-dir "$d/target" -vv)
    case "$id" in
      T01) cmd=("$cargo");;
      T02)
        base+=("RUSTC_WRAPPER=$sccache" "SCCACHE_DIR=$d/cache/sccache" "SCCACHE_SERVER_PORT=45217")
        cmd=("$cargo")
        trap '"${base[@]}" "$sccache" --stop-server || true' EXIT
        "${base[@]}" "$sccache" --start-server
        ;;
      T03)
        base+=("MBX_CACHE_DIR=$d/cache/mbx" "MBX_SHARED_INCREMENTAL=0")
        test "$("${base[@]}" "$mbx" cache dir)" = "$d/cache/mbx/actions"
        cmd=("$mbx");;
      T04|T05)
        cp -a "$tools/forge" "$d/forge"
        base+=("FORGE_HOME=$d/forge" "FORGE_STORE=$d/cache/forge" "FORGE_OFFLINE=1" "FORGE_CARGO=$cargo" "FORGE_RUSTC=$rustc" "FORGE_VERBOSE=1")
        test "$("${base[@]}" "$forge" store path)" = "$d/cache/forge"
        cmd=("$forge")
        if [[ "$id" == T05 ]]; then args+=(--llvm); fi
        ;;
    esac
    "${base[@]}" "$rustc" -vV
    for scenario in cold warm edit; do
      if [[ "$scenario" == edit ]]; then
        echo '#[inline(never)] pub fn ferrovia_backend_probe(x: u64) -> u64 { x.wrapping_mul(7).wrapping_add(4) }' > math/src/lib.rs
      fi
      "${base[@]}" "${cmd[@]}" "${args[@]}" > "$d/$scenario.stdout" 2> "$d/$scenario.stderr"
      expected=38; [[ "$scenario" != edit ]] || expected=39
      test "$("$d/target/debug/fixture" 5)" = "$expected"
      echo "$scenario passed"
    done
    # A fresh target with the same shared store distinguishes cache reuse from Cargo freshness.
    args=(build --locked --offline --jobs 2 --target-dir "$d/fresh-target" -vv)
    if [[ "$id" == T05 ]]; then args+=(--llvm); fi
    "${base[@]}" "${cmd[@]}" "${args[@]}" > "$d/fresh.stdout" 2> "$d/fresh.stderr"
    test "$("$d/fresh-target/debug/fixture" 5)" = 39
    echo "fresh-target passed"
    if [[ "$id" == T02 ]]; then "${base[@]}" "$sccache" --show-stats; fi
    if [[ "$id" == T04 || "$id" == T05 ]]; then
      "${base[@]}" "$forge" store status
      # Diagnostic-only build, bypass cache and use a fresh target. IR dump is
      # backend-specific evidence; never enable it in measured runs.
      diagnostic=(build --locked --offline --jobs 2 --target-dir "$d/diagnostic-target" --no-store)
      if [[ "$id" == T05 ]]; then diagnostic+=(--llvm); fi
      "${base[@]}" FORGE_DUMP_IR=1 FORGE_DUMP_FILTER=ferrovia_backend_probe "$forge" "${diagnostic[@]}" > "$d/backend.stdout" 2> "$d/backend.stderr"
      echo "Compiler backend evidence ($id):"
      test "$("$d/diagnostic-target/debug/fixture" 5)" = 39
      echo "Diagnostic stderr ($id):"
      cat "$d/backend.stderr"
      if [[ "$id" == T04 ]]; then
        grep -Eq "^func @.*ferrovia_backend_probe" "$d/backend.stderr"
      else
        grep -Fq "compiling with LLVM: --llvm" "$d/backend.stderr"
        if grep -Eq "^func @.*ferrovia_backend_probe" "$d/backend.stderr"; then exit 1; fi
      fi
      grep -E -- 'codegen-backend|forge: warning:|FORGE|rustc.*crate-name' "$d/cold.stderr" || true
    fi
  ) > "$d/probe.log" 2>&1
  echo passed > "$d/status"
done
for id in T01 T02 T03 T04 T05; do
  echo "$id $(cat "$out/$id/status")"
  cat "$out/$id/probe.log"
done
test "$(grep -l '^passed$' "$out"/T*/status | wc -l)" -eq 5
