//! F1 > Picture > Ray tracing (`DARPER_MENU_RT`, Darper's row): whether the title's rays
//! find the scene.
//!
//! - `hardware` (the default, as Darper's play defaults have it) and `software`: the host
//!   builds the title's structures on the card's ray tracing cores (`crate::rt`). Darper's
//!   SOFTWARE ran the title's own builder in shaders only on a card without DXR 1.1 and
//!   used the cores everywhere else; this build needs DXR 1.1 (`crate::host`
//!   `require_ray_queries`), so the two are the same here.
//! - `off`: the non-ray-traced mode for weaker cards. The title is told no bottom level has
//!   any bytes (its prebuild answered 0, the title's own word for no structure: it allocates
//!   and builds none), a bottom-level build or rehydrate that comes all the same is not
//!   made, and top levels are built over instances that name no host structure, which the
//!   instance pass gives mask 0. So every ray the title traces finds nothing, as with
//!   Darper's `DARPER_BVH_MISS=1` with its builder off, and the card does none of the
//!   building. The light the rays would have brought is stood in for by
//!   `crate::ambient` (Light estimate, Fog cap, Reflection estimate, Neutral probe light,
//!   Foliage speck fix) and `crate::mirror` (Mirror light), which act only in this mode
//!   ([`crate::rt::rays_found`]).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// The row's values as `DARPER_MENU_RT` carries them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Mode {
    Hardware,
    Software,
    Off,
}

/// The mode of a `DARPER_MENU_RT` value: `off` (also `0`, `none`), `software`, anything else
/// (unset, `hardware`, an unknown word) the default.
fn parse(value: Option<&str>) -> Mode {
    match value.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
        Some("off" | "0" | "none") => Mode::Off,
        Some("software") => Mode::Software,
        _ => Mode::Hardware,
    }
}

/// The mode of this run, read once and said once.
pub(crate) fn mode() -> Mode {
    static MODE: OnceLock<Mode> = OnceLock::new();
    *MODE.get_or_init(|| {
        let value = std::env::var("DARPER_MENU_RT").ok();
        let mode = parse(value.as_deref());
        match mode {
            Mode::Off => tracing::info!(
                "ray tracing: off (DARPER_MENU_RT=off): no bottom-level structure is built, the title's rays find \
                 nothing, and the light estimate stands in"
            ),
            Mode::Software => tracing::info!(
                "ray tracing: software (DARPER_MENU_RT=software): the card's ray tracing cores build the structures, \
                 as for hardware (this build needs DXR 1.1)"
            ),
            Mode::Hardware => {}
        }
        mode
    })
}

/// Ray tracing is off ([`Mode::Off`]).
pub(crate) fn off() -> bool {
    mode() == Mode::Off
}

/// What the off mode kept from being made: counted, the first of each kind said.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Kept {
    /// Bottom-level prebuilds answered 0.
    Prebuild = 0,
    /// Bottom-level builds the title asked for all the same, not made.
    Build,
    /// Rehydrates (prebuilt bottom levels) not made.
    Rehydrate,
}

static KEPT: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

pub(crate) fn kept(what: Kept) {
    if KEPT[what as usize].fetch_add(1, Relaxed) == 0 {
        tracing::info!(kind = ?what, "ray tracing off (DARPER_MENU_RT=off): a bottom level not made (the first of its kind)");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rows_values() {
        assert_eq!(parse(None), Mode::Hardware);
        assert_eq!(parse(Some("")), Mode::Hardware);
        assert_eq!(parse(Some("hardware")), Mode::Hardware);
        assert_eq!(parse(Some("HARDWARE ")), Mode::Hardware);
        assert_eq!(parse(Some("software")), Mode::Software);
        assert_eq!(parse(Some("off")), Mode::Off);
        assert_eq!(parse(Some(" Off")), Mode::Off);
        assert_eq!(parse(Some("0")), Mode::Off);
        assert_eq!(parse(Some("none")), Mode::Off);
        assert_eq!(parse(Some("anything")), Mode::Hardware);
    }

    /// The counts are taken whole by one reader while others add (as the list threads do).
    #[test]
    fn counts_from_many_threads_add_up() {
        let before = KEPT[Kept::Build as usize].load(Relaxed);
        std::thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    for _ in 0..1000 {
                        kept(Kept::Build);
                    }
                });
            }
        });
        assert!(KEPT[Kept::Build as usize].load(Relaxed) >= before + 8000);
    }
}
