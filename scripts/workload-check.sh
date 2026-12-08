#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root="$(mktemp -d "${TMPDIR:-/tmp}/ferrovia-workloads.XXXXXXXX")"
trap 'echo "Validation evidence: $root"' EXIT
cargo build --locked --offline
harness="$PWD/target/debug/ferrovia"
printf 'family\tloc\tprofile\tcorrect\n' > "$root/checks.tsv"
for family in integer generic macro; do
  for loc in 100 1000 10000; do
    work="$root/$family-$loc"
    "$harness" generate "$family" "$loc" "$work"
    test "$(wc -l < "$work/src/main.rs")" = "$loc"
    expected="$(awk -F '\t' '$1=="expected"{print $2}' "$work/workload.tsv")"
    input="$(awk -F '\t' '$1=="input"{print $2}' "$work/workload.tsv")"
    test -n "$expected"
    for profile in debug release; do
      echo "Checking $family $loc $profile"
      args=()
      if [[ "$profile" == release ]]; then args+=(--release); fi
      (cd "$work"; cargo build --locked --offline --jobs 2 "${args[@]}" --target-dir "$work/target") >"$work/$profile.log" 2>&1 || { cat "$work/$profile.log"; exit 1; }
      actual="$("$work/target/$profile/fixture" "$input")"
      test "$actual" = "$expected" || { echo "Checksum mismatch: $actual != $expected"; exit 1; }
      printf '%s\t%s\t%s\ttrue\n' "$family" "$loc" "$profile" >> "$root/checks.tsv"
    done
  done
done
test "$(grep -c $'\ttrue$' "$root/checks.tsv")" = 18
cat "$root/checks.tsv"
