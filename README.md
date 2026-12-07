# Ferrovia

Independent Rust compiler, build-system, linker and cache benchmarks. The central question: does Forge provide meaningful savings over Cargo and MBX on everyday Linux development and release workloads?

No performance claims yet. See [state](STATE.md), [campaigns](docs/campaigns.md), [protocol](docs/protocol.md), and [toolchain matrix](toolchains/matrix.tsv).

## Bootstrap smoke test

Requires Linux, Cargo and Rust (edition 2021), plus GNU time for future resource measurements. The harness itself has no external Rust dependencies.

```sh
cargo test --locked
cargo run --locked -- smoke results/local/run-001
```

The second command creates a new run directory (must not already exist), generates a deterministic dependency-free fixture, runs cold-target, no-change and edit builds with Cargo, checks output against an independent calculation and saves logs, versions, binary sizes and wall-clock durations. These are validation measurements, **not publishable benchmarks**. Never delete your own compiler caches to run Ferrovia.

Optional: `nix develop` supplies the baseline tooling. The nixpkgs baseline is pinned in flake.lock; compatibility with Forge and MBX remains to be tested. Forge and MBX are deliberately not installed automatically.

## Results policy

Raw runs are immutable evidence; only reviewed, reproducible runs enter published summaries. Report unsupported configurations and failures rather than silently substituting another backend. Compare same compiler versions, flags, profiles and workloads; record fallback behavior. See [protocol](docs/protocol.md).
