//! Zoomify (Rust) for Horizon: configurable zoom built on the typed `zoom` hook.
#![forbid(unsafe_code)]

mod rules;

use mod_api::{
    ClientHost, ClientTickPostEvent, ComputeHandFovEvent, Flow, GuiLayerPreEvent, Hooks,
    KeyConflictContext, KeyRegistration, MouseScrollingEvent, Registrar, RegistrationContext, Zoom,
    ZoomEvent,
};
use rules::{Ease, Transition};
use std::sync::Mutex;

const MOD_ID: &str = "zoomify";
const KEY_ZOOM: &str = "zoom";
const KEY_ZOOM_TOGGLE: &str = "zoom_toggle";
const KEY_SECONDARY: &str = "secondary_zoom";

const OPT_INITIAL_ZOOM: &str = "behaviour.initial_zoom";
const OPT_ZOOM_IN_TIME: &str = "behaviour.zoom_in_time";
const OPT_ZOOM_OUT_TIME: &str = "behaviour.zoom_out_time";
const OPT_ZOOM_IN_TRANSITION: &str = "behaviour.zoom_in_transition";
const OPT_ZOOM_OUT_TRANSITION: &str = "behaviour.zoom_out_transition";
const OPT_AFFECT_HAND_FOV: &str = "behaviour.affect_hand_fov";
const OPT_SCROLL_ZOOM: &str = "scrolling.scroll_zoom";
const OPT_SCROLL_STEPS: &str = "scrolling.scroll_step_count";
const OPT_ZOOM_PER_STEP: &str = "scrolling.zoom_per_step";
const OPT_RETAIN_STEPS: &str = "scrolling.retain_zoom_steps";
const OPT_RELATIVE_SENSITIVITY: &str = "controls.relative_sensitivity";
const OPT_SECONDARY_AMOUNT: &str = "secondary.zoom_amount";
const OPT_SECONDARY_IN_TIME: &str = "secondary.zoom_in_time";
const OPT_SECONDARY_OUT_TIME: &str = "secondary.zoom_out_time";
const OPT_SECONDARY_HIDE_HUD: &str = "secondary.hide_hud";

const TRANSITION_OPTIONS: [&str; rules::TRANSITIONS] = [
    "zoomify.transition.instant",
    "zoomify.transition.linear",
    "zoomify.transition.ease_in_sine",
    "zoomify.transition.ease_out_sine",
    "zoomify.transition.ease_in_out_sine",
    "zoomify.transition.ease_in_quad",
    "zoomify.transition.ease_out_quad",
    "zoomify.transition.ease_in_out_quad",
    "zoomify.transition.ease_in_cubic",
    "zoomify.transition.ease_out_cubic",
    "zoomify.transition.ease_in_out_cubic",
    "zoomify.transition.ease_in_exp",
    "zoomify.transition.ease_out_exp",
    "zoomify.transition.ease_in_out_exp",
];

#[derive(Clone, Debug)]
struct Config {
    initial_zoom: f32,
    zoom_in_time: f32,
    zoom_out_time: f32,
    zoom_in_transition: Transition,
    zoom_out_transition: Transition,
    affect_hand_fov: bool,
    scroll_zoom: bool,
    scroll_steps: i32,
    zoom_per_step: f32,
    retain_steps: bool,
    relative_sensitivity: bool,
    secondary_amount: f32,
    secondary_in_time: f32,
    secondary_out_time: f32,
    secondary_hide_hud: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            // Defaults match ZoomifySettings.kt in the upstream LGPL-3.0 source.
            initial_zoom: 4.0,
            zoom_in_time: 1.0,
            zoom_out_time: 0.5,
            zoom_in_transition: Transition::EaseOutExponential,
            zoom_out_transition: Transition::EaseOutExponential,
            affect_hand_fov: true,
            scroll_zoom: true,
            scroll_steps: 10,
            zoom_per_step: 1.5,
            retain_steps: false,
            relative_sensitivity: true,
            secondary_amount: 4.0,
            secondary_in_time: 10.0,
            secondary_out_time: 1.0,
            secondary_hide_hud: true,
        }
    }
}

