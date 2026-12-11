# Darper

Darper runs an Xbox Series title natively on Windows from files you supply: the title's own x86-64 code runs on the PC, and the console's system and graphics are provided by Darper.

**This repository contains no game files, code or assets.** You need your own copy of the game. Darper is not affiliated with or endorsed by the game's developer or publisher.

> **Branch `base-next`:** Darper on its new base. It is being set up and has no release yet. Releases and support for players stay on `main` until it switches. See [CARRY.md](CARRY.md) for the features still to bring over and [PARITY.md](PARITY.md) for the checks before the switch.

- Repository: https://git.gtahub.st/TrustNo1/Darper
- Help and bug reports: the Darper Fluxer server and the repository's issues (attach `darper zip-logs`).

## Documentation

| Guide | What it covers |
|---|---|
| [Setup and save migration](docs/setup-and-quickstart.md) | Folder layout, `nv-profile`, `series-s` / `series-x`, laptop GPU choice, save transfers |
| [Troubleshooting](docs/troubleshooting-and-crashes.md) | Exit codes and crash offsets |
| [Controls and input](docs/controls-and-input.md) | Mouse and keyboard, DualSense, `controls.ini`, `mods\` |
| [FAQ](docs/faq.md) | Common questions |
| [Switches](docs/environment-variables.md) | Every `darper.exe` command and `DARPER_*` switch |

## Folders

- Saves and settings: `%LOCALAPPDATA%\darper\data` (the same place as earlier Darper builds, so saves carry over).
- Caches: `%LOCALAPPDATA%\darper\cache-next`. This is not `cache`, because earlier Darper builds keep other formats there.

## Building from Source

Requirements: Windows 10/11 x64, Rust (`stable`), Visual Studio 2022 C++ Build Tools, and Windows 10/11 SDK (`dxc.exe`).

```powershell
$env:RUSTUP_TOOLCHAIN = 'stable'
cargo test --workspace
cargo build --release -p darper
# Then copy target\release\darper.exe into your Darper\bin\ folder!
```

### Running a source build in place

`cargo build --release -p darper` makes `target\release\darper.exe` and compiles the replacement shaders into `target\shader-replace\`, which `target\release\darper.exe` finds on its own. The other runtime files are redistributable SDK files that are not in this repository; they come with the **FULL** release package. Copying `darper.exe` into a FULL package's `Darper\bin\` (above) gives it all of them. To run `target\release\darper.exe` where it was built, give it each piece:

| Runtime piece | Where `darper.exe` looks | For `target\release\darper.exe` |
|---|---|---|
| Replacement shaders | `DARPER_SHADER_REPLACE`, else `shader-replace\` beside `darper.exe`, else the build tree's `target\shader-replace` | Nothing to do: `target\release\darper.exe` finds `target\shader-replace` on its own (#1897). With a custom `CARGO_TARGET_DIR`, set `DARPER_SHADER_REPLACE` to that folder's `shader-replace`. Do not point it at `shaders\replace\`: those are the HLSL sources, and every file there is refused. |
| Agility SDK (D3D12 runtime) | `D3D12\D3D12Core.dll` beside `darper.exe` | Copy the package's `bin\D3D12\` folder to `target\release\D3D12\`, or take `D3D12Core.dll` and `d3d12SDKLayers.dll` from `build\native\bin\x64\` of the NuGet package [`Microsoft.Direct3D.D3D12` 1.620.2](https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.620.2) (the version `apps/darper/src/agility.rs` asks for). Without it, darper runs on Windows' own D3D12 runtime, logs `D3D12 runtime: asking Windows for SDK version ... (no D3D12\D3D12Core.dll beside darper.exe)`, and byte-offset buffer views are off. |
| DLSS | `DARPER_DLSS_PATH`, else `dlss\` beside `darper.exe` | Copy the package's `bin\dlss\` to `target\release\dlss\`, or set `DARPER_DLSS_PATH` to it. |
| FSR | `DARPER_FSR_PATH`, else `fsr\` beside `darper.exe` | Copy the package's `bin\fsr\` to `target\release\fsr\`, or set `DARPER_FSR_PATH` to it. With neither, FSR is unavailable. |
| SDL3 (pads, optional) | `DARPER_SDL_PATH`'s folder, else `SDL3.dll` beside `darper.exe` | Not in the release package. If you want it (Switch Pro, 8BitDo and generic pads), take `SDL3.dll` from an official SDL 3.4.x or newer Windows x64 release, as in [controls-and-input.md §3](docs/controls-and-input.md#3-other-controllers-via-sdl3-switch-pro-8bitdo-generic-bluetoothusb-pads). Put it in `target\release\`, or set `DARPER_SDL_PATH` to its folder. A DualSense read through SDL gets no adaptive triggers or light bar effects. Without it, darper's own backend reads XInput pads and DualSense / DualShock 4 pads over HID. By default it reads the PlayStation pads only while no XInput pad is connected. `DARPER_DUALSENSE=1` reads both kinds, and `DARPER_DUALSENSE=0` reads no PlayStation pad. |

`darper.exe` links the Visual C++ runtime dynamically (it imports `MSVCP140.dll` and `VCRUNTIME140.dll`). Copied to a PC without the [Visual C++ 2015-2022 x64 Redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe), it will not start, so install that there first.

With no DLSS or FSR folder, nothing answers the title's upscaler and its own path runs; on NVIDIA with `series-s` that path can leave the 3D scene black (#81). Give darper the `dlss\` folder (or `DARPER_UPSCALER=dlss` with `DARPER_DLSS_PATH`) before reporting a black picture from a source build.

A launch from the repository root, in PowerShell:

```powershell
$env:DARPER_DLSS_PATH = 'C:\path\to\dlss'      # folder with nvngx_dlss.dll
$env:DARPER_UPSCALER  = 'dlss'
& .\target\release\darper.exe run "C:\path\to\game_scarlett_master.exe" --execute --console series-s
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for PR rules.

## Licence and credits

Darper is licensed under **GPL-3.0-or-later** (see [LICENSE](LICENSE)). Its sources, upstream projects and contributors are credited in [NOTICE.md](NOTICE.md).
