//! Darper's F1 Lighting rows that leave title passes out (`crate::pipeline::make`'s
//! `left_out`), by the program hashes the layer prints:
//!
//! - Water light (`DARPER_WATER_LIGHT`, on unless `0`): the light in the water's volume, in
//!   tiles (its two tiled transmission programs). Off, the water has no light of its own
//!   depth: darker and bluer, a little faster. Darper left them out only on hosts of 32-lane
//!   waves, where its translation had dark blocks in them; here `0` leaves them out on any card,
//!   as the row says.
//! - Distant RT shadows (`DARPER_DISTANT_RT_SHADOWS`, on unless `0`): the four distant
//!   ray-traced shadow passes. Darper's test profile had them off, for stripes and a black
//!   circle its own translation drew in far shadows; the base runs them, so on is kept.
//! - Heap defrag and heat haze is `DARPER_LEAVE_OUT` itself (the row writes the two hashes).

/// The water's tiled light programs.
pub(crate) const WATER_LIGHT: [&str; 2] = ["5dc3b25986622949", "6f225b641c5b0708"];

/// The distant ray-traced shadow passes.
pub(crate) const DISTANT_SHADOW_PASSES: [&str; 4] = ["a1b20bc47e3c9597", "e8c962358d862e3f", "17829ac71aab4e8d", "afeea48bbb9913ad"];

/// A switch that is on unless its value is `0`.
fn off(value: Option<&str>) -> bool {
    value.is_some_and(|v| v.trim() == "0")
}

fn water_light_off() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| off(std::env::var("DARPER_WATER_LIGHT").ok().as_deref()))
}

/// Whether a pipeline of these shaders is left out by Water light OFF.
pub(crate) fn water_light_left_out<'a>(mut hashes: impl Iterator<Item = &'a str>) -> bool {
    water_light_off() && hashes.any(|h| WATER_LIGHT.contains(&h))
}

/// The hashes Distant RT shadows OFF adds to `DARPER_LEAVE_OUT` (none while on).
pub(crate) fn distant_shadows_left_out() -> &'static [&'static str] {
    if off(std::env::var("DARPER_DISTANT_RT_SHADOWS").ok().as_deref()) { &DISTANT_SHADOW_PASSES } else { &[] }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_unless_0() {
        assert!(!off(None));
        assert!(!off(Some("")));
        assert!(!off(Some("1")));
        assert!(off(Some("0")));
        assert!(off(Some(" 0 ")));
    }

    #[test]
    fn hashes_are_the_printed_form() {
        for h in WATER_LIGHT.iter().chain(&DISTANT_SHADOW_PASSES) {
            assert_eq!(h.len(), 16);
            assert!(h.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
        }
    }
}