impl Config {
    fn read(host: &dyn ClientHost) -> Self {
        let d = Self::default();
        let f64_or = |key: &str, fallback: f64| host.setting_f64(key).unwrap_or(fallback);
        Self {
            initial_zoom: rules::finite_clamp(
                f64_or(OPT_INITIAL_ZOOM, d.initial_zoom as f64) as f32,
                1.0,
                50.0,
            ),
            zoom_in_time: rules::finite_clamp(
                f64_or(OPT_ZOOM_IN_TIME, d.zoom_in_time as f64) as f32,
                0.0,
                10.0,
            ),
            zoom_out_time: rules::finite_clamp(
                f64_or(OPT_ZOOM_OUT_TIME, d.zoom_out_time as f64) as f32,
                0.0,
                10.0,
            ),
            zoom_in_transition: Transition::from_choice(
                host.setting_choice(OPT_ZOOM_IN_TRANSITION).unwrap_or(4),
            ),
            zoom_out_transition: Transition::from_choice(
                host.setting_choice(OPT_ZOOM_OUT_TRANSITION).unwrap_or(4),
            ),
            affect_hand_fov: host
                .setting_bool(OPT_AFFECT_HAND_FOV)
                .unwrap_or(d.affect_hand_fov),
            scroll_zoom: host
                .setting_bool(OPT_SCROLL_ZOOM)
                .unwrap_or(d.scroll_zoom),
            scroll_steps: host
                .setting_f64(OPT_SCROLL_STEPS)
                .map(|v| {
                    if v.is_finite() {
                        v.round() as i32
                    } else {
                        d.scroll_steps
                    }
                })
                .unwrap_or(d.scroll_steps)
                .clamp(0, 10),
            zoom_per_step: rules::finite_clamp(
                f64_or(OPT_ZOOM_PER_STEP, d.zoom_per_step as f64) as f32,
                1.0,
                2.0,
            ),
            retain_steps: host
                .setting_bool(OPT_RETAIN_STEPS)
                .unwrap_or(d.retain_steps),
            relative_sensitivity: host
                .setting_bool(OPT_RELATIVE_SENSITIVITY)
                .unwrap_or(d.relative_sensitivity),
            secondary_amount: rules::finite_clamp(
                f64_or(OPT_SECONDARY_AMOUNT, d.secondary_amount as f64) as f32,
                1.0,
                50.0,
            ),
            secondary_in_time: rules::finite_clamp(
                f64_or(OPT_SECONDARY_IN_TIME, d.secondary_in_time as f64) as f32,
                0.0,
                10.0,
            ),
            secondary_out_time: rules::finite_clamp(
                f64_or(OPT_SECONDARY_OUT_TIME, d.secondary_out_time as f64) as f32,
                0.0,
                10.0,
            ),
            secondary_hide_hud: host
                .setting_bool(OPT_SECONDARY_HIDE_HUD)
                .unwrap_or(d.secondary_hide_hud),
        }
    }

    fn main_target(&self, scroll_steps: i32) -> f32 {
        rules::scroll_factor(self.initial_zoom, self.zoom_per_step, scroll_steps)
    }
}

#[derive(Debug)]
struct ZoomState {
    ease: Ease,
    hold_down: bool,
    toggle_active: bool,
    secondary_active: bool,
    scroll_steps: i32,
    was_zoomed: bool,
    last_secondary: bool,
}

impl Default for ZoomState {
    fn default() -> Self {
        Self {
            ease: Ease::default(),
            hold_down: false,
            toggle_active: false,
            secondary_active: false,
            scroll_steps: 0,
            was_zoomed: false,
            last_secondary: false,
        }
    }
}

impl ZoomState {
    fn factor(&self) -> f32 {
        self.ease.value()
    }

    fn active(&self) -> bool {
        self.hold_down || self.toggle_active || self.secondary_active
    }

    fn target(&self, cfg: &Config) -> f32 {
        if self.secondary_active {
            rules::clamp_factor(cfg.secondary_amount)
        } else {
            cfg.main_target(self.scroll_steps)
        }
    }

