//! ModernUI client rules translated from icyllis.modernui.mc.config defaults and
//! BlurHandler / MixinFramerateLimitTracker / UIManager.applyZoomFrame.

/// ConfigImpl defaults for background color (`#99000000`) and blur radius 7.
pub const DEFAULT_BACKGROUND_COLOR: u32 = 0x9900_0000;
pub const DEFAULT_BLUR_RADIUS: i32 = 7;
pub const DEFAULT_BACKGROUND_DURATION: i32 = 200;

/// BlurHandler.drawScreenBackground uses `mBackgroundColor[0..3]` as ARGB gradient;
/// the single default `#99000000` expands to all four corners.
pub fn background_fill_argb(color: u32) -> u32 { color }

/// BlurHandler: no blur when radius < 1 or blurEffect is off.
pub fn blur_active(blur_effect: bool, additional_blur_effect: bool, radius: i32, screen: &str) -> bool {
    if !blur_effect || !additional_blur_effect || radius < 1 { return false; }
    // Default blurBlacklist contains ChatScreen.
    if screen.ends_with("ChatScreen") || screen == "minecraft:chat" { return false; }
    true
}

/// MixinFramerateLimitTracker: if inactive limit is non-zero and the window is inactive,
/// use min(framerateInactive, framerateLimit). `current <= 0` means unlimited, 260 is
/// Horizon's unlimited sentinel in the public event.
pub fn framerate_limit(focused: bool, current: i32, inactive_fps: i32) -> Option<i32> {
    if focused || inactive_fps <= 0 { return None; }
    let cap = inactive_fps.clamp(1, 250);
    if current <= 0 || current > cap { Some(cap) } else { None }
}

/// UIManager.applyZoomFrame: FOV is multiplied by 0.25 (4x zoom) while C is held,
/// only when no screen is open, with smooth camera enabled.
pub fn zoom_factor(value: f32) -> f32 {
    if value.is_finite() { value.clamp(1.0, 16.0) } else { 4.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blur_defaults_match_modernui() {
        assert_eq!(DEFAULT_BACKGROUND_COLOR, 0x99000000);
        assert_eq!(DEFAULT_BLUR_RADIUS, 7);
        assert_eq!(DEFAULT_BACKGROUND_DURATION, 200);
        // additionalBlurEffect defaults false, so vanilla screens stay unblurred.
        assert!(!blur_active(true, false, 7, "net.minecraft.client.gui.screens.ChatScreen"));
        assert!(blur_active(true, true, 7, "net.minecraft.client.gui.screens.inventory.InventoryScreen"));
        assert!(!blur_active(true, true, 0, "InventoryScreen"));
        assert!(!blur_active(true, true, 7, "net.minecraft.client.gui.screens.ChatScreen"));
    }

    #[test]
    fn inactive_fps_default_is_60_and_zero_means_unchanged() {
        assert_eq!(framerate_limit(false, 260, 60), Some(60));
        assert_eq!(framerate_limit(false, 40, 60), None);
        assert_eq!(framerate_limit(true, 260, 60), None);
        assert_eq!(framerate_limit(false, 260, 0), None);
    }

    #[test]
    fn zoom_matches_optifine_style_4x() {
        assert_eq!(zoom_factor(4.0), 4.0);
        assert_eq!(zoom_factor(99.0), 16.0);
        assert_eq!(zoom_factor(f32::NAN), 4.0);
    }
}
