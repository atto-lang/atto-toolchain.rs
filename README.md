# atto-toolchain.rs

Rust-only toolchain inventory and future management component. The launcher remains [atto-cli](https://github.com/atto-lang/atto-cli); [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md) governs the contracts. Reuse the shared core rather than create a competing resolver.

## Implemented scaffold

```sh
cargo test --locked --workspace
cargo run --locked -p atto-toolchain -- components
```

The components command displays source-observed IDs and executable names, not installed versions or release availability. The existing launcher owns toolchain list/install/import until catalog and cache extraction is qualified.

The inventory is a snapshot of the public launcher Component enum at commit d0b687afb793dad0aebe69ed79eddb0df5551f3f, not an independent source of release authority. Future extraction must consume a reviewed exact-version catalog and preserve existing artifact verification and offline semantics. Toolchain owns inventory, compiler/runtime selection and pinned dependency inspection; installation belongs to atto-install.rs. Help, version and preview exit 0; unsupported/invalid requests exit 2. No Python, network, subprocess execution, cache writes or MCP registration.

CLI source is at cli/src/main.rs, its Cargo manifest at cli/Cargo.toml and reusable logic in src/lib.rs. Other interfaces are reserved. Private repository metadata uses UNLICENSED pending an explicit license decision. No release or launcher routing change is implied.

Follow [organization governance](https://github.com/atto-lang/.github/blob/main/AGENTS.md).

The thirteen recognized managed identities now include debug, format and replay. Env/venv/develop are local launcher routes, not managed catalog IDs. The snapshot remains advisory until shared-core dependency extraction is qualified.
