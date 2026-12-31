//! Pure zoom rules: transitions, scroll steps and factor limits.

/// The transition curve picked in the mod settings.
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
    /// Maps a settings choice index to a curve, clamping unknown indexes to instant.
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

    /// Eases `t` (already clamped to 0..=1) along the curve.
    pub fn ease(self, t: f32) -> f32 {
        let t = finite_clamp(t, 0.0, 1.0);
        match self {
            Self::Instant => {
                if t >= 1.0 {
                    1.0
                } else {
                    0.0
                }
            }
            Self::Linear => t,
            Self::EaseInSine => 1.0 - (t * std::f32::consts::FRAC_PI_2).cos(),
            Self::EaseOutSine => (t * std::f32::consts::FRAC_PI_2).sin(),
            Self::EaseInOutSine => 0.5 * (1.0 - (std::f32::consts::PI * t).cos()),
            Self::EaseInQuad => t * t,
            Self::EaseOutQuad => 1.0 - (1.0 - t) * (1.0 - t),
            Self::EaseInOutQuad => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) * 0.5
                }
            }
            Self::EaseInCubic => t * t * t,
            Self::EaseOutCubic => 1.0 - (1.0 - t).powi(3),
            Self::EaseInOutCubic => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) * 0.5
                }
            }
            // Formulas translated from Zoomify's TransitionType.kt (LGPL-3.0-or-later).
            Self::EaseInExponential => {
                if t <= 0.0 {
                    0.0
                } else if t >= 1.0 {
                    1.0
                } else {
                    (2.0_f32).powf(10.0 * t - 1023.0_f32.log2()) - 1.0 / 1023.0
                }
            }
            Self::EaseOutExponential => {
                if t <= 0.0 {
                    0.0
                } else if t >= 1.0 {
                    1.0
                } else {
                    1.0 - (2.0_f32).powf(10.0 - 1023.0_f32.log2() - 10.0 * t) + 1.0 / 1023.0
                }
            }
            Self::EaseInOutExponential => {
                if t <= 0.0 {
                    0.0
                } else if t >= 1.0 {
                    1.0
                } else if t < 0.5 {
                    (2.0_f32).powf(20.0 * t - 1023.0_f32.log2()) - 1.0 / 1023.0
                } else {
                    1.0 - (2.0_f32).powf(10.0 - 1023.0_f32.log2() - 10.0 * t) + 1.0 / 1023.0
                }
            }
        }
    }
}

/// One animation from `from` to `to` in `duration_ticks`, using `transition`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ease {
    pub from: f32,
    pub to: f32,
    pub progress: f32,
    pub duration_ticks: f32,
    pub transition: Transition,
}

impl Default for Ease {
    fn default() -> Self {
        Self {
            from: 1.0,
            to: 1.0,
            progress: 1.0,
            duration_ticks: 0.0,
            transition: Transition::Instant,
        }
    }
}

impl Ease {
    /// Retargets the ease from the current value. A zero duration completes at once.
    pub fn retarget(&mut self, current: f32, to: f32, seconds: f32, transition: Transition) {
        self.from = clamp_factor(current);
        self.to = clamp_factor(to);
        self.transition = transition;
        self.progress = 0.0;
        self.duration_ticks = seconds_to_ticks(seconds);
        if self.duration_ticks <= 0.0 || transition == Transition::Instant {
            self.finish();
        }
    }

    /// Advances one client tick (20 per second).
    pub fn tick(&mut self) {
        if self.duration_ticks <= 0.0 {
            self.finish();
            return;
        }
        self.progress = finite_clamp(self.progress + 1.0 / self.duration_ticks, 0.0, 1.0);
        if self.progress >= 1.0 {
            self.finish();
        }
    }

    fn finish(&mut self) {
        self.progress = 1.0;
        self.from = self.to;
    }

    /// The current interpolated factor.
    pub fn value(&self) -> f32 {
        if self.progress >= 1.0 {
            return clamp_factor(self.to);
        }
        let t = self.transition.ease(self.progress);
        clamp_factor(self.from + (self.to - self.from) * t)
    }

    /// Whether the ease has reached its destination.
    pub fn done(&self) -> bool {
        self.progress >= 1.0
    }
}

/// Largest zoom factor accepted; bigger factors would collapse the projection.
pub const MAX_FACTOR: f32 = 50.0;

pub fn clamp_factor(value: f32) -> f32 {
    finite_clamp(value, 1.0, MAX_FACTOR)
}

