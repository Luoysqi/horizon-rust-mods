//! Zoomify core rules translated from isXander/Zoomify (LGPL-3.0-or-later, revision 9254ed2):
//! TransitionType.kt, Interpolator.kt, ZoomHelper.kt, ZoomifySettings.kt and Zoomify.kt.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transition {
    Instant,
    Linear,
    EaseInSine,
    EaseOutSine,
    EaseInOutSine,
    EaseInQuad,
    EaseOutQuad,
    EaseInOutQuad,
    EaseInCubic,
    EaseOutCubic,
    EaseInOutCubic,
    EaseInExponential,
    EaseOutExponential,
    EaseInOutExponential,
}

pub const TRANSITIONS: usize = 14;

impl Transition {
    pub fn from_choice(index: u32) -> Self {
        match index {
            1 => Self::Linear,
            2 => Self::EaseInSine,
            3 => Self::EaseOutSine,
            4 => Self::EaseInOutSine,
            5 => Self::EaseInQuad,
            6 => Self::EaseOutQuad,
            7 => Self::EaseInOutQuad,
            8 => Self::EaseInCubic,
            9 => Self::EaseOutCubic,
            10 => Self::EaseInOutCubic,
            11 => Self::EaseInExponential,
            12 => Self::EaseOutExponential,
            13 => Self::EaseInOutExponential,
            _ => Self::Instant,
        }
    }
    pub fn apply(self, t: f64) -> f64 {
        match self {
            Self::Instant | Self::Linear => t,
            Self::EaseInSine => 1.0 - (t * std::f64::consts::FRAC_PI_2).cos(),
            Self::EaseOutSine => (t * std::f64::consts::FRAC_PI_2).sin(),
            Self::EaseInOutSine => -((std::f64::consts::PI * t).cos() - 1.0) / 2.0,
            Self::EaseInQuad => t * t,
            Self::EaseOutQuad => 1.0 - (1.0 - t) * (1.0 - t),
            Self::EaseInOutQuad => if t < 0.5 { 2.0 * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(2) / 2.0 },
            Self::EaseInCubic => t * t * t,
            Self::EaseOutCubic => 1.0 - (1.0 - t).powi(3),
            Self::EaseInOutCubic => if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0 },
            Self::EaseInExponential => {
                if t == 0.0 { 0.0 } else if t == 1.0 { 1.0 }
                else { 2.0_f64.powf(10.0 * t - 1023.0_f64.log2()) - 1.0 / 1023.0 }
            }
            Self::EaseOutExponential => {
                if t == 0.0 { 0.0 } else if t == 1.0 { 1.0 }
                else { 1.0 - 2.0_f64.powf(10.0 - 1023.0_f64.log2() - 10.0 * t) + 1.0 / 1023.0 }
            }
            Self::EaseInOutExponential => {
                if t == 0.0 { 0.0 } else if t == 1.0 { 1.0 }
                else if t < 0.5 { 2.0_f64.powf(20.0 * t - 1023.0_f64.log2()) - 1.0 / 1023.0 }
                else { 1.0 - 2.0_f64.powf(10.0 - 1023.0_f64.log2() - 10.0 * t) + 1.0 / 1023.0 }
            }
        }
    }
    pub fn inverse(self, x: f64) -> Option<f64> {
        let x = x.clamp(0.0, 1.0);
        Some(match self {
            Self::Instant | Self::Linear | Self::EaseInOutSine | Self::EaseInOutQuad | Self::EaseInOutCubic | Self::EaseInOutExponential => return None,
            Self::EaseInSine => (-(x - 1.0)).clamp(-1.0, 1.0).acos() * 2.0 / std::f64::consts::PI,
            Self::EaseOutSine => x.clamp(-1.0, 1.0).asin() * 2.0 / std::f64::consts::PI,
            Self::EaseInQuad => x.sqrt(),
            Self::EaseOutQuad => -( (-(x - 1.0)).max(0.0).sqrt() - 1.0 ),
            Self::EaseInCubic => x.cbrt(),
            Self::EaseOutCubic => -((1.0 - x).cbrt()) + 1.0,
            Self::EaseInExponential => if x == 0.0 { 0.0 } else if x == 1.0 { 1.0 } else { (1023.0 * x + 1.0).ln() / (10.0 * 2.0_f64.ln()) },
            Self::EaseOutExponential => if x == 0.0 { 0.0 } else if x == 1.0 { 1.0 } else {
                let c10 = 10.0 * 2.0_f64.ln();
                let c1203 = 1023.0_f64.ln();
                -((( -( (1023.0 * x - 1024.0) / 1023.0) ).ln() - c10 + c1203) / c10)
            },
        })
    }
    pub fn opposite(self) -> Self {
        match self {
            Self::EaseInSine => Self::EaseOutSine,
            Self::EaseOutSine => Self::EaseInSine,
            Self::EaseInQuad => Self::EaseOutQuad,
            Self::EaseOutQuad => Self::EaseInQuad,
            Self::EaseInCubic => Self::EaseOutCubic,
            Self::EaseOutCubic => Self::EaseInCubic,
            Self::EaseInExponential => Self::EaseOutExponential,
            Self::EaseOutExponential => Self::EaseInExponential,
            other => other,
        }
    }
}

