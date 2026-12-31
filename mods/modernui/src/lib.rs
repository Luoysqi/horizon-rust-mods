//! ModernUI (Rust) - Essentials for Horizon.
//!
//! This is a focused subset of ModernUI's client polish: frosted blurred in-game screen
//! backgrounds, inactive/minimized framerate limits and its smooth C-key zoom. The full Java
//! view system, text layout engine and Arc3D renderer are not part of the Horizon mod API.
#![forbid(unsafe_code)]

mod rules;

use mod_api::{
    ClientHost, Flow, FramerateLimitEvent, Hooks, KeyConflictContext, KeyRegistration, Registrar,
    RegistrationContext, ScreenTransparentBackgroundEvent, Zoom, ZoomEvent,
};
use std::sync::Mutex;

const MOD_ID: &str = "modernui";
const KEY_ZOOM: &str = "zoom";

const OPT_BLUR: &str = "blur_screens";
const OPT_TINT: &str = "screen_tint_opacity";
const OPT_INACTIVE_FPS: &str = "inactive_fps";
const OPT_MINIMIZED_SKIP: &str = "minimized_skip_rendering";
const OPT_ZOOM_ENABLED: &str = "zoom_enabled";
const OPT_ZOOM_FACTOR: &str = "zoom_factor";
const OPT_ZOOM_SMOOTH: &str = "zoom_smooth";

#[derive(Clone, Debug)]
struct Config {
    blur_screens: bool,
    tint_opacity: f32,
    inactive_fps: i32,
    minimized_skip: bool,
    zoom_enabled: bool,
    zoom_factor: f32,
    zoom_smooth: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            blur_screens: true,
            tint_opacity: 0.35,
            inactive_fps: 30,
            minimized_skip: true,
            zoom_enabled: true,
            zoom_factor: 4.0,
            zoom_smooth: true,
        }
    }
}

impl Config {
    fn read(host: &dyn ClientHost) -> Self {
        let d = Self::default();
        let b = |key: &str, fallback: bool| host.setting_bool(key).unwrap_or(fallback);
        let f = |key: &str, fallback: f64| host.setting_f64(key).unwrap_or(fallback);
        Self {
            blur_screens: b(OPT_BLUR, d.blur_screens),
            tint_opacity: (f(OPT_TINT, d.tint_opacity as f64) as f32).clamp(0.0, 0.8),
            inactive_fps: (f(OPT_INACTIVE_FPS, d.inactive_fps as f64).round() as i32).clamp(5, 120),
            minimized_skip: b(OPT_MINIMIZED_SKIP, d.minimized_skip),
            zoom_enabled: b(OPT_ZOOM_ENABLED, d.zoom_enabled),
            zoom_factor: rules::zoom_factor(f(OPT_ZOOM_FACTOR, d.zoom_factor as f64) as f32),
            zoom_smooth: b(OPT_ZOOM_SMOOTH, d.zoom_smooth),
        }
    }
}

#[derive(Default)]
struct Mod {
    /// Keeps the last registered config valid even if a host has no settings registered yet.
    _guard: Mutex<()>,
}

