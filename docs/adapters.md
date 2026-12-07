# Adapter validation contract

Evidence: [external toolchain probe 47858826464](https://github.com/sguzman/ferrovia/actions/runs/47858826464) verified both archive digests, Rust/Cargo 1.100.1, MBX 2.0.1 and Forge native Linux plugin compatibility (doctor passes). This is provisioning evidence, not a build benchmark.

Version-specific references:
- [Forge CLI v0.1.6](https://github.com/0xtlt/forge/blob/v0.1.6/docs/cli.md)
- [MBX configuration v2.0.1](https://github.com/jdx/mr-boxington/blob/v2.0.1/docs/configuration.md)

T01 cargo build; T02 cargo build with RUSTC_WRAPPER=sccache; T03 mbx build; T04 forge build; T05 forge build --llvm. All use Rust 1.100.1, --locked --offline --jobs N --target-dir PATH. For the first adapter smoke, run each in a separate empty home, Cargo home, target, and cache. RUSTUP_HOME points to the shared read-only provisioned toolchains. Use absolute tool paths; clean environment allowlist. For Forge use FORGE_HOME (separate per adapter), FORGE_STORE and FORGE_OFFLINE=1; assert forge store path. FORGE_VERBOSE=1 and cargo -vv record effective behavior. For MBX use MBX_CACHE_DIR and assert mbx cache dir. For sccache use SCCACHE_DIR and distinct SCCACHE_SERVER_PORT; stop only the dedicated server. No real-user caches or remote credentials.

Matched experiments will explicitly constrain Forge frontend threads, codegen threads, power, LTO, incremental and linker policy. Forge LLVM still uses Forge's store and parallel frontend, so it is not equivalent to Cargo+sccache. Default-policy experiments remain separate. For native Forge, inspect per-crate fallback warnings and actual compiler flags; doctor success alone does not prove native compilation. Capture cache hits and paths. No fallback classification based solely on exit status.