    /// Advances one tick from the current inputs and settings.
    fn tick(
        &mut self,
        playing: bool,
        hold: bool,
        toggle_clicked: bool,
        secondary_clicked: bool,
        cfg: &Config,
    ) {
        if !playing {
            self.hold_down = false;
            self.toggle_active = false;
            self.secondary_active = false;
        } else {
            self.hold_down = hold;
            if toggle_clicked {
                self.toggle_active = !self.toggle_active;
            }
            if secondary_clicked {
                self.secondary_active = !self.secondary_active;
            }
        }

        let active = self.active();
        let target = self.target(cfg);
        if active {
            let secondary = self.secondary_active;
            let direction_in = target >= self.factor();
            if !self.was_zoomed || secondary != self.last_secondary {
                let (seconds, transition) = if secondary {
                    (cfg.secondary_in_time, cfg.zoom_in_transition)
                } else if direction_in {
                    (cfg.zoom_in_time, cfg.zoom_in_transition)
                } else {
                    (cfg.zoom_out_time, cfg.zoom_out_transition)
                };
                self.ease.retarget(self.factor(), target, seconds, transition);
            } else if (self.ease.to - target).abs() > 0.0001 {
                let (seconds, transition) = if direction_in {
                    (cfg.zoom_in_time, cfg.zoom_in_transition)
                } else {
                    (cfg.zoom_out_time, cfg.zoom_out_transition)
                };
                self.ease.retarget(self.factor(), target, seconds, transition);
            }
            self.was_zoomed = true;
            self.last_secondary = secondary;
        } else if self.was_zoomed {
            self.ease.retarget(
                self.factor(),
                1.0,
                cfg.zoom_out_time,
                cfg.zoom_out_transition,
            );
            self.was_zoomed = false;
            self.last_secondary = false;
            if !cfg.retain_steps {
                self.scroll_steps = 0;
            }
        }
        self.ease.tick();
    }

    fn apply_scroll(&mut self, delta: i32, cfg: &Config) -> bool {
        if !self.active() || self.secondary_active || !cfg.scroll_zoom || cfg.scroll_steps == 0 {
            return false;
        }
        let next = rules::apply_scroll(self.scroll_steps, delta, cfg.scroll_steps);
        if next == self.scroll_steps {
            return false;
        }
        self.scroll_steps = next;
        let target = cfg.main_target(next);
        let direction_in = target >= self.factor();
        let (seconds, transition) = if direction_in {
            (cfg.zoom_in_time, cfg.zoom_in_transition)
        } else {
            (cfg.zoom_out_time, cfg.zoom_out_transition)
        };
        self.ease.retarget(self.factor(), target, seconds, transition);
        true
    }
}

#[derive(Default)]
struct Mod {
    state: Mutex<ZoomState>,
}

