//! Pure quality-of-life rules for the ModernUI (Rust) subset.

/// Converts a tint opacity setting (0..=0.8) to an ARGB dark blue-grey fill.
pub fn tint_argb(opacity: f32) -> u32 {
    let opacity = if opacity.is_finite() {
        opacity.clamp(0.0, 0.8)
    } else {
        0.35
    };
    let alpha = (opacity * 255.0).round() as u32;
    (alpha << 24) | 0x0B_14_20
}

/// The framerate limit to apply for a window state, or `None` to keep Horizon's own limit.
/// `current` is the event's incoming limit (260 means unlimited, values below 0 keep Horizon's).
pub fn framerate_limit(focused: bool, minimized: bool, current: i32, inactive_fps: i32, skip_minimized: bool) -> Option<i32> {
    if minimized && skip_minimized {
        return Some(0);
    }
    if focused {
        return None;
    }
    let cap = inactive_fps.clamp(5, 120);
    let unlimited = current <= 0 || current > cap;
    if unlimited {
        Some(cap)
    } else {
        None
    }
}

/// Clamps a zoom factor setting to the supported 2x..8x range.
pub fn zoom_factor(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(2.0, 8.0)
    } else {
        4.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tint_alpha_is_clamped_and_encodes_alpha_high_byte() {
        assert_eq!(tint_argb(0.35) >> 24, (0.35f32 * 255.0).round() as u32);
        assert_eq!(tint_argb(5.0) >> 24, 0xCC);
        assert_eq!(tint_argb(-1.0) >> 24, 0);
        assert_eq!(tint_argb(f32::NAN) >> 24, (0.35f32 * 255.0).round() as u32);
    }

    #[test]
    fn focused_window_is_left_alone() {
        assert_eq!(framerate_limit(true, false, 260, 30, true), None);
        assert_eq!(framerate_limit(true, false, 60, 30, true), None);
    }

    #[test]
    fn unfocused_window_is_capped_only_when_unlimited_or_above() {
        assert_eq!(framerate_limit(false, false, 260, 30, true), Some(30));
        assert_eq!(framerate_limit(false, false, 20, 30, true), None);
    }

    #[test]
    fn minimized_window_skips_rendering_when_enabled() {
        assert_eq!(framerate_limit(false, true, 260, 30, true), Some(0));
        assert_eq!(framerate_limit(false, true, 260, 30, false), Some(30));
    }

    #[test]
    fn zoom_factor_is_bounded() {
        assert_eq!(zoom_factor(4.0), 4.0);
        assert_eq!(zoom_factor(99.0), 8.0);
        assert_eq!(zoom_factor(f32::NAN), 4.0);
    }
}
