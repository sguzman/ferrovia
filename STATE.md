# Project state

Updated 2026-12-07. Approved scope: C01–C10 in docs/campaigns.md. Main branch is the source of truth; no published measurements.

## Bootstrap
- Campaign roadmap, protocol, proposed tool matrix, dependency-free Rust smoke harness, Nix development shell and CI workflow authored.
- Verification: inspect GitHub Actions for the bootstrap commit; do not treat pending or missing CI as passing.
- Nix input is not locked yet; external tools and toolchain versions are not pinned. No alternative adapter has been executed.
- Smoke timings are validation only; no conclusions about Forge or MBX.

## Next (C01, in order)
1. Verify smoke CI and fix any failures. Generate and commit Nix lockfile using a real Nix environment; validate shell.
2. Pin Forge release, compatible rustc, MBX and sccache versions; record installation/checksums and actual invocation. Confirm Linux backend and cache directories.
3. Add isolated adapter environments, effective backend/fallback capture, job limits, dependency prefetched/offline tests, and explicit profile policy. Validate T01–T05 on a small multi-crate fixture; verify executable outputs.
4. Add seeded balanced scheduling, repetitions, resource collection, and resumable manifests with immutable run IDs. Test interruption/restart. Batch target-host QA after smoke tests are green.

Do not start C02 until C01 acceptance is satisfied. Continue means execute the next unfinished item. Do not fabricate results or repeatedly rebuild the harness/dependencies unless changes require it. Keep evidence in the repo and update this file after each verified milestone.