fn lock_state(state: &Mutex<ZoomState>) -> std::sync::MutexGuard<'_, ZoomState> {
    state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn register_settings(reg: &mut dyn Registrar) -> Result<(), String> {
    let mut specs = Vec::new();
    specs.push(
        mod_api::SettingSpec::range(
            OPT_INITIAL_ZOOM,
            "zoomify.setting.initial_zoom",
            1.5,
            20.0,
            0.5,
            4.0,
        )
        .tooltip("zoomify.setting.initial_zoom.tooltip"),
    );
    specs.push(
        mod_api::SettingSpec::range(
            OPT_ZOOM_IN_TIME,
            "zoomify.setting.zoom_in_time",
            0.0,
            10.0,
            0.05,
            1.0,
        )
        .tooltip("zoomify.setting.zoom_in_time.tooltip"),
    );
    specs.push(
        mod_api::SettingSpec::range(
            OPT_ZOOM_OUT_TIME,
            "zoomify.setting.zoom_out_time",
            0.0,
            10.0,
            0.05,
            0.5,
        )
        .tooltip("zoomify.setting.zoom_out_time.tooltip"),
    );
    specs.push(
        mod_api::SettingSpec::choice(
            OPT_ZOOM_IN_TRANSITION,
            "zoomify.setting.zoom_in_transition",
            TRANSITION_OPTIONS,
            12,
        )
        .tooltip("zoomify.setting.transition.tooltip"),
    );
    specs.push(
        mod_api::SettingSpec::choice(
            OPT_ZOOM_OUT_TRANSITION,
            "zoomify.setting.zoom_out_transition",
            TRANSITION_OPTIONS,
            12,
        )
        .tooltip("zoomify.setting.transition.tooltip"),
    );
    specs.push(
        mod_api::SettingSpec::toggle(OPT_AFFECT_HAND_FOV, "zoomify.setting.affect_hand_fov", true)
            .tooltip("zoomify.setting.affect_hand_fov.tooltip"),
    );
    specs.push(
        mod_api::SettingSpec::toggle(OPT_SCROLL_ZOOM, "zoomify.setting.scroll_zoom", true)
            .tooltip("zoomify.setting.scroll_zoom.tooltip"),
    );
    specs.push(
        mod_api::SettingSpec::range(
            OPT_SCROLL_STEPS,
            "zoomify.setting.scroll_steps",
            0.0,
            10.0,
            1.0,
            10.0,
        )
        .tooltip("zoomify.setting.scroll_steps.tooltip"),
    );
    specs.push(
        mod_api::SettingSpec::range(
            OPT_ZOOM_PER_STEP,
            "zoomify.setting.zoom_per_step",
            1.05,
            3.0,
            0.05,
            1.5,
        )
        .tooltip("zoomify.setting.zoom_per_step.tooltip"),
    );
    specs.push(
        mod_api::SettingSpec::toggle(OPT_RETAIN_STEPS, "zoomify.setting.retain_steps", false)
            .tooltip("zoomify.setting.retain_steps.tooltip"),
    );
    specs.push(
        mod_api::SettingSpec::toggle(
            OPT_RELATIVE_SENSITIVITY,
            "zoomify.setting.relative_sensitivity",
            true,
        )
        .tooltip("zoomify.setting.relative_sensitivity.tooltip"),
    );
    specs.push(
        mod_api::SettingSpec::range(
            OPT_SECONDARY_AMOUNT,
            "zoomify.setting.secondary_amount",
            1.0,
            50.0,
            1.0,
            4.0,
        )
        .tooltip("zoomify.setting.secondary_amount.tooltip"),
    );
    specs.push(
        mod_api::SettingSpec::range(
            OPT_SECONDARY_IN_TIME,
            "zoomify.setting.secondary_in_time",
            0.0,
            30.0,
            0.05,
            10.0,
        )
        .tooltip("zoomify.setting.zoom_time.tooltip"),
    );
    specs.push(
        mod_api::SettingSpec::range(
            OPT_SECONDARY_OUT_TIME,
            "zoomify.setting.secondary_out_time",
            0.0,
            30.0,
            0.05,
            1.0,
        )
        .tooltip("zoomify.setting.zoom_time.tooltip"),
    );
    specs.push(
        mod_api::SettingSpec::toggle(
            OPT_SECONDARY_HIDE_HUD,
            "zoomify.setting.secondary_hide_hud",
            true,
        )
        .tooltip("zoomify.setting.secondary_hide_hud.tooltip"),
    );
    for spec in specs {
        let key = spec.key.clone();
        reg.register_setting(spec)
            .map_err(|e| format!("{key}: {e}"))?;
        let category = if key.starts_with("scrolling.") {
            "zoomify.setting.category.scrolling"
        } else if key.starts_with("controls.") {
            "zoomify.setting.category.controls"
        } else if key.starts_with("secondary.") {
            "zoomify.setting.category.secondary"
        } else {
            "zoomify.setting.category.behaviour"
        };
        reg.categorize_setting(&key, category)
            .map_err(|e| format!("{key}: {e}"))?;
    }
    Ok(())
}

