# How Darper's merge was resolved

Three-way merge of Darner `2d530f88` (ours) and LarpCity `d0508671` (theirs) on their common ancestor,
LarpCity `0fb659f67`, after a mechanical rename of all three trees to `darper`. 45 files conflicted;
everything else merged on its own.

| File | Resolution |
|---|---|
| `darper-shader/src/emit/lower.rs` | LarpCity's lowering (FMax/FMin and legacy-multiply fast paths, bounded heap handles); Darner's `early_depth_on` and PostFX strips kept around it. |
| `darper-gpu/src/frame.rs` | LarpCity's locked clock with the cap at any rate (#3556) + Darner's sleep-then-spin wait (1.5 ms spin margin). `set_rate_cap` (Darner) now calls `set_cap`. |
| `darper-gpu/src/host.rs` | Darner's `DARPER_PACE` refresh pacing presented through LarpCity's graphics-queue lock (`present_swap_chain_with`); Darner's per-reader card clock counters with LarpCity's line; Darner's ReBAR pool read before LarpCity's in-place read. |
| `darper-gpu/src/overlay.rs` | LarpCity's reusable upload slots; Darner's "draw the last picture again when there is no upload memory" fallback (the slot is taken only once one is had). |
| `darper-gpu/src/overlay/perf.rs` | Both: Darner's per-phase rows and LarpCity's physical RAM row. |
| `darper-gpu/src/planes.rs` | Both root constants: Darner's gray shadow lift and LarpCity's interface `bar_u_scale` (5 constants). |
| `darper-gpu/src/hdr.rs` | LarpCity (HDR rows asked from the settings, live paper white). |
| `darper-gpu/src/shadow.rs`, `watch.rs`, `slfg.rs` | LarpCity's `insert_entry` with Darner's `allow_uav`; ReBAR pools are never write-watched; `env_path` for `DARPER_DLSS_PATH`. |
| `darper-hle/src/modules/gameinput/mouse.rs` | Darner's input design (Darper key layout, look keys, LMB melee, menu wheel) + LarpCity's sticky clicks (`polled_mouse_buttons`), separate wheel notches (`wheel_press`), radial wheel panels, Tab+Q in vehicles, live keyboard driving. LarpCity's `right_stick_*` keys are aliases of Darner's `look_*`. |
| `darper-hle/src/settings*.rs` | Darner's F1 menu, with LarpCity's Recommend review, env/CLI-fixed rows, title-side HDR/FOV/effects/weather rows placed in Darner's tabs. |
| `apps/darper/src/*.rs` | Both command sets (`preload`, `clear-shaders`, `get-dlss`, `get-fsr` and `startup-report`), both title patches (Darner's picture patches, LarpCity's weather fix), LarpCity's `title_dir` and native ultrawide outputs. |
| `locales/*.json` | Key-by-key three-way merge (1137 messages). |
| docs, README, AGENTS | Darner's text; README and NOTICE rewritten for Darper. |

Tests: `cargo test --workspace` passes; three LarpCity input tests that assert LarpCity's own presets
(where Darper keeps Darner's) are marked `#[ignore]` with the reason.
