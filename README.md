# atto-toolchain.rs

Rust component for Atto compiler/runtime selection. The existing [launcher catalog](https://github.com/atto-lang/atto-cli/blob/main/crates/oreslang-cli/src/components.rs) remains the sole current release admission authority. The [CLI spec](https://github.com/atto-lang/atto-cli-spec.md) owns command contracts.

## Advisory candidate

```sh
printf 'build\twasm-compiler\nwasm-compiler\t-\n' | cargo run --locked -- plan build
cargo test --locked
```

`atto-toolchain plan COMPONENT...` reads a bounded, newline-terminated TSV from stdin: component ID, tab, backend dependency ID or dash. Output begins with `advisory-only` and contains the sorted minimal dependency set. No version resolution, authenticating catalog, fetching, installation, cache mutation, or backend execution. Unknown IDs, duplicate inventory rows, missing required backend dependencies, illegal dependency roles and malformed input fail before a plan is printed (exit 2). Repeated requests are idempotent. Build and run require a backend; index may have one; backend IDs have no outgoing dependency. Scope follows the inspected launcher's current restricted catalog, not a general resolver. Current `atto toolchain list/install/import` continue to operate in the launcher, not this candidate.

## Formal and qualification scope

The closure is the union of requested IDs and their direct dependencies, because every dependency is a backend leaf. It contains the requests and is closed; every other closed superset must contain these dependencies, hence it is uniquely minimal. Independent finite model: 12 dependency graphs x 31 nonempty request sets = 372 worlds; 1,116 assertions passed (minimality, closure, idempotence). Rust tests compare the production candidate against an exhaustive subset oracle; actual Rust execution pending. Cargo lock is a minimal dependency-free candidate, not a receipt of Cargo execution.

Before extraction: reuse the canonical validated catalog, pin exact versions/target/size/digests, qualify backend compatibility via real guest operations, preserve offline and warm-cache behavior, and share the installer transaction implementation with atto-install.rs. Zed remains the package dependency authority; no second resolver or independent trust root. No release registration pending qualification.
