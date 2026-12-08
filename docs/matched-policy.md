# Matched dev policy v1

This validation policy fixes Cargo jobs to 2, incremental off, optimization 0, debug 2, LTO false, codegen units 16, panic unwind and strip none. Forge frontend and codegen threads are set to 1; Forge-specific LTO is disabled. This constrains requested settings, not actual aggregate CPU concurrency. The drivers may still differ in compiler internals and cache daemons. No claim of equal CPU utilization.

T04 and T05 retain separate stores. The shell diagnostic continues to validate the native plugin and LLVM control independently. Rust smoke now refuses Forge warnings pending review, rather than accepting a possibly mixed-backend row. This conservative rule may reject harmless warnings; inspect logs before relaxing it. Effective settings must be checked from CI logs and backend evidence before C02. Default-policy and release-profile comparisons remain distinct future experiments.
