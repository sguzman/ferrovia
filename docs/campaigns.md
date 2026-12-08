# Campaign roadmap

| ID | Scope | Acceptance |
|---|---|---|
| C01 | Harness and baseline | Pinned versions; isolated caches; runnable T01–T05; fixture correctness; reproducible smoke CI; resumable run manifests |
| C02 | Cold scaling | Controlled families at 100, 1k, 10k, 50k, 100k and gated 1M LOC; repeated cold builds, debug and release |
| C03 | Incremental | No-op, leaf edit, dependency edit, large edit; same functional outputs and comparable flags |
| C04 | Shared caches | New checkout, branch switch and cross-project dependency reuse; separate cold/warm stores and hit/miss evidence |
| C05 | Binary size | Raw, stripped and ELF section sizes; comparable debug/strip/LTO policies |
| C06 | Runtime | Correctness-first execution benchmarks, input sets, startup, throughput and memory; perf counters where supported |
| C07 | Linkers | Default, mold and Wild; same backend, inputs and profile; verify actual linker |
| C08 | Real repos | Pinned permissively licensed projects and provenance, lockfiles, build/test status |
| C09 | Resource efficiency | CPU time, peak aggregate memory, disk use and available energy measurements; parallel builds |
| C10 | Recommendations | Publish raw evidence, uncertainty, compatibility caveats and decision matrix; static dashboard |

C01 complete (desktop evidence audited in evidence/c01/); C02 next. C03–C10 pending. The 1M LOC stress tier is gated by runtime/disk feasibility; unsupported is a valid recorded outcome. Real-world corpus selection and external tool compatibility are C01/C08 tasks, not established facts.