fn register_settings(reg: &mut dyn Registrar) -> Result<(), String> {
    let specs = [
        mod_api::SettingSpec::toggle(OPT_BLUR, "modernui.setting.blur_screens", true)
            .tooltip("modernui.setting.blur_screens.tooltip"),
        mod_api::SettingSpec::range(
            OPT_TINT,
            "modernui.setting.screen_tint_opacity",
            0.0,
            0.8,
            0.05,
            0.35,
        )
        .tooltip("modernui.setting.screen_tint_opacity.tooltip"),
        mod_api::SettingSpec::range(
            OPT_INACTIVE_FPS,
            "modernui.setting.inactive_fps",
            5.0,
            120.0,
            5.0,
            30.0,
        )
        .tooltip("modernui.setting.inactive_fps.tooltip"),
        mod_api::SettingSpec::toggle(
            OPT_MINIMIZED_SKIP,
            "modernui.setting.minimized_skip_rendering",
            true,
        )
        .tooltip("modernui.setting.minimized_skip_rendering.tooltip"),
        mod_api::SettingSpec::toggle(OPT_ZOOM_ENABLED, "modernui.setting.zoom_enabled", true)
            .tooltip("modernui.setting.zoom_enabled.tooltip"),
        mod_api::SettingSpec::range(
            OPT_ZOOM_FACTOR,
            "modernui.setting.zoom_factor",
            2.0,
            8.0,
            0.5,
            4.0,
        )
        .tooltip("modernui.setting.zoom_factor.tooltip"),
        mod_api::SettingSpec::toggle(OPT_ZOOM_SMOOTH, "modernui.setting.zoom_smooth", true)
            .tooltip("modernui.setting.zoom_smooth.tooltip"),
    ];
    for spec in specs {
        let key = spec.key.clone();
        reg.register_setting(spec)
            .map_err(|e| format!("{key}: {e}"))?;
        if key != OPT_BLUR {
            let category = if key.starts_with("zoom_") {
                "modernui.setting.category.zoom"
            } else {
                "modernui.setting.category.window"
            };
            reg.categorize_setting(&key, category)
                .map_err(|e| format!("{key}: {e}"))?;
        }
    }
    Ok(())
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, reg: &mut dyn Registrar, _cx: &RegistrationContext) {
        let mut zoom = KeyRegistration::new(KEY_ZOOM, "key.keyboard.c")
            .context(KeyConflictContext::InGame);
        zoom.label = "modernui.key.zoom".to_owned();
        zoom.category = "key.category.modernui".to_owned();
        reg.register_key_mapping(zoom);
        let _ = register_settings(reg);
    }

    fn screen_transparent_background(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenTransparentBackgroundEvent<'_>,
    ) -> Flow {
        let cfg = Config::read(host);
        if !cfg.blur_screens {
            return Flow::Continue;
        }
        // Requests the game's own menu blur for this frame. When the player has menu blur off
        // or the frame already used its blur budget, keep the vanilla gradient instead.
        if !host.apply_screen_blur() {
            return Flow::Continue;
        }
        let [w, h] = event.batch.size();
        if w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0 {
            event.batch.fill(
                [0.0, 0.0, w, h],
                rules::tint_argb(cfg.tint_opacity),
            );
        }
        Flow::Cancel
    }

    fn framerate_limit(&self, host: &dyn ClientHost, event: &mut FramerateLimitEvent) {
        let cfg = Config::read(host);
        if let Some(limit) = rules::framerate_limit(
            event.focused,
            event.minimized,
            event.limit,
            cfg.inactive_fps,
            cfg.minimized_skip,
        ) {
            event.limit = limit;
        }
    }

    fn zoom(&self, host: &dyn ClientHost, _: &mut ZoomEvent) -> Option<Zoom> {
        if !host.playing() || !host.is_down(MOD_ID, KEY_ZOOM) {
            return None;
        }
        let cfg = Config::read(host);
        if !cfg.zoom_enabled {
            return None;
        }
        Some(Zoom {
            factor: cfg.zoom_factor,
            smooth: cfg.zoom_smooth,
            turn: 1.0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_are_valid() {
        for spec in [
            mod_api::SettingSpec::range(OPT_TINT, "l", 0.0, 0.8, 0.05, 0.35),
            mod_api::SettingSpec::range(OPT_INACTIVE_FPS, "l", 5.0, 120.0, 5.0, 30.0),
            mod_api::SettingSpec::range(OPT_ZOOM_FACTOR, "l", 2.0, 8.0, 0.5, 4.0),
            mod_api::SettingSpec::toggle(OPT_BLUR, "l", true),
        ] {
            spec.check().unwrap();
        }
    }
}
