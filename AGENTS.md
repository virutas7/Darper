# AGENTS.md: notes for AI coding agents (and humans) working on Darper

Darper is a merge of Darner and LarpCity (see `README.md` and `MERGE.md`). It is published as-is and
probably unmaintained, so work happens in forks. Keep changes focused and verified.

## Hard invariants
- **PSO blob scoping** (`crates/darper-gpu/src/pipeline/blobs.rs`): never weaken the per-adapter,
  per-driver and per-PIX scoping;
  `legacy_windows_blobs_are_ignored_and_incomplete_identity_reuses_only_memory` must pass.
- **Platform gating:** AMD-only and Wine-only workarounds behind `is_amd()` / `on_wine()`.
- **No binaries or copyrighted assets:** never commit `.exe`, `.dll`, `.pdb`, `.zip`, game files,
  dumps, proprietary SDKs or links to pirated copies.
- **Shader translations:** a new `crates/darper-shader/src/` module (outside `emit/by_hash/*.rs` and
  `emit/sites/table.rs`) must be registered in `darper_shader::sources()`.
- **Switches:** read every on/off `DARPER_*` switch through `darper_core::switch::on` and document it
  in `docs/environment-variables.md`.
- **Locales:** `locales/*.json` valid UTF-8 JSON. **Linux scripts:** pure LF, `bash -n` clean.

## Working rules
- Run `cargo test --workspace` before and after a change; add a regression test for every fix.
- Do not run `cargo fmt --all` blindly: it rewrites unrelated files. Format only what you touched.
- Prefer shared helpers over copies: when two places parse or decide the same thing, make one helper.
- Performance work needs before/after numbers from the same machine.
- Only claim the verification you actually ran (unit tests or in-game, and on which GPU/driver/OS).

Activity guides: [docs/agents/coding.md](docs/agents/coding.md),
[docs/agents/testing.md](docs/agents/testing.md), [docs/agents/reviewing.md](docs/agents/reviewing.md).
