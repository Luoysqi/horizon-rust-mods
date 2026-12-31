//! Zoomify (Rust) for Horizon — source-based translation of isXander/Zoomify
//! (LGPL-3.0-or-later, revision 9254ed2): settings defaults, TransitionType curves,
//! Transition/Smooth/Timed interpolators, ZoomHelper state machine and input handling.
#![forbid(unsafe_code)]

mod rules;

use mod_api::{
    ClientHost, ClientTickPostEvent, ComputeHandFovEvent, Flow, GuiLayerPreEvent, Hooks,
    KeyConflictContext, KeyRegistration, MouseScrollingEvent, Registrar, RegistrationContext, Zoom,
    ZoomEvent,
};
use rules::{HelperState, Transition};
use std::sync::Mutex;

const MOD_ID: &str = "zoomify";
const KEY_ZOOM: &str = "zoom";
const KEY_SECONDARY: &str = "secondary_zoom";
const KEY_SCROLL_IN: &str = "zoom_in";
const KEY_SCROLL_OUT: &str = "zoom_out";

const OPT_INITIAL_ZOOM: &str = "behaviour.initial_zoom";
const OPT_ZOOM_IN_TIME: &str = "behaviour.zoom_in_time";
const OPT_ZOOM_OUT_TIME: &str = "behaviour.zoom_out_time";
const OPT_ZOOM_IN_TRANSITION: &str = "behaviour.zoom_in_transition";
const OPT_ZOOM_OUT_TRANSITION: &str = "behaviour.zoom_out_transition";
const OPT_AFFECT_HAND_FOV: &str = "behaviour.affect_hand_fov";
const OPT_RETAIN_STEPS: &str = "scrolling.retain_zoom_steps";
const OPT_SCROLL_ZOOM: &str = "scrolling.scroll_zoom";
const OPT_SCROLL_STEPS: &str = "scrolling.scroll_step_count";
const OPT_ZOOM_PER_STEP: &str = "scrolling.zoom_per_step";
const OPT_SCROLL_SMOOTHNESS: &str = "scrolling.scroll_zoom_smoothness";
const OPT_KEY_ZOOM_BEHAVIOUR: &str = "controls.zoom_key_behaviour";
const OPT_KEYBIND_SCROLLING: &str = "controls.keybind_scrolling";
const OPT_RELATIVE_SENSITIVITY: &str = "controls.relative_sensitivity";
const OPT_SECONDARY_AMOUNT: &str = "secondary.zoom_amount";
const OPT_SECONDARY_IN_TIME: &str = "secondary.zoom_in_time";
const OPT_SECONDARY_OUT_TIME: &str = "secondary.zoom_out_time";
const OPT_SECONDARY_HIDE_HUD: &str = "secondary.hide_hud";

const TRANSITION_OPTIONS: [&str; rules::TRANSITIONS] = [
    "zoomify.transition.instant", "zoomify.transition.linear",
    "zoomify.transition.ease_in_sine", "zoomify.transition.ease_out_sine", "zoomify.transition.ease_in_out_sine",
    "zoomify.transition.ease_in_quad", "zoomify.transition.ease_out_quad", "zoomify.transition.ease_in_out_quad",
    "zoomify.transition.ease_in_cubic", "zoomify.transition.ease_out_cubic", "zoomify.transition.ease_in_out_cubic",
    "zoomify.transition.ease_in_exp", "zoomify.transition.ease_out_exp", "zoomify.transition.ease_in_out_exp",
];

