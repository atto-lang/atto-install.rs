# atto-install.rs

Rust-only component installation planning and future provisioning component. The launcher remains [atto-cli](https://github.com/atto-lang/atto-cli); [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md) governs the contracts. Reuse the shared core rather than create a competing resolver.

## Implemented scaffold

```sh
cargo test --locked --workspace
cargo run --locked -p atto-install -- --plan index build
```

The --plan command validates an ordered selection of known component IDs; it neither resolves release versions nor downloads or installs anything. A non-preview invocation fails with exit 2. The existing launcher's toolchain install command remains operational for qualified catalogs.

The inventory is a snapshot of the public launcher Component enum at commit d0b687afb793dad0aebe69ed79eddb0df5551f3f, not an independent source of release authority. Future extraction must consume a reviewed exact-version catalog and preserve existing artifact verification and offline semantics. Installation owns verified acquisition and explicit provisioning. Homebrew, curl/GitHub Releases and Zed distribution must use approved versioned artifacts. No Homebrew tap, curl URL, automatic install or publish route is implemented by this scaffold. Help, version and preview exit 0; unsupported/invalid requests exit 2. No Python, network, subprocess execution, cache writes or MCP registration.

CLI source is at cli/src/main.rs, its Cargo manifest at cli/Cargo.toml and reusable logic in src/lib.rs. Other interfaces are reserved. Private repository metadata uses UNLICENSED pending an explicit license decision. No release or launcher routing change is implied.

Follow [organization governance](https://github.com/atto-lang/.github/blob/main/AGENTS.md).

## Extraction and installation contract

The production implementation currently lives in [atto-cli components.rs](https://github.com/atto-lang/atto-cli/blob/main/crates/oreslang-cli/src/components.rs), not this preview. Preserve the launcher as the trust anchor for the exact version and host-target catalog until a separately qualified shared implementation exists. Do not add a second resolver. Toolchain selection belongs to [atto-toolchain.rs #1](https://github.com/atto-lang/atto-toolchain.rs/pull/1) and the advisory dependency closure in [#2](https://github.com/atto-lang/atto-toolchain.rs/pull/2); neither is an authenticated catalog.

Proposed acceptance gates for extraction:

| Operation | Acceptance requirement |
| --- | --- |
| plan | Preview exact approved component identities and dependencies without network or cache mutation; label unavailable/unqualified explicitly |
| acquire | Approved release source, exact target/version, pinned archive byte length and digest; no fallback on mismatch |
| stage | Existing bounded archive entrypoint admission, verify executable length and digest; staging is not published |
| publish | Same destination locking and atomic publication semantics as the launcher; preserve valid cached entry on failed staging |
| reuse | Recheck cached bytes before launch; offline mode must refuse missing/invalid entries without network |
| import | Same admission path for an explicitly supplied archive; no bypass of release catalog |
| distribution | Qualify actual release artifacts per platform via approved Zed/GitHub release channels before adding Homebrew/curl instructions |

Do not interpret an advisory preview, a structurally valid manifest, or a successful download as installation success. Current preview-only CLI remains `atto-install --plan COMPONENT...`; no new live install flags or routes are introduced. The existing `atto toolchain list/install/import` owns real operations. Independent Rust extraction and actual public-release qualification remain pending.

Regression obligations: exact direct/launcher behavior, empty and warm cache, failed acquisition, interrupted staging, corrupted artifact, mismatched target/version, repeated/concurrent acquisition, offline missing dependency, output on stderr versus stdout, and compatibility with the old release catalog. Tests must verify actual filesystem effects in isolated fixtures, not only simulate the intended sequence.

The thirteen recognized managed identities now include debug, format and replay. Env/venv/develop are local launcher routes, not managed catalog IDs. The snapshot remains advisory until shared-core dependency extraction is qualified.
