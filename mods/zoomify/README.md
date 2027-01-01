# Zoomify (Rust)

Source-based Horizon port of [Zoomify](https://github.com/isXander/Zoomify) (LGPL-3.0-or-later, revision `9254ed2`) for Minecraft 26.4.1.

## Ported from upstream source

- `ZoomifySettings` defaults: initialZoom 4, zoom in/out 1.0/0.5 s, EaseOutExponential, affectHandFov true, retainZoomSteps false, scrollZoom true, scrollStepCount 10, zoomPerStep 150 (1.5x), scrollZoomSmoothness 70, relativeSensitivity 100, secondaryZoomAmount 4, secondary times 10.0/1.0 s, secondaryHideHUD true.
- All 14 `TransitionType` curves including 1023-normalised exponential curves and inverses/opposites.
- `Interpolator.kt` (`TransitionInterpolator`, `SmoothInterpolator`, `TimedInterpolator`) and the `ZoomHelper` state machine: normalized initial/scroll interpolation, geometric scroll tiers, min scroll tier back to 1x, reset multiplier, independent secondary helper, multiplicative main × secondary divisor.
- Input mapping: `C` hold or toggle via `zoom_key_behaviour`, `F6` secondary toggle, optional scroll-in/out keybinds, mouse wheel while zooming respects `scroll_zoom` and `keybind_scrolling`.
- Relative mouse sensitivity formula from `MouseMixin` and hand FOV division from `CameraMixin`.

## Known gaps in the Horizon API

- Spyglass combine/override modes, overlay visibility and spyglass sound options are not ported: Horizon's typed `zoom` hook gives priority to the spyglass view and exposes no overlay-control hook.
- `cinematicCamera` smoothing and `relativeViewBobbing` are not ported (no public camera-smoothing/view-bobbing hooks).
- Per-frame `tickDelta` interpolation is evaluated at client-tick granularity because the `zoom` hook has no partial-tick argument.
- Keybind conflict unbinding and YACL config screen/presets are not ported; settings use Horizon's native mod settings page.
- Native-route source bundle: the Horizon launcher compiles it into the selected native instance. Unit tests, `cargo check` and `cargo horizon-mod check` pass; no live Horizon play-test was possible.