#[derive(Clone, Debug)]
struct Config {
    initial_zoom: i32,
    zoom_in_time: f64,
    zoom_out_time: f64,
    zoom_in_transition: Transition,
    zoom_out_transition: Transition,
    affect_hand_fov: bool,
    retain_zoom_steps: bool,
    scroll_zoom: bool,
    scroll_step_count: i32,
    zoom_per_step: i32,
    scroll_zoom_smoothness: i32,
    zoom_key_toggle: bool,
    keybind_scrolling: bool,
    relative_sensitivity: i32,
    secondary_amount: i32,
    secondary_in_time: f64,
    secondary_out_time: f64,
    secondary_hide_hud: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            initial_zoom: 4,
            zoom_in_time: 1.0,
            zoom_out_time: 0.5,
            zoom_in_transition: Transition::EaseOutExponential,
            zoom_out_transition: Transition::EaseOutExponential,
            affect_hand_fov: true,
            retain_zoom_steps: false,
            scroll_zoom: true,
            scroll_step_count: 10,
            zoom_per_step: 150,
            scroll_zoom_smoothness: 70,
            zoom_key_toggle: false,
            keybind_scrolling: false,
            relative_sensitivity: 100,
            secondary_amount: 4,
            secondary_in_time: 10.0,
            secondary_out_time: 1.0,
            secondary_hide_hud: true,
        }
    }
}
impl Config {
    fn read(host: &dyn ClientHost) -> Self {
        let d = Self::default();
        let f = |k: &str, fb: f64| host.setting_f64(k).unwrap_or(fb);
        let b = |k: &str, fb: bool| host.setting_bool(k).unwrap_or(fb);
        let i = |k: &str, fb: i32, lo: i32, hi: i32| host.setting_f64(k).map(|v| if v.is_finite() { v.round() as i32 } else { fb }).unwrap_or(fb).clamp(lo, hi);
        Self {
            initial_zoom: i(OPT_INITIAL_ZOOM, d.initial_zoom, 1, 10),
            zoom_in_time: f(OPT_ZOOM_IN_TIME, d.zoom_in_time).clamp(0.0, 10.0),
            zoom_out_time: f(OPT_ZOOM_OUT_TIME, d.zoom_out_time).clamp(0.0, 10.0),
            zoom_in_transition: Transition::from_choice(host.setting_choice(OPT_ZOOM_IN_TRANSITION).unwrap_or(12)),
            zoom_out_transition: Transition::from_choice(host.setting_choice(OPT_ZOOM_OUT_TRANSITION).unwrap_or(12)),
            affect_hand_fov: b(OPT_AFFECT_HAND_FOV, d.affect_hand_fov),
            retain_zoom_steps: b(OPT_RETAIN_STEPS, d.retain_zoom_steps),
            scroll_zoom: b(OPT_SCROLL_ZOOM, d.scroll_zoom),
            scroll_step_count: i(OPT_SCROLL_STEPS, d.scroll_step_count, 0, 20),
            zoom_per_step: i(OPT_ZOOM_PER_STEP, d.zoom_per_step, 100, 200),
            scroll_zoom_smoothness: i(OPT_SCROLL_SMOOTHNESS, d.scroll_zoom_smoothness, 0, 100),
            zoom_key_toggle: host.setting_choice(OPT_KEY_ZOOM_BEHAVIOUR).unwrap_or(0) == 1,
            keybind_scrolling: b(OPT_KEYBIND_SCROLLING, d.keybind_scrolling),
            relative_sensitivity: i(OPT_RELATIVE_SENSITIVITY, d.relative_sensitivity, 0, 150),
            secondary_amount: i(OPT_SECONDARY_AMOUNT, d.secondary_amount, 1, 50),
            secondary_in_time: f(OPT_SECONDARY_IN_TIME, d.secondary_in_time).clamp(0.0, 60.0),
            secondary_out_time: f(OPT_SECONDARY_OUT_TIME, d.secondary_out_time).clamp(0.0, 60.0),
            secondary_hide_hud: b(OPT_SECONDARY_HIDE_HUD, d.secondary_hide_hud),
        }
    }
}