pub fn finite_clamp(value: f32, min: f32, max: f32) -> f32 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        min
    }
}

pub fn seconds_to_ticks(seconds: f32) -> f32 {
    if seconds.is_finite() {
        (seconds.max(0.0) * 20.0).min(20.0 * 10.0)
    } else {
        0.0
    }
}

/// Scroll steps allowed in each direction (0 disables scrolling).
pub fn clamp_steps(steps: i32, step_count: i32) -> i32 {
    let limit = step_count.clamp(0, 10);
    steps.clamp(-limit, limit)
}

/// Applies a wheel delta to the step counter and returns the clamped result.
pub fn apply_scroll(steps: i32, delta: i32, step_count: i32) -> i32 {
    let next = if delta > 0 {
        steps.saturating_add(1)
    } else if delta < 0 {
        steps.saturating_sub(1)
    } else {
        steps
    };
    clamp_steps(next, step_count)
}

/// Effective zoom destination from the base factor and scroll steps.
pub fn scroll_factor(initial: f32, per_step: f32, steps: i32) -> f32 {
    let initial = clamp_factor(initial);
    let per_step = finite_clamp(per_step, 1.0, 2.0);
    let steps = steps.clamp(-10, 10);
    clamp_factor(initial * per_step.powi(steps))
}

/// Mouse-turn scale relative to the zoom factor.
pub fn turn_scale(factor: f32, relative: bool) -> f32 {
    if relative {
        1.0 / clamp_factor(factor)
    } else {
        1.0
    }
}

/// Converts a wheel delta into +1 / -1 / 0.
pub fn wheel_direction(accumulated: i32, continuous: f64) -> i32 {
    if accumulated != 0 {
        accumulated.signum()
    } else if continuous.is_finite() {
        if continuous > 0.0 {
            1
        } else if continuous < 0.0 {
            -1
        } else {
            0
        }
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_curve_has_exact_endpoints() {
        for index in 0..TRANSITIONS as u32 {
            let curve = Transition::from_choice(index);
            assert!((curve.ease(0.0) - 0.0).abs() < 1e-4, "{curve:?} start");
            assert!((curve.ease(1.0) - 1.0).abs() < 1e-4, "{curve:?} end");
        }
    }

    #[test]
    fn unknown_transition_falls_back_to_instant() {
        assert_eq!(Transition::from_choice(999), Transition::Instant);
    }

    #[test]
    fn zero_duration_retarget_finishes_immediately() {
        let mut ease = Ease::default();
        ease.retarget(1.0, 4.0, 0.0, Transition::EaseInOutCubic);
        assert!(ease.done());
        assert_eq!(ease.value(), 4.0);
    }

    #[test]
    fn ease_reaches_destination_after_its_ticks() {
        let mut ease = Ease::default();
        ease.retarget(1.0, 4.0, 0.25, Transition::Linear);
        assert_eq!(ease.duration_ticks, 5.0);
        ease.tick();
        assert!(ease.value() > 1.0 && ease.value() < 4.0);
        for _ in 0..4 {
            ease.tick();
        }
        assert!(ease.done());
        assert_eq!(ease.value(), 4.0);
    }

    #[test]
    fn scroll_steps_are_clamped_in_both_directions() {
        assert_eq!(clamp_steps(99, 3), 3);
        assert_eq!(clamp_steps(-99, 3), -3);
        assert_eq!(apply_scroll(2, 1, 3), 3);
        assert_eq!(apply_scroll(0, -1, 0), 0);
    }

    #[test]
    fn scroll_factor_multiplies_and_divides() {
        assert!((scroll_factor(4.0, 1.25, 1) - 5.0).abs() < 1e-4);
        assert!((scroll_factor(4.0, 1.25, -1) - 3.2).abs() < 1e-4);
        assert_eq!(scroll_factor(f32::NAN, 1.25, 0), 1.0);
    }

    #[test]
    fn relative_turn_scale_shrinks_with_zoom() {
        assert_eq!(turn_scale(4.0, false), 1.0);
        assert!((turn_scale(4.0, true) - 0.25).abs() < 1e-6);
    }

    #[test]
    fn wheel_direction_prefers_accumulated_steps() {
        assert_eq!(wheel_direction(2, -1.0), 1);
        assert_eq!(wheel_direction(0, -0.4), -1);
        assert_eq!(wheel_direction(0, f64::NAN), 0);
    }
}