fn key(id: &str, default_key: &str, label: &str) -> KeyRegistration {
    let mut binding = KeyRegistration::new(id, default_key).context(KeyConflictContext::InGame);
    binding.label = label.to_owned();
    binding.category = "key.category.zoomify.category".to_owned();
    binding
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, reg: &mut dyn Registrar, _cx: &RegistrationContext) {
        reg.register_key_mapping(key(KEY_ZOOM, "key.keyboard.c", "zoomify.key.zoom"));
        reg.register_key_mapping(key(
            KEY_ZOOM_TOGGLE,
            "key.keyboard.unknown",
            "zoomify.key.zoom_toggle",
        ));
        reg.register_key_mapping(key(
            KEY_SECONDARY,
            "key.keyboard.unknown",
            "zoomify.key.zoom.secondary",
        ));
        let _ = register_settings(reg);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let cfg = Config::read(host);
        let playing = host.playing();
        let hold = playing && host.is_down(MOD_ID, KEY_ZOOM);
        let toggle = playing && host.consume_click(MOD_ID, KEY_ZOOM_TOGGLE);
        let secondary = playing && host.consume_click(MOD_ID, KEY_SECONDARY);
        let mut state = lock_state(&self.state);
        state.tick(playing, hold, toggle, secondary, &cfg);
    }

    fn mouse_scrolling(&self, host: &mut dyn ClientHost, event: &mut MouseScrollingEvent) -> Flow {
        if !host.playing() || event.buttons[0] || event.buttons[1] || event.buttons[2] {
            return Flow::Continue;
        }
        let delta = rules::wheel_direction(event.accumulated[1], event.scroll[1]);
        if delta == 0 {
            return Flow::Continue;
        }
        let cfg = Config::read(host);
        let mut state = lock_state(&self.state);
        if state.apply_scroll(delta, &cfg) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn zoom(&self, host: &dyn ClientHost, _: &mut ZoomEvent) -> Option<Zoom> {
        let state = lock_state(&self.state);
        let factor = state.factor();
        if factor <= 1.001 {
            return None;
        }
        let cfg = Config::read(host);
        Some(Zoom {
            factor,
            smooth: false,
            turn: rules::turn_scale(factor, cfg.relative_sensitivity),
        })
    }

    fn compute_hand_fov(&self, host: &dyn ClientHost, event: &mut ComputeHandFovEvent) {
        if !Config::read(host).affect_hand_fov {
            return;
        }
        let state = lock_state(&self.state);
        let factor = state.factor();
        if factor > 1.001 {
            event.degrees = (event.degrees / factor).clamp(1.0, 179.0);
        }
    }

    fn gui_layer_pre(&self, host: &dyn ClientHost, _: &mut GuiLayerPreEvent<'_>) -> Flow {
        let cfg = Config::read(host);
        if !cfg.secondary_hide_hud {
            return Flow::Continue;
        }
        let state = lock_state(&self.state);
        if state.secondary_active && state.factor() > 1.001 {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_are_valid() {
        for spec in [
            mod_api::SettingSpec::range(OPT_INITIAL_ZOOM, "l", 1.5, 20.0, 0.5, 4.0),
            mod_api::SettingSpec::range(OPT_SCROLL_STEPS, "l", 0.0, 10.0, 1.0, 5.0),
            mod_api::SettingSpec::range(OPT_SECONDARY_IN_TIME, "l", 0.0, 3.0, 0.05, 0.4),
            mod_api::SettingSpec::choice(OPT_ZOOM_IN_TRANSITION, "l", TRANSITION_OPTIONS, 4),
        ] {
            spec.check().unwrap();
        }
    }

    #[test]
    fn hold_key_zooms_in_and_release_returns_to_normal() {
        let cfg = Config::default();
        let mut state = ZoomState::default();
        for _ in 0..25 {
            state.tick(true, true, false, false, &cfg);
        }
        assert!(state.factor() > 3.9, "factor {}", state.factor());
        for _ in 0..15 {
            state.tick(true, false, false, false, &cfg);
        }
        assert!((state.factor() - 1.0).abs() < 0.01);
    }

    #[test]
    fn toggle_click_alternates_and_screen_open_resets() {
        let cfg = Config::default();
        let mut state = ZoomState::default();
        state.tick(true, false, true, false, &cfg);
        for _ in 0..10 {
            state.tick(true, false, false, false, &cfg);
        }
        assert!(state.toggle_active);
        state.tick(false, false, false, false, &cfg);
        assert!(!state.toggle_active);
        for _ in 0..10 {
            state.tick(false, false, false, false, &cfg);
        }
        assert!((state.factor() - 1.0).abs() < 0.01);
    }

    #[test]
    fn scrolling_changes_main_target_and_clamps() {
        let mut cfg = Config::default();
        cfg.initial_zoom = 4.0;
        cfg.zoom_per_step = 1.5;
        cfg.scroll_steps = 2;
        let mut state = ZoomState::default();
        state.hold_down = true;
        assert!(state.apply_scroll(1, &cfg));
        assert_eq!(state.scroll_steps, 1);
        assert!(state.apply_scroll(1, &cfg));
        assert!(!state.apply_scroll(1, &cfg));
        assert_eq!(state.scroll_steps, 2);
        assert_eq!(state.ease.to, 9.0);
    }

    #[test]
    fn secondary_zoom_uses_its_own_amount() {
        let cfg = Config::default();
        let mut state = ZoomState::default();
        state.tick(true, false, false, true, &cfg);
        for _ in 0..210 {
            state.tick(true, false, false, false, &cfg);
        }
        assert_eq!(state.factor(), 4.0);
        assert!(!state.apply_scroll(1, &cfg));
    }
}