fn lerp(delta: f64, start: f64, end: f64) -> f64 { start + (end - start) * delta }

#[derive(Clone, Debug)]
pub struct TransitionInterpolator {
    pub time_in: f64,
    pub time_out: f64,
    pub transition_in: Transition,
    pub transition_out: Transition,
    active: Transition,
    inactive: Transition,
    prev_target: f64,
    just_swapped: bool,
    going_in: bool,
}
impl TransitionInterpolator {
    pub fn new(tin: Transition, tout: Transition, time_in: f64, time_out: f64) -> Self {
        let mut s = Self { time_in, time_out, transition_in: tin, transition_out: tout,
            active: tin, inactive: tout.opposite(), prev_target: 0.0, just_swapped: false, going_in: true };
        s.active = tin; s.inactive = tout.opposite(); s
    }
    pub fn smooth(&self) -> bool {
        !self.just_swapped && ((self.going_in && self.time_in > 0.0) || (!self.going_in && self.time_out > 0.0)) && self.active != Transition::Instant
    }
    pub fn modify(&self, x: f64) -> f64 { if self.smooth() { self.active.apply(x) } else { x } }
    pub fn modify_prev(&mut self, x: f64) -> f64 {
        if self.just_swapped {
            self.just_swapped = false;
            if let Some(inv) = self.active.inverse(self.inactive.apply(x)) { return inv.clamp(0.0, 1.0); }
        }
        x
    }
    pub fn tick(&mut self, target: f64, current: f64, tick_delta: f64) -> f64 {
        let mut cur = current;
        if target > cur {
            self.active = self.transition_in;
            self.inactive = self.transition_out.opposite();
            if self.prev_target < target {
                if let Some(inv) = self.active.inverse(self.inactive.apply(cur)) {
                    self.just_swapped = true;
                    cur = inv.clamp(0.0, 1.0);
                }
            }
        } else if target < cur {
            self.active = self.transition_out;
            self.inactive = self.transition_in;
            if self.prev_target > target {
                if let Some(inv) = self.active.inverse(self.inactive.apply(cur)) {
                    self.just_swapped = true;
                    cur = inv.clamp(0.0, 1.0);
                }
            }
        }
        self.prev_target = target;
        if self.active == Transition::Instant { return target; }
        if target > cur {
            self.going_in = true;
            cur + (tick_delta / self.time_in).min(target - cur)
        } else if target < cur {
            self.going_in = false;
            cur - (tick_delta / self.time_out).min(cur - target)
        } else {
            self.going_in = true;
            target
        }
    }
}