struct ZoomState {
    regular: HelperState,
    secondary: HelperState,
    zooming: bool,
    zoom_toggle: bool,
    secondary_zooming: bool,
    scroll_steps: i32,
    built: Option<(i32, f64, f64, Transition, Transition, i32, i32, f64, f64)>,
}
impl Default for ZoomState {
    fn default() -> Self {
        Self {
            regular: HelperState::regular(Transition::EaseOutExponential, Transition::EaseOutExponential, 1.0, 0.5, 70),
            secondary: HelperState::secondary(10.0, 1.0),
            zooming: false, zoom_toggle: false, secondary_zooming: false, scroll_steps: 0, built: None,
        }
    }
}
impl ZoomState {
    fn sync(&mut self, cfg: &Config) {
        let key = (cfg.initial_zoom, cfg.zoom_in_time, cfg.zoom_out_time, cfg.zoom_in_transition, cfg.zoom_out_transition,
            cfg.scroll_step_count, cfg.scroll_zoom_smoothness, cfg.secondary_in_time, cfg.secondary_out_time);
        if self.built != Some(key) {
            self.regular.replace_regular(cfg.zoom_in_transition, cfg.zoom_out_transition, cfg.zoom_in_time, cfg.zoom_out_time, cfg.scroll_zoom_smoothness);
            self.secondary.replace_secondary(cfg.secondary_in_time, cfg.secondary_out_time);
            self.built = Some(key);
        }
    }
    fn tick(&mut self, playing: bool, hold: bool, toggle_click: bool, secondary_click: bool, key_scroll_in: bool, key_scroll_out: bool, cfg: &Config) {
        self.sync(cfg);
        if cfg.zoom_key_toggle {
            if toggle_click && playing { self.zoom_toggle = !self.zoom_toggle; }
            self.zooming = playing && self.zoom_toggle;
        } else {
            self.zooming = playing && hold;
        }
        if secondary_click && playing { self.secondary_zooming = !self.secondary_zooming; }
        let max = cfg.scroll_step_count;
        if cfg.keybind_scrolling {
            if key_scroll_in { self.scroll_steps += 1; }
            if key_scroll_out { self.scroll_steps -= 1; }
            self.scroll_steps = rules::clamp_scroll(self.scroll_steps, cfg.initial_zoom, cfg.zoom_per_step, max);
        }
        let dt = 0.05;
        self.regular.tick(self.zooming, self.scroll_steps, max, dt);
        self.secondary.tick(self.secondary_zooming, self.scroll_steps, 0, dt);
        if !self.zooming {
            if !cfg.retain_zoom_steps { self.scroll_steps = 0; }
            self.regular.reset();
        }
    }
    fn scroll(&mut self, delta: i32, cfg: &Config) {
        if delta == 0 { return; }
        self.scroll_steps = rules::clamp_scroll(self.scroll_steps + delta.signum(), cfg.initial_zoom, cfg.zoom_per_step, cfg.scroll_step_count);
    }
    fn divisor(&mut self, cfg: &Config) -> f64 {
        let main = self.regular.get_zoom_divisor(cfg.initial_zoom, cfg.zoom_per_step, cfg.scroll_step_count);
        let sec = self.secondary.get_zoom_divisor(cfg.secondary_amount, 100, 0);
        (main * sec).clamp(1.0, 500.0)
    }
}
#[derive(Default)]
struct Mod { state: Mutex<ZoomState> }
fn lock(s: &Mutex<ZoomState>) -> std::sync::MutexGuard<'_, ZoomState> { s.lock().unwrap_or_else(|p| p.into_inner()) }

