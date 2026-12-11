# Parity checks before `base-next` replaces `main`

Each check is ticked only with a run that shows it: the build, the save, the card and the log or recording.

## Checklist of 2026-12-05
- [ ] Phone dialogue plays (the voice in phone calls).
- [ ] Frame generation works with DLSS and with FSR, and is paced (F1 on and off).
- [ ] No device-removed crash (`0x887A0005`) on the bench route, on 12 GB and on 8 GB cards.
- [ ] F1 parity: every F1 setting the earlier `main` has is there with the same effect, or is listed in CARRY.md.

## Also before the switch
- [ ] Saves from earlier Darper load (`%LOCALAPPDATA%\darper\data`), and saving keeps them readable by the earlier build.
- [ ] The bench kit's in-game route runs on both, at native 1440p with no DLSS and no frame generation, and `base-next` is not slower.
- [ ] RAM and video memory on the route are no higher than on `main`, or the difference is agreed by staff.
- [ ] Series S profile on an 8 GB card: reaches the world and plays for 30 minutes.
- [ ] Mouse and keyboard, the controller and DualSense all work.
- [ ] Release package: `darper.exe`, `shader-replace\`, `D3D12\`, `dlss\` and `fsr\`, with no local user or folder names in the exe.

## F1 menu: Darper rows not in `base-next` yet

The F1 menu now opens with F1 (F10 still works) and is drawn as Darper draws it (`overlay/dmenu.rs`, from Darper's `host/menu.rs`): its box, tabs with Q and E, rows with switches and `< value >` with their place, the description with the values, the note and the build at the foot. The keys stay the base's (Space resets the row, F resets all). The actions (restart, preload, clear shaders, export, import) are buttons under the list on every tab, as Darper shows its actions; the mouse works as in Darper: a click on a tab, Q or E turns the page, on a row picks it and steps its value (back on its `<`), on a button does it (twice for a restart), on the reset question answers it; the wheel moves the cursor. Its tabs are in Darper's order:
- Picture
- Screen effects
- Lighting
- Memory
- Frame generation
- Display and info
- Stats panel
- Controls
- Tools

Every setting of the base's own F10 panel is in the F1 menu too, in Darper's tab: its title options of unknown effect ("untested") are no tabs of their own any more but sections in Darper's tabs (quality under Picture, shadows and water under Lighting, textures under Memory), with the note that their effect is not known. The base's own extra rows sit in the matching tab: DualSense trigger strength, light bar, haptics, haptics gain, settings export and import, and the base's title settings. F3 shows or hides the stats panel.

Rows added from Darper because their code is in the base:
- DLSS model
- HDR
- Skip intro videos
- Dark title bar
- Invert map drag
- PlayStation pads
- Controls: move, aim and trigger bindings, right-stick look keys, mouse buttons and wheel, vehicle driving, radial-wheel and game-menu mouse input. The Darper layout loads Darper's `bindings.ini` when first used or selected in F1. Existing Classic PC, Modern PC and Custom profiles remain available. F1 uses the same live controls store as the game and saves bindings to `controls.ini`.
- ReBAR (Memory; off by default, as Darper ships it)
- Tools: Darper folder, shader cache folder, and Darper's ACTIONS (reset all to play defaults, export save, import save, auto-detect run again with UNDO, zip logs for a bug report, close, save and close game, save and restart now, save for next start); the base's restart row is Darper's SAVE AND RESTART NOW, and the base's settings export and import stay beside them
- Lighting, all of Darper's rows in its order (`darper-hle` `settings/lighting.rs`): light estimate, gray shadow lift (live), exposure (the base's own `DARPER_EXPOSURE` row, with Darper's name and help), gamma (the base's), neutral probe light, reflection estimate, fog cap, water light, heap defrag and heat haze, distant RT shadows, foliage speck fix, mirror light
- Picture > Ray tracing: the ray tracing mode (hardware, software, off; off is the non-RT mode for weaker cards)

Rows shown dimmed, with a note saying why:
- Picture > Ray tracing > RT build, RT hit triangles, RT compaction: this build has one way for each (in place, true triangles, as the title asks); the row shows it
- Lighting > Repainted textures: not in this build yet. Darper looks at textures on a schedule; this base looks at a texture when its memory changes, so the row has nothing to drive
- Every row of Frame generation and Display and info (CARRY.md lists each and whose code it drives)

Picture and Screen effects (F1 > Picture, F1 > Screen effects; `settings/picture.rs`, `apps/darper/src/picture.rs`), in Darper's order and with Darper's names:
- PRESETS: Darper's six presets on the base's rows (console, resolution, upscaler mode, texture detail) and on the Lighting rows where those are in (`DARPER_MENU_RT`, `DARPER_AMBIENT`, `DARPER_AMBIENT_SPECULAR`, `DARPER_AMBIENT_AIR`). Left and right show one, Enter applies it. The base's Performance preset stays beside it (another feature: reversible, upscaler and textures only).
- Resolution (the base's resolution row covers Darper's Series X, Series S and picture size rows), console, aspect ratio (`DARPER_ASPECT`, through the base's native output profile), DLSS/FSR4 mode (the base's upscaler and upscaler mode), frame rate cap (the base's: 30/40/60, the title's own cap), NVIDIA Reflex (the base's, default on), GPU (`DARPER_ADAPTER`), DLSS model, sharpen amount (the base's upscaler sharpening, 0 to 1), sharpener NIS/CAS (`DARPER_SHARPENER`), texture LOD bias (`DARPER_MIP_BIAS`).
- Screen effects: vignette, dark screen edges, screen overlay and depth of field (shader patterns at translation), aim and speed vignette and lens flare (title patches), weather (`DARPER_WEATHER=classic`). All effects off by default, as Darper ships them.

Shown dimmed, with a note, because their feature is not in this build:
- RT build (hardware), RT hit triangles (HW), RT compaction (HW): the base always builds the title's ray-tracing structures its own way (positions kept and compaction when the title asks), so Darper's three choices have nothing to choose between.
- Repainted textures (Lighting): Darper's look-again schedule for textures the title repaints is not in the base.

The rows below drive code the base does not have yet. Each one comes with its feature's port (see CARRY.md) and is not shown until then, so the menu has no rows that do nothing.

| Darper tab | Rows waiting for their feature |
|---|---|
| Lighting | none (see below) |
| Memory | Shown dimmed, with the reason in their help (CARRY.md, Memory tab): card reads game memory (needs Darper's in-place heaps), soft views (always on in effect: the page-mapping copies never run here), texture pass budget (no per-frame texture pass here). ReBAR's test switches beyond the row (advanced). In and working: video memory limit, skip big copy-backs, ReBAR, texture no wait, texture quality (the base's texture detail), RAM trim, free idle pipelines, keep audio in RAM, the small-card guard and Series S on 8 GB cards |
| Stats panel | none: Darper's own panel (its look, `overlay/dfont.rs` + `overlay/dstats.rs`, from Darper's `host/font.rs` and `host/panel.rs`) with every part (FPS, console and build, picture, GPU, memory, CPU, PC specs, history graphs, cost), the frame bar with a line for each of its parts, and the card's memory bar by the base's pools. Left out: the mouse on a bar part (every part has its own line instead), the start notice and the advisor (F2). |
| Controls | none: every Darper Controls row is in (see the list above) |
| Advanced (for tests) | Tab in (last, after Tools). Working: early depth test, card compares from, recording threads (the base's added threads), rain fog fix, record set guard, step over game checks. Shown dimmed, waiting for Darper's renderer parts (see below): relay, card steps, constants after placed copies, narrow GPU barriers, indirect batch, constants heap in place, thin lists, join parts, async submit, narrow bake waits |

### Advanced rows shown dimmed: what each waits for

Each needs a part of Darper's renderer the base does not have; none is within reach of one port, so the rows are in the tab, dimmed, with a note, and cannot be changed (their variables are not read):

| Row (variable, Darper's default) | Darper's code | What it depends on |
|---|---|---|
| Relay (`DARPER_RELAY`, 2) | `shadow.rs` `relay()`, `host.rs` `relay_exact` and the relay's fetches (Darper's `shadow.rs` is 18,727 lines against the base's 5,624, `host.rs` 27,698 against 19,742) | the submission relay: the title's lists sent from a thread of Darper's |
| Card steps (`DARPER_CARD_STEPS`, 2) | `host/card_steps.rs`, 4,921 lines | the relay's exact wait (`relay_exact`), Darper's flights and landing |
| Constants after placed copies (`DARPER_PLACED_FILLS`, off) | in `host/card_steps.rs` | card steps |
| Narrow GPU barriers (`DARPER_NARROW_BARRIERS`, off) | `host/place.rs`, 1,197 lines | copies done on the card at their place in the list (`DARPER_COPIES_IN_PLACE`), `gpuskip`, `barstat`, `marks` |
| Indirect batch (`DARPER_INDIRECT_BATCH`, 2) | `draw.rs` `batches` and the batched clamps (Darper's `draw.rs` 14,178 lines against 8,509; `indirect.rs`) | Darper's clamp passes and `HostList::batch_written` |
| Constants heap in place (`DARPER_PORT_CONSTANTS`, auto) | `port.rs` (531), `inplace.rs`, `darper-hle` `xmem.rs` | the renderer port (`ported_core_*`, 7 files) |
| Thin lists (`DARPER_THIN`, on) | `list/thin.rs`, 1,904 lines | the line of submissions (`queue/behind.rs`, 1,806 lines) |
| Join parts (`DARPER_JOIN_PARTS`, 8) | `host.rs` `joins` | the line of submissions and `ahead_of_writes` |
| Async submit (`DARPER_ASYNC_SUBMIT`, off) | `queue/behind.rs` | the relay and lists cut at their waits |
| Narrow bake waits (`DARPER_BAKE_FLUSH_NARROW`, on) | `host/settlers.rs` (368), `draw.rs` `flush_for_bake` | texture uploads ahead of use and their slot flips (`DARPER_UPLOAD_AHEAD`), which the base lacks |

