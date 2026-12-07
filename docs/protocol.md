# Experimental protocol v0.1

## Comparability
- Run on a dedicated Linux host where possible; record CPU, RAM, kernel, filesystem, power policy, tool executable versions/hashes, rustc verbose version, target, flags, jobs, profile, source hash and commit. Do not publish identifying host paths.
- Compare Forge native and Forge LLVM to Cargo and MBX using the same supported rustc version. Compare tool defaults separately from matched-flag experiments. Record Forge per-crate fallback; a mixed run is not pure Forge.
- Explicitly distinguish cold target + cold shared store from cold target + warm store; keep registry/dependency downloads and tool provisioning outside timed runs. Never clear a user's real caches.
- Isolate each configuration's target and shared store; confirm isolation empirically before measuring. Prevent inherited wrappers, flags, shims, remote cache credentials and global Cargo configs from contaminating comparisons. Use verified absolute executables.
- Record effective incremental, LTO, panic, strip, codegen-units and linker settings. sccache eligibility depends on incremental/profile; don't quietly disable incremental only on one side in matched tests.
- Sequential interleaved trials, randomized order from a recorded seed, initially 7 repetitions per cell after warmup, report median and spread; record every failure and predeclare outlier handling. Use paired comparisons within host and run block, not cross-machine speedup.
- Validate outputs before accepting time or binary measurements. Numerical workloads may require specified tolerances; integer workloads exact results. Check actual executable path and never accept stale binaries.

## Workload families
Generated integer/numerical, generic/trait-heavy, macro-heavy, dependency-heavy, workspace-heavy, systems/concurrency and pinned real-world applications. Report actual LOC and workload shape, not just requested size. Avoid dead-code elimination through runtime inputs and observable checksums.

## Evidence
Raw logs plus manifest, individual measurements, exit statuses, fallback/cache metadata and correctness checks. Wall-clock timing excludes setup, generation and output checks; runtime timing separate. GNU time peak RSS is not aggregate process-tree memory; distinguish metrics explicitly. Energy/perf counters optional and unsupported must not become zero. Record disk logical and allocated bytes separately, avoid double-counting reflinks.

Bootstrap smoke uses a new local directory and a fresh target, not validated shared-cache isolation, and has one sample per scenario. No performance inference permitted. CI hardware is for correctness, not authoritative benchmarking.

Upstream references: https://github.com/0xtlt/forge and https://github.com/jdx/mr-boxington ; pin exact release/commit and validate CLI semantics before production runs.