#[derive(Clone, Debug)]
pub struct SmoothInterpolator {
    pub smoothness: f64,
    going_in: bool,
}
impl SmoothInterpolator {
    pub fn new(smoothness: f64) -> Self { Self { smoothness, going_in: true } }
    pub fn smooth(&self) -> bool { self.smoothness != 1.0 }
    pub fn modify(&self, x: f64) -> f64 { x }
    pub fn tick(&mut self, target: f64, current: f64, tick_delta: f64) -> f64 {
        if !self.smooth() { return target; }
        if target > current {
            self.going_in = true;
            let inc = (target - current) * self.smoothness / 0.05 * tick_delta;
            (current + inc).min(target)
        } else if target < current {
            self.going_in = false;
            let inc = (current - target) * self.smoothness / 0.05 * tick_delta;
            (current - inc).max(target)
        } else { self.going_in = true; target }
    }
}

#[derive(Clone, Debug)]
pub struct TimedInterpolator {
    pub time_in: f64,
    pub time_out: f64,
    going_in: bool,
}
impl TimedInterpolator {
    pub fn new(time_in: f64, time_out: f64) -> Self { Self { time_in, time_out, going_in: true } }
    pub fn smooth(&self) -> bool { (self.going_in && self.time_in > 0.0) || (!self.going_in && self.time_out > 0.0) }
    pub fn modify(&self, x: f64) -> f64 { x }
    pub fn tick(&mut self, target: f64, current: f64, tick_delta: f64) -> f64 {
        if target > current {
            self.going_in = true;
            (current + tick_delta / self.time_in).min(target)
        } else if target < current {
            self.going_in = false;
            (current - tick_delta / self.time_out).max(target)
        } else { self.going_in = true; target }
    }
}

/// ZoomHelper.kt state machine for one initial interpolator + one scroll interpolator.
#[derive(Clone, Debug)]
pub struct HelperState {
    initial: InitialInterp,
    scroll: ScrollInterp,
    prev_initial: f64,
    initial_interp: f64,
    zooming_last: bool,
    prev_scroll: f64,
    scroll_interp: f64,
    last_scroll_tier: i32,
    resetting: bool,
    reset_multiplier: f64,
}
#[derive(Clone, Debug)]
pub enum InitialInterp { Transition(TransitionInterpolator), Timed(TimedInterpolator) }
#[derive(Clone, Debug)]
pub enum ScrollInterp { Instant, Smooth(SmoothInterpolator) }
impl InitialInterp {
    fn smooth(&self) -> bool { match self { Self::Transition(i) => i.smooth(), Self::Timed(i) => i.smooth() } }
    fn modify(&self, x: f64) -> f64 { match self { Self::Transition(i) => i.modify(x), Self::Timed(i) => i.modify(x) } }
    fn modify_prev(&mut self, x: f64) -> f64 { match self { Self::Transition(i) => i.modify_prev(x), Self::Timed(_) => x } }
    fn tick(&mut self, target: f64, cur: f64, dt: f64) -> f64 { match self { Self::Transition(i) => i.tick(target, cur, dt), Self::Timed(i) => i.tick(target, cur, dt) } }
}
impl ScrollInterp {
    fn smooth(&self) -> bool { match self { Self::Instant => false, Self::Smooth(i) => i.smooth() } }
    fn modify(&self, x: f64) -> f64 { match self { Self::Instant => x, Self::Smooth(i) => i.modify(x) } }
    fn tick(&mut self, target: f64, cur: f64, dt: f64) -> f64 { match self { Self::Instant => target, Self::Smooth(i) => i.tick(target, cur, dt) } }
}

