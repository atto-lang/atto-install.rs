# atto-install.rs

Rust-only component installation planning and future provisioning component. The launcher remains [atto-cli](https://github.com/atto-lang/atto-cli); [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md) governs the contracts. Reuse the shared core rather than create a competing resolver.

## Implemented scaffold

```sh
cargo test --locked --workspace
cargo run --locked -p atto-install -- --plan index build
```

The --plan command validates an ordered selection of known component IDs; it neither resolves release versions nor downloads or installs anything. A non-preview invocation fails with exit 2. The existing launcher's toolchain install command remains operational for qualified catalogs.

The inventory is a snapshot of the public launcher Component enum at commit 838062ed76ca4c7b491f701bb79c7286e77c0ba6, not an independent source of release authority. Future extraction must consume a reviewed exact-version catalog and preserve existing artifact verification and offline semantics. Installation owns verified acquisition and explicit provisioning. Homebrew, curl/GitHub Releases and Zed distribution must use approved versioned artifacts. No Homebrew tap, curl URL, automatic install or publish route is implemented by this scaffold. Help, version and preview exit 0; unsupported/invalid requests exit 2. No Python, network, subprocess execution, cache writes or MCP registration.

CLI source is at cli/src/main.rs, its Cargo manifest at cli/Cargo.toml and reusable logic in src/lib.rs. Other interfaces are reserved. Private repository metadata uses UNLICENSED pending an explicit license decision. No release or launcher routing change is implied.

Follow [organization governance](https://github.com/atto-lang/.github/blob/main/AGENTS.md).
