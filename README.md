# Darper

**A compatibility layer that runs an Xbox Series title natively on Windows, built by merging
[Darner](https://git.gtahub.st/TrustNo1/Darner) and [LarpCity (`larp`)](https://github.com/larpcity/larp)
into one codebase.**

[![CI](https://github.com/virutas7/Darper/actions/workflows/ci.yml/badge.svg)](https://github.com/virutas7/Darper/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
![Platform: Windows x64](https://img.shields.io/badge/platform-Windows%20x64-lightgrey.svg)
![Language: Rust](https://img.shields.io/badge/language-Rust-orange.svg)
![Status: unmaintained](https://img.shields.io/badge/status-unmaintained%20%E2%80%94%20fork%20it!-red.svg)

> 🇪🇸 **[Leer en español](README.es.md)**

---

> [!WARNING]
> **Project status: published as-is, most likely not updated again.**
>
> Darper was a one-off experiment: take the two most advanced forks of the same codebase and merge
> the best of both. It builds and its 2,200+ unit tests pass, and it is published so the work is not
> lost, **but it will very probably not receive further updates, fixes or support.**
>
> **You are warmly encouraged to fork it, experiment freely, break it, fix it and make it your own.**
> Everything is GPL-3.0-or-later: take any part you like into your own project (keeping the licence
> and the credits). Issues and pull requests may never be answered; a fork is the way forward.

---

## Contents

- [What Darper is](#what-darper-is)
- [How the merge was done](#how-the-merge-was-done)
- [What each parent brought](#what-each-parent-brought)
- [Requirements](#requirements)
- [Building](#building)
- [Using it](#using-it)
- [Repository layout](#repository-layout)
- [Testing](#testing)
- [Forking and experimenting](#forking-and-experimenting)
- [Documentation](#documentation)
- [Legal](#legal)
- [Licence and credits](#licence-and-credits)

## What Darper is

Darper runs an Xbox Series (GDK, "Scarlett") title on a Windows PC from **files you supply**.
There is no CPU emulation: Xbox Series executables are ordinary x86-64 PE32+ images, so the title's
own code is loaded and run natively inside Darper's process. Darper provides everything the console
would:

- **The system API** the title imports (`darper-hle`): threads, memory, files, DirectStorage,
  audio (XMA2/Opus decoding), input (GameInput: pads, mouse and keyboard, DualSense), storage, saves.
- **The graphics** (`darper-gpu`): the title's D3D12.X command streams translated onto host
  Direct3D 12, with DLSS / FSR / frame generation hooked into the title's own upscaler path.
- **The shaders** (`darper-shader`): the console's precompiled GFX10 (RDNA 2) machine code in every
  shader container is decoded, turned into SSA IR, structured and lowered to **DXIL** for the host
  driver: a full shader recompiler with its own bitcode writer and optimiser.

**This repository contains no game files, code or assets.** You need your own copy of the game.

## How the merge was done

Darner and LarpCity descend from the same lineage (VIctory, then CNF's `larp`, then LarpCity).
Darner's current line (`base-next`) was rebuilt on top of LarpCity commit `0fb659f67`, so the two
projects share a **real common ancestor**. That is what made a proper three-way merge possible
instead of copying files from one into the other. The result is kept in the git history:

```
*   897b0a5  Darper: merge LarpCity (larp main d0508671) into Darner (main 2d530f88)
|\
| * 63396f2  LarpCity main d0508671      (532 upstream commits on top of the base)
* | bab4708  Darner main 2d530f88        (105 upstream commits on top of the base)
|/
* 476373c  common base (larp 0fb659f6)
```

### Step 1: pick the three trees

A three-way merge needs three snapshots, not two:

| Role | Source | Commit |
|---|---|---|
| Base (common ancestor) | LarpCity | `0fb659f67` |
| Ours | Darner `main` | `2d530f88` |
| Theirs | LarpCity `main` | `d0508671` |

With the base, git can tell for every line *who* changed it. A line changed only by Darner takes
Darner's version, a line changed only by LarpCity takes LarpCity's, and only lines changed by
**both** become conflicts. Without the base, every difference would be a conflict.

### Step 2: rename all three trees to one name before merging

Each project calls itself by its own name everywhere: crate names (`darner-gpu` vs `larp-gpu`),
paths, `DARNER_*` / `LARP_*` environment switches, log text. Merged as they were, almost every
file would have conflicted on the name alone. So a small script first rewrote the three trees:

- `darner` → `darper`, `Darner` → `Darper`, `DARNER` → `DARPER` in Darner;
- `larp` → `darper`, `Larp` → `Darper`, `LARP` → `DARPER` in LarpCity **and in the base**;
- both in file **paths** and in the **contents** of every UTF-8 file; binary files were copied untouched.

Renaming the base the same way is the key detail: after it, the rename is "no change" for git, and
only real code differences are left.

### Step 3: rebuild the history and merge

```powershell
git init Darper; cd Darper
# 1. the renamed base
git add -A; git commit -m "common base (larp 0fb659f6)"
# 2. Darner on one branch, LarpCity on another, both starting at the base
git switch -c darner;          <copy renamed Darner>;   git add -A; git commit -m "Darner main 2d530f88"
git switch -c larpcity <base>; <copy renamed LarpCity>; git add -A; git commit -m "LarpCity main d0508671"
# 3. the merge, showing the base in every conflict
git switch darner
git -c merge.conflictStyle=diff3 merge larpcity
```

`diff3` conflict markers show three versions of every conflicting hunk (ours `<<<<<<<`, base
`|||||||`, theirs `>>>>>>>`), so each decision can be made knowing what each side actually changed.
Git merged everything else on its own; **45 files** were left with real conflicts.

### Step 4: resolve the 45 conflicts

The rule for every hunk: **keep both behaviours wherever they can coexist**, and pick one side only
when they truly exclude each other (then usually the side with the lower-level or better-measured
change). The work was done in a reproducible way rather than by editing markers by hand:

1. A helper printed every conflict hunk of a file with its context.
2. Each hunk got a decision in a small spec: `ours`, `theirs`, `both`, `theirs+ours`, `base` or a
   hand-written replacement.
3. A second helper applied the spec and checked that the number of decisions matched the number of
   hunks, so no conflict could be skipped silently.

Some examples (all 45 are in **[MERGE.md](MERGE.md)**):

- **Shader lowering** (`darper-shader/src/emit/lower.rs`): LarpCity's faster DXIL (FMax/FMin and
  legacy-multiply fast paths, bounded heap handles) with Darner's early depth test and screen-effect
  removal kept around it.
- **Frame clock** (`darper-gpu/src/frame.rs`): LarpCity's clock that honours any frame-rate cap plus
  Darner's sleep-then-spin wait. Darner's `set_rate_cap` now calls LarpCity's `set_cap`.
- **Present** (`darper-gpu/src/host.rs`): Darner's refresh-aligned pacing, presented through
  LarpCity's graphics-queue lock.
- **Overlay**: LarpCity's reusable upload slots with Darner's "draw the last picture again"
  fallback when there is no upload memory.
- **Input** (`gameinput/mouse.rs`): Darner's key layout, with LarpCity's sticky clicks, separate wheel
  notches and keyboard driving on top. LarpCity's `right_stick_*` keys became aliases of Darner's
  `look_*` keys, so both projects' `controls.ini` files keep working.
- **Translations** (`locales/*.json`, 11 languages, 1,137 messages): not merged as text but parsed as
  JSON and merged **key by key** against the base. If only one side changed a key, that side wins;
  if both changed it differently, Darner's text is kept.

### Step 5: make it build and pass the tests

The merge commit compiled, but some tests still asserted one parent's names or presets. A follow-up
commit (`88e36cc`) reconciled them: the `look_*` = `right_stick_*` bindings, the HUD side switch and
paths renamed by the merge. Three LarpCity input tests check LarpCity's own key presets, which
Darper deliberately replaces with Darner's; they are `#[ignore]`d with that reason instead of deleted.

```powershell
cargo test --workspace     # 2,232 passed, 0 failed
```

### Step 6: the Darper build

- A `darper` Cargo profile on top of `release`: `lto = "fat"` (whole-program optimisation across
  all crates) and `codegen-units = 1` (the optimiser sees each crate as one unit).
- Three builds of the same code per release: generic `x86-64`, `x86-64-v3` (AVX2/FMA/BMI2) and
  `x86-64-v4` (AVX-512). The compiler can then use the wider instructions everywhere, not only in
  the code paths that already check for them at run time.
- A start-up check (`missing_cpu_level()` in `apps/darper/src/main.rs`): an exe built for a CPU level
  first asks the processor (`is_x86_feature_detected!`) for every instruction set of that level and,
  if one is missing, says which one and stops, instead of crashing on the first unsupported
  instruction.

### Checking it yourself

```powershell
git log --graph --oneline            # the structure above
git diff 476373c bab4708 --stat      # what Darner changed on top of the base
git diff 476373c 63396f2 --stat      # what LarpCity changed on top of the base
git show 897b0a5 --cc                # how every conflict was resolved, hunk by hunk
```

## What each parent brought

### From LarpCity: low level, shader compiler, performance
- **DXIL bitcode optimiser** (`crates/darper-shader/src/emit/bitcode/opt.rs`) and a much extended
  GFX10 to DXIL lowering (`emit/lower.rs`), every pass bit-exact:
  - `rawBufferLoad` without the `UMin` clamp when the offset is statically proven in bounds;
  - `FMax`/`FMin` without the 9-instruction `-0/+0` ordering fix-up when that case is impossible;
  - the legacy (`0 * x = 0`) multiply as a plain `fmul` when both factors are provably finite and
    non-negative, which lets the driver fuse it into FFMA;
  - descriptor-heap handles without the `VIEW_LIMIT` clamp when the index is already bounded.
- Per-shader fixes by hash (bounded scalar reads, rounded point samples, fog tile bounds) and
  `CB_SHADER_MASK` handling for compacted colour exports.
- A frame clock that honours any frame-rate cap (even when the title keeps asking for its old
  interval), a 25 ms fence-wait safety net instead of 1 ms timer wake-ups, `Present` under the
  graphics-queue lock, reusable upload slots for the overlay (no resource creation per refresh),
  cache-friendly overlay resampling, an `INSERTQ` thunk for CPUs without SSE4a.
- Title-side options: HDR10 (live paper white / peak nits), field of view per view, vignette,
  film grain, lens flares, the stuck-weather fix, and a **recommended settings for this PC** review.
- Mouse and keyboard: clicks no longer lost between polls, wheel notches kept apart, Tab+Q in
  vehicles, radial-wheel panel scrolling, keyboard driving applied live.

### From Darner: rendering, memory, user experience
- Darner's full **F1 settings menu** (picture, screen effects, lighting, memory, frame generation,
  display and info, stats, controls, tools, advanced).
- **AMD FidelityFX CAS** sharpening, screen effects removed at shader translation time
  (`emit/postfx.rs`), texture LOD bias, a non-RT lighting mode with stand-in ambient and reflections.
- **Resizable BAR** support (card memory the CPU maps, write-combined pools), a small-card memory
  guard and Series S profile for 8 GB cards, RAM trim, a compile-memory guard, early depth test.
- **Shader preloader** (`darper preload`), per-phase frame-time panel (F3), native 1440p scene,
  refresh-aligned pacing (`DARPER_PACE`), idle power saver, generic HID and Stadia pads.
- Replacement shaders **bundled inside the exe**, a double-click start next to the game, and
  verified downloads of NVIDIA DLSS/Streamline (Authenticode checked) and AMD FSR (SHA-256 checked).

Full lists: [docs/environment-variables.md](docs/environment-variables.md) (every switch) and
[docs/history/CARRY.md](docs/history/CARRY.md) (Darner's feature ports).

## Requirements

| | |
|---|---|
| OS | Windows 10/11 x64 (the Linux/Proton scripts come from LarpCity and are untested in Darper) |
| GPU | DirectX 12 Ultimate class with DXR, mesh shaders and `SV_Barycentrics` (NVIDIA RTX 20+, AMD RDNA 2+, Intel Arc). 8 GB VRAM minimum, 12 GB+ recommended |
| RAM | 16 GB minimum, 32 GB recommended |
| To build | Rust (rustup installs the toolchain pinned in `rust-toolchain.toml`), Visual Studio 2022+ Build Tools (C++), Windows 10/11 SDK (`dxc.exe`) |
| To run | [Visual C++ 2015-2022 x64 Redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe) |

## Building

```powershell
git clone https://github.com/virutas7/Darper.git
cd Darper

# Portable release build: target\release\darper.exe
cargo build --release -p darper

# Darper's tuned build: whole-program (fat) LTO and a single codegen unit,
# optimised for the CPU it is built on: target\darper\darper.exe
$env:RUSTFLAGS    = '-C target-cpu=native'   # drop this line for an exe that runs on any x64 CPU
$env:DARPER_BUILD = 'v1.0.0'                 # the name shown in the window title and the logs
cargo build --profile darper -p darper
```

The tuned build takes about 15 minutes. An exe built with `target-cpu=native` only runs on CPUs
with the same instruction sets (one built on an AVX-512 CPU will not start on a CPU without it).

`build.rs` compiles the HLSL replacement shaders in `shaders/replace/` with `dxc` and bundles them
into the exe; `apps/darper/build_support/dxc_path.rs` explains how `dxc` is found.

### Prebuilt binaries

Every [release](https://github.com/virutas7/Darper/releases) has three builds of the same code, all with
the `darper` profile (fat LTO, one codegen unit). Pick the newest your CPU supports; a build started
on a CPU without its instruction set says so and stops instead of crashing.

| Asset | `target-cpu` | Runs on |
|---|---|---|
| `Darper-<version>-windows-x64.zip` | `x86-64` (generic) | every 64-bit CPU |
| `Darper-<version>-windows-x64-avx2.zip` | `x86-64-v3` (AVX2, FMA, BMI2) | Intel Haswell (4th gen) and later, AMD Zen 1 and later |
| `Darper-<version>-windows-x64-avx512.zip` | `x86-64-v4` (AVX-512 F/BW/DQ/VL) | Intel Skylake-X, Ice/Tiger/Rocket Lake (e.g. i5-11400F), Sapphire Rapids; AMD Zen 4 and Zen 5 |

To build one yourself, set `$env:RUSTFLAGS = '-C target-cpu=x86-64-v4'` (or `x86-64-v3`, or nothing)
before `cargo build --profile darper -p darper`.

## Using it

1. Put `darper.exe` **next to `game_scarlett_master.exe`** in your own copy of the game.
2. Optional but recommended: a `D3D12\` folder next to it with `D3D12Core.dll` and
   `d3d12SDKLayers.dll` from the NuGet package
   [`Microsoft.Direct3D.D3D12` 1.620.2](https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.620.2)
   (`build/native/bin/x64`). Without it, Windows' own D3D12 runtime is used.
3. NVIDIA only, once, from an **administrator** PowerShell in that folder:
   `.\darper.exe nv-profile --mb 2048` (`--mb 1024` for 8-10 GB cards). This raises the driver's
   shader heap and prevents `0x887A0005` device-removed crashes.
4. Double-click `darper.exe`, or from a terminal:

   ```powershell
   .\darper.exe run .\game_scarlett_master.exe --execute --console series-s
   ```

   `series-s` suits cards with 12 GB or less, `series-x` cards with 16 GB or more.
   `.\darper.exe recommend` tells you what fits your PC.
5. The first start offers to download DLSS/Streamline and FSR from NVIDIA's and AMD's GitHub
   (`darper get-dlss` / `darper get-fsr` do the same at any time). Then wait for the shader counter
   at the top of the window to reach 100 %: input is held until it does.

| Key | Action |
|---|---|
| `F1` / `F10` | Settings menu |
| `F3` | Frame-time and statistics panel |
| `F7` | First-person view |

Saves and settings: `%LOCALAPPDATA%\darper\data`. Caches: `%LOCALAPPDATA%\darper\cache`.
Logs for a bug report: `darper zip-logs`.

## Repository layout

```
apps/darper/            the executable: CLI, start-up, hooks into the title, preload, launch logic
crates/darper-core/     shared plumbing: config, folders, logging, i18n, switch registry, policy
crates/darper-pe/       read-only PE32+ / COFF import-library analysis
crates/darper-loader/   maps the title's x86-64 image and runs it natively (imports, TLS, CPU thunks)
crates/darper-hle/      the Xbox system API the title imports (+ the settings menu and input)
crates/darper-gpu/      D3D12.X command streams and GPU memory on host D3D12; upscalers, overlay
crates/darper-shader/   DXBC + GFX10 machine code -> IR -> structured CFG -> DXIL bitcode
crates/darper-formats/  textures (tiling, BCPack), XMA2 audio and other platform formats
crates/darper-game/     everything specific to the title: build ids, patches, settings block
crates/darper-pipeline/ offline conversion of the user's data into host formats (content cache)
crates/darper-tracy/    Tracy profiler instrumentation (compiled out without the `tracy` feature)
shaders/replace/        hand-written HLSL replacements for specific title shaders
locales/                UI text in 11 languages
docs/                   user and developer documentation
tools/                  analysis scripts (frame reports, queue timing, measurements)
linux/                  Proton/Wine launch scripts (from LarpCity, untested in Darper)
```

About 355,000 lines of Rust. Start with [docs/architecture.md](docs/architecture.md).

## Testing

```powershell
cargo test --workspace                           # ~2,230 tests, no game files needed
cargo check --workspace --features diagnostics
```

Tests that need game files or a real D3D12 device are `#[ignore]`d. CI runs the same on
`windows-latest` ([.github/workflows/ci.yml](.github/workflows/ci.yml)).

## Forking and experimenting

This is the most useful thing you can do with Darper. Some starting points:

- **Shader compiler:** `crates/darper-shader/src/emit/lower.rs` and `emit/bitcode/opt.rs` decide host
  shader quality and compile time. `darper translate --jobs 8 <game dir>` runs every shader through
  the translator and reports what it cannot handle: a ready-made benchmark.
- **Frame pacing and CPU cost:** `crates/darper-gpu/src/host.rs` (submission, present) and
  `frame.rs` (the title's frame clock). Build with `--profile tracy --features tracy` and attach
  [Tracy](https://github.com/wolfpld/tracy) to see every zone.
- **Memory:** `cardmem.rs`, `smallcard.rs`, `rebar_pool.rs`, `ramtrim.rs` in `crates/darper-gpu/src/`.
- **Settings menu and input:** `crates/darper-hle/src/settings/` and `modules/gameinput/`.
- What was still pending from Darner is listed in [docs/history/CARRY.md](docs/history/CARRY.md)
  and [docs/history/PARITY.md](docs/history/PARITY.md).

Practical notes for a fork: read every new switch through the switch registry
(`darper_core::switch`), keep AMD-only or Wine-only workarounds behind `is_amd()` / `on_wine()`,
and never commit binaries or game data (`.gitignore` already blocks `*.exe` and `*.dll`).
More in [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md).

## Documentation

| Guide | What it covers |
|---|---|
| [MERGE.md](MERGE.md) | How every merge conflict was resolved |
| [docs/setup-and-quickstart.md](docs/setup-and-quickstart.md) | Folder layout, `nv-profile`, Series S / X, saves |
| [docs/troubleshooting-and-crashes.md](docs/troubleshooting-and-crashes.md) | Exit codes and crash offsets |
| [docs/controls-and-input.md](docs/controls-and-input.md) | Mouse and keyboard, DualSense, `controls.ini`, `mods\` |
| [docs/environment-variables.md](docs/environment-variables.md) | Every command and `DARPER_*` switch |
| [docs/frame-generation.md](docs/frame-generation.md) | Which frame generator works on which card |
| [docs/architecture.md](docs/architecture.md) | How the pieces fit together |
| [docs/faq.md](docs/faq.md) | Common questions |

Most guides were inherited from Darner and LarpCity: the release names, issue numbers and community
links in them refer to those projects.

## Legal

Darper is a compatibility layer. It contains no code, data or assets of any game, and it is not
affiliated with or endorsed by any game's developer or publisher, nor by Microsoft. Use it only with
a copy of the game you own and in accordance with the law where you live. No support is given for
pirated copies, and links to them are not welcome here.

## Licence and credits

**GPL-3.0-or-later**: see [LICENSE](LICENSE). Darper stands on the work of the Darner and LarpCity
contributors, VIctory and its forks, CNF's original `larp` and many others: see
**[NOTICE.md](NOTICE.md)** for the full credits. All credit for the underlying engineering goes to
them; Darper only brought their work together.
