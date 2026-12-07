# Project state

Updated 2026-12-07. Approved scope: C01–C10 in docs/campaigns.md. Main branch is the source of truth; no published measurements.

## Bootstrap
- Campaign roadmap, protocol, proposed tool matrix, dependency-free Rust smoke harness, Nix development shell and CI workflow authored.
- Verification: bootstrap commit 5ea12088afc2fe6fdebd9ef776e584b4d7f7f91d passed [CI run 47856159900](https://github.com/sguzman/ferrovia/actions/runs/47856159900): unit tests, three correctness-checked builds, existing-run rejection and artifact upload all succeeded.
- Nix shell passed [run 47857271358](https://github.com/sguzman/ferrovia/actions/runs/47857271358); generated lock committed from actual job output. Rust 1.91.1, Cargo 1.91.0, sccache 0.12.0, mold 2.40.4. Locked-checkout [CI 47858099802](https://github.com/sguzman/ferrovia/actions/runs/47858099802) passed.
- Smoke timings are validation only; no conclusions about Forge or MBX.

## Next (C01, in order)
1. Complete: locked Nix checkout verified.
2. Active: Forge v0.1.6 and MBX v2.0.1 release URLs and SHA256 pinned in toolchains/releases.env. Forge tagged README specifies Rust 1.100.1, chosen as candidate common compiler (distinct from Nix baseline 1.91.1). [CI probe 47858826464](https://github.com/sguzman/ferrovia/actions/runs/47858826464) passed: checksums, Rust/Cargo 1.100.1, MBX 2.0.1, Forge doctor native plugin match. See docs/adapters.md.
3. Active: CI-only scripts/adapter-smoke.sh exercises T01–T05 on two-crate fixture with isolated homes and explicit caches, cold/warm/edit and output checks. [CI 47859904753](https://github.com/sguzman/ferrovia/actions/runs/47859904753) passed all 15 correctness checks, reported distinct MBX and Forge cache paths and common Rust 1.100.1. sccache reported 0 hits/2 misses (no-change alone does not exercise cache restore). Added fresh-target scenario, cache path assertions and printed Forge backend evidence; [CI 47860757824](https://github.com/sguzman/ferrovia/actions/runs/47860757824) passed 20 builds, exact store paths, sccache 1 hit/2 misses, Forge modes each 2 store reuses. Cargo verbose logs show wrapper only, not underlying backend. Added untimed cache-bypassed diagnostic IR dump with unique function symbol and LLVM control. [CI 47861741593](https://github.com/sguzman/ferrovia/actions/runs/47861741593) confirms native IR for the math probe and explicit LLVM mode without IR. Added regression assertions. Rust adapter command construction and matrix CLI authored; not yet wired into build execution. Verify CI, then implement fixture orchestration and resource capture. Default smoke uses 2 jobs and Forge reports 4 frontend threads; matched thread policy pending. Smoke uses incremental off; matched profile policy still pending. No performance results.
4. Add seeded balanced scheduling, repetitions, resource collection, and resumable manifests with immutable run IDs. Test interruption/restart. Batch target-host QA after smoke tests are green.

Do not start C02 until C01 acceptance is satisfied. Continue means execute the next unfinished item. Do not fabricate results or repeatedly rebuild the harness/dependencies unless changes require it. Keep evidence in the repo and update this file after each verified milestone.
