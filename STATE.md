# Project state

Updated 2026-12-07. Approved scope: C01–C10 in docs/campaigns.md. Main branch is the source of truth; no published measurements.

## Bootstrap
- Campaign roadmap, protocol, proposed tool matrix, dependency-free Rust smoke harness, Nix development shell and CI workflow authored.
- Verification: bootstrap commit 5ea12088afc2fe6fdebd9ef776e584b4d7f7f91d passed [CI run 47856159900](https://github.com/sguzman/ferrovia/actions/runs/47856159900): unit tests, three correctness-checked builds, existing-run rejection and artifact upload all succeeded.
- Nix shell passed [run 47857271358](https://github.com/sguzman/ferrovia/actions/runs/47857271358); generated lock committed from actual job output. Rust 1.91.1, Cargo 1.91.0, sccache 0.12.0, mold 2.40.4. Locked-checkout CI pending; external Forge/MBX versions and compatibility remain unverified.
- Smoke timings are validation only; no conclusions about Forge or MBX.

## Next (C01, in order)
1. Verify locked-checkout Nix CI after committing generated lock. Local agent runtime has no Nix executable.
2. Pin Forge release, compatible rustc, MBX and sccache versions; record installation/checksums and actual invocation. Confirm Linux backend and cache directories.
3. Add isolated adapter environments, effective backend/fallback capture, job limits, dependency prefetched/offline tests, and explicit profile policy. Validate T01–T05 on a small multi-crate fixture; verify executable outputs.
4. Add seeded balanced scheduling, repetitions, resource collection, and resumable manifests with immutable run IDs. Test interruption/restart. Batch target-host QA after smoke tests are green.

Do not start C02 until C01 acceptance is satisfied. Continue means execute the next unfinished item. Do not fabricate results or repeatedly rebuild the harness/dependencies unless changes require it. Keep evidence in the repo and update this file after each verified milestone.