impl HelperState {
    pub fn regular(tin: Transition, tout: Transition, time_in: f64, time_out: f64, scroll_smoothness: i32) -> Self {
        let smoothness = lerp(scroll_smoothness.clamp(0, 100) as f64 / 100.0, 1.0, 0.1);
        Self::new(InitialInterp::Transition(TransitionInterpolator::new(tin, tout, time_in, time_out)), ScrollInterp::Smooth(SmoothInterpolator::new(smoothness)))
    }
    pub fn secondary(time_in: f64, time_out: f64) -> Self {
        Self::new(InitialInterp::Timed(TimedInterpolator::new(time_in, time_out)), ScrollInterp::Instant)
    }
    pub fn replace_regular(&mut self, tin: Transition, tout: Transition, time_in: f64, time_out: f64, scroll_smoothness: i32) {
        *self = Self::regular(tin, tout, time_in, time_out, scroll_smoothness);
    }
    pub fn replace_secondary(&mut self, time_in: f64, time_out: f64) {
        *self = Self::secondary(time_in, time_out);
    }
    fn new(initial: InitialInterp, scroll: ScrollInterp) -> Self {
        Self { initial, scroll, prev_initial: 0.0, initial_interp: 0.0, zooming_last: false,
            prev_scroll: 0.0, scroll_interp: 0.0, last_scroll_tier: 0, resetting: false, reset_multiplier: 0.0 }
    }
    pub fn tick(&mut self, zooming: bool, scroll_tiers: i32, max_scroll_tiers: i32, dt: f64) {
        // tickInitial
        if zooming && !self.zooming_last { self.resetting = false; }
        let target_initial = if zooming { 1.0 } else { 0.0 };
        self.prev_initial = self.initial_interp;
        self.initial_interp = self.initial.tick(target_initial, self.initial_interp, dt);
        self.prev_initial = self.initial.modify_prev(self.prev_initial);
        if !self.initial.smooth() { self.prev_initial = self.initial_interp; }
        self.zooming_last = zooming;
        // tickScroll
        if scroll_tiers.abs() > self.last_scroll_tier.abs() { self.resetting = false; }
        let target_scroll = if max_scroll_tiers > 0 { scroll_tiers as f64 / max_scroll_tiers as f64 } else { 0.0 };
        self.prev_scroll = self.scroll_interp;
        self.scroll_interp = self.scroll.tick(target_scroll, self.scroll_interp, dt);
        self.prev_scroll = match &mut self.scroll { ScrollInterp::Smooth(i) => i.modify(self.prev_scroll), _ => self.prev_scroll };
        if !self.initial.smooth() { self.prev_initial = self.initial_interp; }
        self.last_scroll_tier = scroll_tiers;
    }
    fn initial_multiplier(&self, initial_zoom: i32) -> f64 {
        let interp = if self.initial.smooth() { self.initial.modify(self.initial_interp) } else { self.initial_interp };
        let zoomed = if !self.resetting { 1.0 / initial_zoom.max(1) as f64 } else { self.reset_multiplier };
        lerp(interp, 1.0, zoomed)
    }
    /// ZoomHelper.getZoomDivisor(tickDelta=1.0): returns the FOV divisor (zoom factor).
    pub fn get_zoom_divisor(&mut self, initial_zoom: i32, zoom_per_step_percent: i32, max_scroll_tiers: i32) -> f64 {
        let initial_multiplier = self.initial_multiplier(initial_zoom);
        let base_divisor = 1.0 / initial_multiplier.max(1e-9);
        let scroll_t = if self.resetting { 0.0 } else if self.scroll.smooth() { self.scroll.modify(self.scroll_interp) } else { self.scroll_interp };
        let step_multiplier = zoom_per_step_percent as f64 / 100.0;
        let current_step = scroll_t * max_scroll_tiers as f64;
        let raw_divisor = base_divisor * step_multiplier.powf(current_step);
        let final_divisor = raw_divisor.clamp(1.0, 500.0);
        if self.initial_interp == 0.0 && self.scroll_interp == 0.0 { self.resetting = false; }
        if !self.resetting { self.reset_multiplier = 1.0 / final_divisor; }
        final_divisor
    }
    pub fn reset(&mut self) {
        if !self.resetting && self.scroll_interp != 0.0 {
            self.resetting = true;
            self.scroll_interp = 0.0;
            self.prev_scroll = 0.0;
        }
    }
}

