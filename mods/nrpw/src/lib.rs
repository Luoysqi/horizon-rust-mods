//! No Resource Pack Warnings (Rust) for Horizon.
//!
//! Resource and data pack selection screens show a red warning border and a confirmation dialog
//! for packs built for another pack format. Horizon's mod API exposes no hook for those two
//! decisions, so this native-route mod uses two tiny RETURN mixins on the functions that build
//! the pack entries: `horizon_client::game::packs::info` and `downloaded_info`. Every listed
//! pack is presented as compatible, which removes both the red border and the confirmation.
//!
//! The mod is a native mod (not WebAssembly) because it uses `[[native.mixin]]`; the Horizon
//! launcher compiles the helpers against the pinned 26.4.1 build.
#![forbid(unsafe_code)]

use mod_api::{Hooks, Registrar, RegistrationContext};

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, _reg: &mut dyn Registrar, _cx: &RegistrationContext) {}
}