fn register_settings(reg: &mut dyn Registrar) -> Result<(), String> {
    let specs = [
        mod_api::SettingSpec::range(OPT_INITIAL_ZOOM, "zoomify.setting.initial_zoom", 1.0, 10.0, 1.0, 4.0),
        mod_api::SettingSpec::range(OPT_ZOOM_IN_TIME, "zoomify.setting.zoom_in_time", 0.1, 5.0, 0.1, 1.0),
        mod_api::SettingSpec::range(OPT_ZOOM_OUT_TIME, "zoomify.setting.zoom_out_time", 0.1, 5.0, 0.1, 0.5),
        mod_api::SettingSpec::choice(OPT_ZOOM_IN_TRANSITION, "zoomify.setting.zoom_in_transition", TRANSITION_OPTIONS, 12),
        mod_api::SettingSpec::choice(OPT_ZOOM_OUT_TRANSITION, "zoomify.setting.zoom_out_transition", TRANSITION_OPTIONS, 12),
        mod_api::SettingSpec::toggle(OPT_AFFECT_HAND_FOV, "zoomify.setting.affect_hand_fov", true),
        mod_api::SettingSpec::toggle(OPT_RETAIN_STEPS, "zoomify.setting.retain_steps", false),
        mod_api::SettingSpec::toggle(OPT_SCROLL_ZOOM, "zoomify.setting.scroll_zoom", true),
        mod_api::SettingSpec::range(OPT_SCROLL_STEPS, "zoomify.setting.scroll_steps", 3.0, 20.0, 1.0, 10.0),
        mod_api::SettingSpec::range(OPT_ZOOM_PER_STEP, "zoomify.setting.zoom_per_step", 110.0, 200.0, 10.0, 150.0),
        mod_api::SettingSpec::range(OPT_SCROLL_SMOOTHNESS, "zoomify.setting.scroll_smoothness", 0.0, 100.0, 1.0, 70.0),
        mod_api::SettingSpec::choice(OPT_KEY_ZOOM_BEHAVIOUR, "zoomify.setting.zoom_key_behaviour", ["Hold", "Toggle"], 0),
        mod_api::SettingSpec::toggle(OPT_KEYBIND_SCROLLING, "zoomify.setting.keybind_scrolling", false),
        mod_api::SettingSpec::range(OPT_RELATIVE_SENSITIVITY, "zoomify.setting.relative_sensitivity", 0.0, 150.0, 10.0, 100.0),
        mod_api::SettingSpec::range(OPT_SECONDARY_AMOUNT, "zoomify.setting.secondary_amount", 2.0, 10.0, 1.0, 4.0),
        mod_api::SettingSpec::range(OPT_SECONDARY_IN_TIME, "zoomify.setting.secondary_in_time", 6.0, 30.0, 2.0, 10.0),
        mod_api::SettingSpec::range(OPT_SECONDARY_OUT_TIME, "zoomify.setting.secondary_out_time", 0.0, 5.0, 0.25, 1.0),
        mod_api::SettingSpec::toggle(OPT_SECONDARY_HIDE_HUD, "zoomify.setting.secondary_hide_hud", true),
    ];
    for spec in specs {
        let key = spec.key.clone();
        reg.register_setting(spec).map_err(|e| format!("{key}: {e}"))?;
        let category = if key.starts_with("scrolling.") { "zoomify.setting.category.scrolling" }
            else if key.starts_with("controls.") { "zoomify.setting.category.controls" }
            else if key.starts_with("secondary.") { "zoomify.setting.category.secondary" }
            else { "zoomify.setting.category.behaviour" };
        reg.categorize_setting(&key, category).map_err(|e| format!("{key}: {e}"))?;
    }
    Ok(())
}
fn key(id: &str, default_key: &str, label: &str) -> KeyRegistration {
    let mut b = KeyRegistration::new(id, default_key).context(KeyConflictContext::InGame);
    b.label = label.to_owned();
    b.category = "key.category.zoomify.category".to_owned();
    b
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, reg: &mut dyn Registrar, _cx: &RegistrationContext) {
        reg.register_key_mapping(key(KEY_ZOOM, "key.keyboard.c", "zoomify.key.zoom"));
        reg.register_key_mapping(key(KEY_SECONDARY, "key.keyboard.f6", "zoomify.key.zoom.secondary"));
        reg.register_key_mapping(key(KEY_SCROLL_IN, "key.keyboard.unknown", "zoomify.key.zoom.in"));
        reg.register_key_mapping(key(KEY_SCROLL_OUT, "key.keyboard.unknown", "zoomify.key.zoom.out"));
        let _ = register_settings(reg);
    }
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let cfg = Config::read(host);
        let playing = host.playing();
        let hold = host.is_down(MOD_ID, KEY_ZOOM);
        let toggle = host.consume_click(MOD_ID, KEY_ZOOM);
        let secondary = host.consume_click(MOD_ID, KEY_SECONDARY);
        let scroll_in = host.consume_click(MOD_ID, KEY_SCROLL_IN);
        let scroll_out = host.consume_click(MOD_ID, KEY_SCROLL_OUT);
        let mut st = lock(&self.state);
        st.tick(playing, hold, toggle, secondary, scroll_in, scroll_out, &cfg);
    }
    fn mouse_scrolling(&self, host: &mut dyn ClientHost, event: &mut MouseScrollingEvent) -> Flow {
        if !host.playing() || event.buttons[0] || event.buttons[1] || event.buttons[2] { return Flow::Continue; }
        let cfg = Config::read(host);
        let st = lock(&self.state);
        if !cfg.scroll_zoom || cfg.keybind_scrolling || !st.zooming { return Flow::Continue; }
        drop(st);
        let acc = event.accumulated[0].saturating_add(event.accumulated[1]);
        let cont = event.scroll[0] + event.scroll[1];
        let delta = rules::wheel_direction(acc, cont);
        if delta == 0 { return Flow::Continue; }
        let mut st = lock(&self.state);
        st.scroll(delta, &cfg);
        Flow::Cancel
    }
    fn zoom(&self, host: &dyn ClientHost, _: &mut ZoomEvent) -> Option<Zoom> {
        let cfg = Config::read(host);
        let mut st = lock(&self.state);
        let divisor = st.divisor(&cfg);
        if divisor <= 1.001 { return None; }
        Some(Zoom { factor: divisor as f32, smooth: false, turn: rules::turn_scale(divisor, cfg.relative_sensitivity) as f32 })
    }
    fn compute_hand_fov(&self, host: &dyn ClientHost, event: &mut ComputeHandFovEvent) {
        if !Config::read(host).affect_hand_fov { return; }
        let cfg = Config::read(host);
        let mut st = lock(&self.state);
        let d = st.divisor(&cfg);
        if d > 1.001 { event.degrees = (event.degrees as f64 / d).clamp(1.0, 179.0) as f32; }
    }
    fn gui_layer_pre(&self, host: &dyn ClientHost, _: &mut GuiLayerPreEvent<'_>) -> Flow {
        let cfg = Config::read(host);
        if !cfg.secondary_hide_hud { return Flow::Continue; }
        let mut st = lock(&self.state);
        if st.secondary_zooming && st.secondary.get_zoom_divisor(cfg.secondary_amount, 100, 0) > 1.001 { Flow::Cancel } else { Flow::Continue }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_settings_are_valid() {
        for spec in [
            mod_api::SettingSpec::range(OPT_INITIAL_ZOOM, "l", 1.0, 10.0, 1.0, 4.0),
            mod_api::SettingSpec::range(OPT_SCROLL_STEPS, "l", 3.0, 20.0, 1.0, 10.0),
            mod_api::SettingSpec::range(OPT_ZOOM_PER_STEP, "l", 110.0, 200.0, 10.0, 150.0),
            mod_api::SettingSpec::choice(OPT_ZOOM_IN_TRANSITION, "l", TRANSITION_OPTIONS, 12),
            mod_api::SettingSpec::choice(OPT_KEY_ZOOM_BEHAVIOUR, "l", ["Hold", "Toggle"], 0),
        ] { spec.check().unwrap(); }
    }
    #[test]
    fn defaults_match_zoomify_settings() {
        let c = Config::default();
        assert_eq!(c.initial_zoom, 4);
        assert_eq!(c.zoom_per_step, 150);
        assert_eq!(c.scroll_zoom_smoothness, 70);
        assert_eq!(c.relative_sensitivity, 100);
        assert_eq!(c.secondary_in_time, 10.0);
        assert!(c.affect_hand_fov);
    }
}