pub fn min_scroll_tiers(initial_zoom: i32, zoom_per_step_percent: i32, max_tiers: i32) -> i32 {
    let step = zoom_per_step_percent as f64 / 100.0;
    if step <= 1.0 { return 0; }
    let steps = (initial_zoom.max(1) as f64).log(step).ceil() as i32;
    -steps.clamp(0, max_tiers.max(0))
}
pub fn clamp_scroll(steps: i32, initial_zoom: i32, zoom_per_step_percent: i32, max_tiers: i32) -> i32 {
    steps.clamp(min_scroll_tiers(initial_zoom, zoom_per_step_percent, max_tiers), max_tiers.max(0))
}
/// MouseMixin.applyRelativeSensitivity: sensitivity / Mth.lerp(relativePercent/100, 1, divisor).
pub fn turn_scale(divisor: f64, relative_sensitivity_percent: i32) -> f64 {
    let d = relative_sensitivity_percent.clamp(0, 150) as f64 / 100.0;
    let lerped = lerp(d, 1.0, divisor.max(1.0));
    1.0 / lerped.max(1e-6)
}
/// MouseMixin: scrollDelta = scroll.y + scroll.x (positive zooms in).
pub fn wheel_direction(accumulated: i32, continuous: f64) -> i32 {
    if accumulated != 0 { accumulated.signum() } else if continuous.is_finite() { if continuous > 0.0 { 1 } else if continuous < 0.0 { -1 } else { 0 } } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn curves_have_exact_endpoints() {
        for i in 0..TRANSITIONS as u32 {
            let c = Transition::from_choice(i);
            assert!((c.apply(0.0) - 0.0).abs() < 1e-9, "{c:?}");
            assert!((c.apply(1.0) - 1.0).abs() < 1e-9, "{c:?}");
        }
    }
    #[test]
    fn opposite_pairs_match_transition_type() {
        assert_eq!(Transition::EaseInSine.opposite(), Transition::EaseOutSine);
        assert_eq!(Transition::EaseOutCubic.opposite(), Transition::EaseInCubic);
        assert_eq!(Transition::EaseInOutQuad.opposite(), Transition::EaseInOutQuad);
    }
    #[test]
    fn min_scroll_tiers_stops_at_normal_fov() {
        assert_eq!(min_scroll_tiers(4, 150, 10), -4);
        assert_eq!(min_scroll_tiers(4, 150, 3), -3);
        assert_eq!(min_scroll_tiers(4, 100, 10), 0);
    }
    #[test]
    fn hold_zoom_reaches_initial_zoom_and_returns() {
        let mut h = HelperState::regular(Transition::EaseOutExponential, Transition::EaseOutExponential, 1.0, 0.5, 70);
        let mut div = 1.0;
        for _ in 0..30 { h.tick(true, 0, 10, 0.05); div = h.get_zoom_divisor(4, 150, 10); }
        assert!((div - 4.0).abs() < 0.05, "div {div}");
        for _ in 0..20 { h.tick(false, 0, 10, 0.05); div = h.get_zoom_divisor(4, 150, 10); }
        assert!((div - 1.0).abs() < 0.02, "div {div}");
    }
    #[test]
    fn scroll_steps_multiply_geometrically_and_clamp_at_normal() {
        let mut h = HelperState::regular(Transition::Instant, Transition::Instant, 1.0, 0.5, 0);
        for _ in 0..5 { h.tick(true, 2, 10, 0.05); }
        let d = h.get_zoom_divisor(4, 150, 10);
        assert!((d - 9.0).abs() < 0.05, "d {d}");
        for _ in 0..5 { h.tick(true, -4, 10, 0.05); }
        let d = h.get_zoom_divisor(4, 150, 10);
        assert!((d - 1.0).abs() < 0.1, "d {d}");
    }
    #[test]
    fn secondary_zoom_multiplies_main() {
        let mut sec = HelperState::secondary(10.0, 1.0);
        for _ in 0..250 { sec.tick(true, 0, 0, 0.05); }
        assert!((sec.get_zoom_divisor(4, 100, 0) - 4.0).abs() < 0.05);
    }
    #[test]
    fn relative_sensitivity_matches_mixin() {
        assert!((turn_scale(4.0, 100) - 0.25).abs() < 1e-9);
        assert!((turn_scale(4.0, 0) - 1.0).abs() < 1e-9);
    }
}
