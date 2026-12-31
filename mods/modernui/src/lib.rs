//! ModernUI (Rust) - Essentials for Horizon.
//! Source-based subset of Huziyang520/ModernUI-Unofficial-Port (revision 61a1668, LGPL-3.0-or-later):
//! screen blur settings from ConfigImpl/BlurHandler, inactive framerate limit from
//! MixinFramerateLimitTracker, and the C-key 4x zoom from UIManager.applyZoomFrame.
#![forbid(unsafe_code)]

mod rules;

use mod_api::{
    ClientHost, Flow, FramerateLimitEvent, Hooks, KeyConflictContext, KeyRegistration, Registrar,
    RegistrationContext, ScreenTransparentBackgroundEvent, SettingSpec, Zoom, ZoomEvent,
};
use std::sync::Mutex;

const MOD_ID: &str = "modernui";
const KEY_ZOOM: &str = "zoom";

const OPT_BLUR: &str = "blur_effect";
const OPT_ADDITIONAL_BLUR: &str = "additional_blur_effect";
const OPT_BACKGROUND_COLOR: &str = "background_color";
const OPT_BLUR_RADIUS: &str = "blur_radius";
const OPT_INACTIVE_FPS: &str = "framerate_inactive";
const OPT_ZOOM: &str = "zoom";

#[derive(Clone, Debug)]
struct Config {
    blur_effect: bool,
    additional_blur_effect: bool,
    background_color: u32,
    blur_radius: i32,
    inactive_fps: i32,
    zoom_enabled: bool,
    zoom_factor: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            blur_effect: true,
            additional_blur_effect: false,
            background_color: rules::DEFAULT_BACKGROUND_COLOR,
            blur_radius: rules::DEFAULT_BLUR_RADIUS,
            inactive_fps: 60,
            zoom_enabled: true,
            zoom_factor: 4.0,
        }
    }
}

fn parse_color(text: &str) -> Option<u32> {
    let t = text.trim().strip_prefix('#')?;
    u32::from_str_radix(t, 16).ok().filter(|_| t.len() == 8 || t.len() == 6).map(|v| if t.len() == 6 { 0xFF00_0000 | v } else { v })
}

impl Config {
    fn read(host: &dyn ClientHost) -> Self {
        let d = Self::default();
        let b = |k: &str, fb: bool| host.setting_bool(k).unwrap_or(fb);
        let f = |k: &str, fb: f64| host.setting_f64(k).unwrap_or(fb);
        Self {
            blur_effect: b(OPT_BLUR, d.blur_effect),
            additional_blur_effect: b(OPT_ADDITIONAL_BLUR, d.additional_blur_effect),
            background_color: host.setting_text(OPT_BACKGROUND_COLOR).and_then(|s| parse_color(&s)).unwrap_or(d.background_color),
            blur_radius: (f(OPT_BLUR_RADIUS, d.blur_radius as f64).round() as i32).clamp(0, 18),
            inactive_fps: (f(OPT_INACTIVE_FPS, d.inactive_fps as f64).round() as i32).clamp(0, 250),
            zoom_enabled: b(OPT_ZOOM, d.zoom_enabled),
            zoom_factor: rules::zoom_factor(f("zoom_factor", 4.0) as f32),
        }
    }
}

#[derive(Default)]
struct Mod {
    _guard: Mutex<()>,
}

fn register_settings(reg: &mut dyn Registrar) -> Result<(), String> {
    let specs = [
        SettingSpec::toggle(OPT_BLUR, "modernui.setting.blur_effect", true),
        SettingSpec::toggle(OPT_ADDITIONAL_BLUR, "modernui.setting.additional_blur_effect", false),
        SettingSpec::text(OPT_BACKGROUND_COLOR, "modernui.setting.background_color", "#99000000", 9),
        SettingSpec::range(OPT_BLUR_RADIUS, "modernui.setting.blur_radius", 0.0, 18.0, 1.0, 7.0),
        SettingSpec::range(OPT_INACTIVE_FPS, "modernui.setting.framerate_inactive", 0.0, 250.0, 5.0, 60.0),
        SettingSpec::toggle(OPT_ZOOM, "modernui.setting.zoom", true),
        SettingSpec::range("zoom_factor", "modernui.setting.zoom_factor", 1.0, 16.0, 0.5, 4.0),
    ];
    for spec in specs {
        let key = spec.key.clone();
        reg.register_setting(spec).map_err(|e| format!("{key}: {e}"))?;
    }
    Ok(())
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, reg: &mut dyn Registrar, _cx: &RegistrationContext) {
        let mut zoom = KeyRegistration::new(KEY_ZOOM, "key.keyboard.c").context(KeyConflictContext::InGame);
        zoom.label = "modernui.key.zoom".to_owned();
        zoom.category = "key.category.modernui".to_owned();
        reg.register_key_mapping(zoom);
        let _ = register_settings(reg);
    }

    /// BlurHandler.drawScreenBackground: blur + configured background color. Modern UI's own
    /// screens are absent in Horizon, so vanilla screens require additionalBlurEffect (default false).
    fn screen_transparent_background(&self, host: &dyn ClientHost, event: &mut ScreenTransparentBackgroundEvent<'_>) -> Flow {
        let cfg = Config::read(host);
        if !rules::blur_active(cfg.blur_effect, cfg.additional_blur_effect, cfg.blur_radius, event.screen) {
            return Flow::Continue;
        }
        if !host.apply_screen_blur() {
            return Flow::Continue;
        }
        let [w, h] = event.batch.size();
        if w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0 {
            event.batch.fill([0.0, 0.0, w, h], rules::background_fill_argb(cfg.background_color));
        }
        Flow::Cancel
    }

    /// MixinFramerateLimitTracker: cap inactive window FPS to framerateInactive (0 disables).
    fn framerate_limit(&self, host: &dyn ClientHost, event: &mut FramerateLimitEvent) {
        let cfg = Config::read(host);
        if let Some(limit) = rules::framerate_limit(event.focused, event.limit, cfg.inactive_fps) {
            event.limit = limit;
        }
    }

    /// UIManager.applyZoomFrame: hold C while no screen is open, 4x (FOV * 0.25), smooth camera.
    fn zoom(&self, host: &dyn ClientHost, _: &mut ZoomEvent) -> Option<Zoom> {
        let cfg = Config::read(host);
        if !cfg.zoom_enabled || !host.playing() || !host.is_down(MOD_ID, KEY_ZOOM) {
            return None;
        }
        Some(Zoom { factor: cfg.zoom_factor, smooth: true, turn: 1.0 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_settings_are_valid() {
        for spec in [
            SettingSpec::text(OPT_BACKGROUND_COLOR, "l", "#99000000", 9),
            SettingSpec::range(OPT_BLUR_RADIUS, "l", 0.0, 18.0, 1.0, 7.0),
            SettingSpec::range(OPT_INACTIVE_FPS, "l", 0.0, 250.0, 5.0, 60.0),
            SettingSpec::toggle(OPT_ADDITIONAL_BLUR, "l", false),
        ] {
            spec.check().unwrap();
        }
        assert_eq!(parse_color("#99000000"), Some(0x99000000));
        assert_eq!(parse_color("#112233"), Some(0xFF112233));
    }
}
