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

## Advisory dependency-plan extension (stacked)

`atto-toolchain plan COMPONENT...` accepts a bounded TSV of component/dependency pairs on stdin. Each row is ID, tab, dependency ID or dash; build/run require a backend, index may use one; all other rows are dependency leaves. The command rejects duplicate requests, validates the entire inventory and prints the sorted minimal closure with an advisory-only header. The reusable closure treats duplicate requests idempotently as sets; the CLI uses the foundation selection contract to reject duplicate user input. There is no authentication, release selection, download or installation.

The initial source inventory is shared with the foundation; no second component table. Formal bounded model: 12 graphs x 31 nonempty request sets = 372 worlds, 1,116 independent reference assertions; Rust subset oracle added but not executed. The plan is uniquely minimal because dependencies are backend leaves. Qualification still requires exact native tests and an authenticated shared catalog integration. See [installer #1](https://github.com/atto-lang/atto-install.rs/pull/1).

The bounded dependency-closure oracle now covers 36 valid dependency graphs and all 127 nonempty request subsets over seven identities (4,572 worlds); all candidate subsets are checked for minimality. It distinguishes compiler, wasm-compiler and runtime even if executable names overlap. Independent debug is included. This is a host-side advisory closure contract, not installer qualification.
