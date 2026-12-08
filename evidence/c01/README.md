# C01 target-host smoke acceptance — 2026-12-08

Validation only; not performance rankings. Source: user-uploaded qa-evidence.tar.gz, SHA-256 9b96318ca37e3b45aa73fae9597311bf85c381118467c0340ed02f2705b3a7de. Original remains with user; public repository retains path-free measurement CSV and audit summary, not raw logs or boot identifier.

Run commit 75e1f1749d6e811d002812873e02334b06e13975; schema 3; policy matched-dev-v1; 2 jobs; seed 42; 1 block; order T02 T03 T01 T05 T04. Linux 6.18.60-1-lts x86_64; Rust 1.100.1, LLVM 23.1.5, Forge 0.1.6, MBX 2.0.1, sccache 0.12.0; GNU time 1.9.

Audit opened archive directly. Verified 20 unique tool/scenario rows, all five cell status files passed, aggregate CSV exactly matched per-cell rows, 20 successful build and executable check exit codes, expected output 38 (cold/warm) or 39 (edit/fresh), raw resource rows numerically matched CSV, plan and provenance present. Forge native and LLVM logs show one frontend thread, two cold compiled units and two fresh-target store hits with zero compiled. LLVM logs explicitly select --llvm. sccache reported 1 hit, 2 misses, zero cache errors, 15 non-cacheable calls. Native IR proof from earlier CI, not rerun on desktop.

C01 acceptance satisfied: pinned versions, isolated caches, runnable T01–T05, fixture correctness, reproducible smoke CI and graceful resumable manifests. CI 48140256854 validates exact Nix QA launcher and 100 repeated checks; 48112437215 validates resume and preserved hashes. Abrupt kill recovery unverified and stale lock requires process inspection. GNU time excludes separate daemons; RSS is not aggregate memory. Single tiny workload and one block do not establish speed rankings. No additional target QA required for C01.

Next C02: implement deterministic workload families and LOC accounting; verify debug/release, repeated cold builds with fresh caches, then batch target QA. Keep Nix as dependency provider; no global installs. Gate 1M LOC on feasibility.
