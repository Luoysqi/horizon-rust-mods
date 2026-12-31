//! Rusty Footsteps for Horizon: an original footstep mod using only vanilla sound events.
//! It is intentionally not named after or derived from Presence Footsteps, whose PolyForm
//! Shield licence does not allow publishing a competing port.
#![forbid(unsafe_code)]

mod rules;

use mod_api::{
    ClientHost, EntityFootstepEvent, Flow, Hooks, Registrar, RegistrationContext, SoundPlay,
    SoundSource,
};
use std::sync::Mutex;

#[derive(Clone, Copy, Debug)]
struct Config {
    enabled: bool,
    volume: f32,
    pitch_variation: bool,
    extras: bool,
    wooden_piston_heads: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            volume: 1.0,
            pitch_variation: true,
            extras: true,
            wooden_piston_heads: true,
        }
    }
}

impl Config {
    fn read(host: &dyn ClientHost) -> Self {
        let d = Self::default();
        let volume = host
            .setting_f64("volume")
            .map(|v| rules::safe_factor(v as f32, 0.5, 1.5))
            .unwrap_or(d.volume);
        Self {
            enabled: host.setting_bool("enabled").unwrap_or(d.enabled),
            volume,
            pitch_variation: host
                .setting_bool("pitch_variation")
                .unwrap_or(d.pitch_variation),
            extras: host.setting_bool("extras").unwrap_or(d.extras),
            wooden_piston_heads: host
                .setting_bool("wooden_piston_heads")
                .unwrap_or(d.wooden_piston_heads),
        }
    }
}

#[derive(Default)]
struct Mod {
    steps: Mutex<u64>,
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, reg: &mut dyn Registrar, _cx: &RegistrationContext) {
        let mut specs = Vec::new();
        specs.push(mod_api::SettingSpec::toggle("enabled", "rustyfootsteps.setting.enabled", true));
        specs.push(
            mod_api::SettingSpec::range("volume", "rustyfootsteps.setting.volume", 0.5, 1.5, 0.05, 1.0)
                .tooltip("rustyfootsteps.setting.volume.tooltip"),
        );
        specs.push(mod_api::SettingSpec::toggle(
            "pitch_variation",
            "rustyfootsteps.setting.pitch_variation",
            true,
        ));
        specs.push(mod_api::SettingSpec::toggle("extras", "rustyfootsteps.setting.extras", true));
        specs.push(mod_api::SettingSpec::toggle(
            "wooden_piston_heads",
            "rustyfootsteps.setting.wooden_piston_heads",
            true,
        ));
        for spec in specs {
            let key = spec.key.clone();
            let category = if key.starts_with("wooden") {
                "rustyfootsteps.setting.category.blocks"
            } else {
                "rustyfootsteps.setting.category.general"
            };
            if reg.register_setting(spec).is_ok() {
                let _ = reg.categorize_setting(&key, category);
            }
        }
    }

    fn entity_footstep(&self, host: &dyn ClientHost, event: &mut EntityFootstepEvent<'_>) -> Flow {
        if event.kind != "minecraft:player" {
            return Flow::Continue;
        }
        let cfg = Config::read(host);
        if !cfg.enabled {
            return Flow::Continue;
        }
        let counter = {
            let mut steps = self.steps.lock().unwrap_or_else(|e| e.into_inner());
            *steps = steps.wrapping_add(1);
            *steps
        };
        let pos = [event.pos.x, event.pos.y, event.pos.z];

        // Tiny deterministic pitch variation on the vanilla step itself.
        if cfg.pitch_variation {
            let factor = rules::pitch_multiplier(counter, pos);
            event.pitch = rules::safe_factor(event.pitch * factor, 0.5, 2.0);
        }
        if cfg.volume != 1.0 {
            event.volume = rules::safe_factor(event.volume * cfg.volume, 0.0, 2.0);
        }

        let Some(player) = host.local_player() else {
            return Flow::Continue;
        };
        let Some(level) = player.entity().level(host) else {
            return Flow::Continue;
        };
        let Some(block) = level.block(host, pos) else {
            return Flow::Continue;
        };
        let block_id = block.id(host);
        let at = [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5];

        // Piston heads sound wooden, while the piston body keeps its stone step.
        if cfg.wooden_piston_heads && !event.muffled && rules::is_piston_head(&block_id) {
            let pitch = rules::safe_factor(event.pitch, 0.5, 2.0);
            let volume = rules::safe_factor(event.volume * cfg.volume, 0.0, 2.0);
            let sound = SoundPlay::at("minecraft:block.wood.step", SoundSource::Players, at)
                .with_volume(volume.max(0.05))
                .with_pitch(pitch);
            host.play_local_sound(&sound, 0);
            return Flow::Cancel;
        }

        if cfg.extras && rules::extra_due(counter, 2) {
            if let Some(extra) = rules::extra_for(&block_id) {
                if rules::extra_due(counter, extra.every) {
                    let sound = SoundPlay::at(extra.sound, SoundSource::Players, at)
                        .with_volume((extra.volume * cfg.volume).clamp(0.01, 1.0))
                        .with_pitch(extra.pitch);
                    host.play_local_sound(&sound, 0);
                }
            }
        }
        Flow::Continue
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn default_settings_are_valid() {
        for spec in [
            mod_api::SettingSpec::toggle("enabled", "l", true),
            mod_api::SettingSpec::range("volume", "l", 0.5, 1.5, 0.05, 1.0),
        ] {
            spec.check().unwrap();
        }
    }
}
