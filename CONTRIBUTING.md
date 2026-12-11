# Contributing to (and forking) Darper

> **Darper is most likely not going to be updated again.** Pull requests and issues may never be
> reviewed. The recommended way to build on this work is to **fork the repository** and carry on
> there; you do not need anyone's permission. If a fork of yours becomes an active one, feel free to
> mention it in an issue so others can find it.

The rest of this file is practical advice for working on the code, in a fork or in a PR.

## Before you change anything

```powershell
cargo test --workspace
cargo check --workspace --features diagnostics
cargo build --release -p darper
```

All three pass on a clean checkout (Windows x64, the MSVC toolchain pinned in `rust-toolchain.toml`).

## Rules of thumb that keep the code healthy

1. **Small, focused changes.** One fix or feature per commit or PR keeps `git bisect` useful.
2. **Platform gating.** AMD-only or Wine/Proton-only workarounds go behind `is_amd()` / `on_wine()`;
   never make Windows NVIDIA worse to help another platform.
3. **Switches.** Read every new `DARPER_*` switch through `darper_core::switch` and document it in
   `docs/environment-variables.md` (a test checks that every documented switch is read somewhere).
4. **Shader translations.** Changes in `crates/darper-shader/`, `shaders/` or
   `crates/darper-gpu/src/shader_cache.rs` change translations. A new module in `darper-shader`
   must be registered in `darper_shader::sources()` so stale cached translations are not reused.
5. **Pipeline blob scoping.** Windows PSO blobs stay scoped by adapter, driver and PIX mode
   (`legacy_windows_blobs_are_ignored_and_incomplete_identity_reuses_only_memory` must pass).
6. **Tests.** A bug fix comes with a unit test for its edge case. Assert on typed values, not on log
   text, and never on timing.
7. **Performance claims need numbers.** Same machine, before and after, medians: FPS and frame-time
   p99, or `darper translate --jobs 8 <game dir>` wall time and DXIL size for shader work.
8. **Locales.** `locales/*.json` stays valid UTF-8 JSON, and every English key exists in every locale.
9. **Line endings.** Files under `linux/` are pure LF and pass `bash -n`.
10. **No binaries, no game data.** Never commit `.exe`, `.dll`, `.pdb`, archives, game files, keys,
    dumps or links to pirated copies. Contributions are licensed GPL-3.0-or-later.

More detailed notes inherited from LarpCity: [docs/agents/coding.md](docs/agents/coding.md),
[docs/agents/testing.md](docs/agents/testing.md) and [docs/agents/reviewing.md](docs/agents/reviewing.md).
