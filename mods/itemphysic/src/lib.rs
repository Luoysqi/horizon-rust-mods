//! ItemPhysic (Rust) for Horizon — source-based translation of CreativeMD/ItemPhysic.
//! Original: https://github.com/CreativeMD/ItemPhysic (LGPL-3.0-or-later), revision 9594350.
#![forbid(unsafe_code)]

mod rules;

use mod_api::{
    ClientHost, Config, ConfigKind, ConfigLoadingEvent, ConfigReloadingEvent, EntityTickListenedEvent,
    EntityTickPreEvent, Flow, HostSide, Hooks, ItemDisplayContext, RegisterConfigsEvent,
    RenderNonLivingPreEvent, ServerHost,
};
use rules::Config as RulesConfig;
use std::sync::Mutex;

const MOD_ID: &str = "itemphysic";

#[derive(Default)]
struct Mod {
    config: Mutex<RulesConfig>,
}

fn lock_config(m: &Mutex<RulesConfig>) -> std::sync::MutexGuard<'_, RulesConfig> {
    m.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn is_own(event: &ConfigLoadingEvent<'_>) -> bool { event.config.mod_id == MOD_ID }

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event.configs.push(Config::new(MOD_ID, ConfigKind::Common, rules::DEFAULT_CONFIG));
    }
    fn config_loading(&self, _host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        if is_own(event) { *lock_config(&self.config) = rules::parse_config(&event.config.text); }
    }
    fn config_reloading(&self, _host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        if event.config.mod_id == MOD_ID { *lock_config(&self.config) = rules::parse_config(&event.config.text); }
    }
    fn entity_tick_listened(&self, _host: &mut dyn ServerHost, event: &mut EntityTickListenedEvent) {
        event.listened = true;
    }

    /// ItemEntityMixin + ItemPhysicServer.updatePre/update/fireImmune translated as far as the
    /// public entity tick hook allows. `canSwim`/`canBurn` come from the configured lists.
    fn entity_tick_pre(&self, host: &mut dyn ServerHost, event: &mut EntityTickPreEvent<'_>) -> Flow {
        if event.kind != "minecraft:item" { return Flow::Continue; }
        let cfg = lock_config(&self.config).clone();
        let Some(entity) = host.entity(event.entity) else { return Flow::Continue };
        let Some(item) = host.item_entity(entity) else { return Flow::Continue };
        let Some(stack) = item.stack(host) else { return Flow::Continue };
        let id = stack.item().id(host);
        let can_swim = rules::can_swim(&id, &cfg.general);
        let can_burn = rules::can_burn(&id, &cfg.general);
        let in_water = entity.is_in_water(host) == Some(true);
        let in_lava = entity.is_in_lava(host) == Some(true);
        let on_fire = entity.is_on_fire(host) == Some(true);

        // ItemPhysicServer.fireImmune: items outside burningItems do not burn.
        if on_fire && !can_burn {
            entity.clear_fire(host);
        }
        // ItemPhysicServer.updatePre burn handling; damage cancels required by Horizon aren't
        // available for item entities, so non-burnable lava items cancel their vanilla tick.
        if in_lava && !can_burn && !rules::undestroyable(&id, &cfg.general) {
            entity.clear_fire(host);
            return Flow::Cancel;
        }

        if in_water || in_lava {
            let viscosity = if in_lava { 2.0 } else { 1.0 };
            if let Some(mut v) = entity.velocity(host) {
                let (new_vy, _) = rules::buoyancy_force(v[1], can_swim, in_lava, viscosity);
                v[1] = new_vy;
                if !cfg.general.vanilla_flow_behavior {
                    let drag = rules::fluid_drag(viscosity);
                    v[0] *= drag;
                    v[2] *= drag;
                }
                entity.set_velocity(host, v);
            }
        }
        Flow::Continue
    }

    /// ItemEntityRendererMixin / ItemPhysicClient.render: lays dropped items flat and rotating on
    /// the ground unless rendering.vanilla_rendering or the item is in vanilla_rendered.
    fn render_non_living_pre(&self, _host: &dyn ClientHost, event: &mut RenderNonLivingPreEvent<'_>) -> Flow {
        if event.kind != "minecraft:item" { return Flow::Continue; }
        let cfg = lock_config(&self.config).clone();
        if cfg.rendering.vanilla_rendering { return Flow::Continue; }
        if event.entity.age <= 0.0 { return Flow::Continue; }
        let Some(item) = &event.entity.item else { return Flow::Continue };
        let Some(stack) = &item.stack else { return Flow::Continue };
        let id = stack.item().id(_host);
        if cfg.rendering.vanilla_rendered.iter().any(|e| e == &id) { return Flow::Continue; }
        // ItemPhysicClient.render: XP 90deg, ZP entity yaw, then ground offset and YP x-rot.
        event.draw.push();
        event.draw.rotate_about([1.0, 0.0, 0.0], std::f32::consts::FRAC_PI_2, [0.0, 0.0, 0.0]);
        event.draw.rotate_about([0.0, 0.0, 1.0], event.entity.yaw.to_radians(), [0.0, 0.0, 0.0]);
        let scale = 0.05 / std::f32::consts::TAU;
        event.draw.translate([0.0, 0.0, -0.04 - item.bob_offset * scale]);
        event.draw.translate([0.0, 0.2, 0.0]);
        event.draw.rotate_about([0.0, 1.0, 0.0], event.entity.pitch.to_radians(), [0.0, 0.0, 0.0]);
        event.draw.translate([0.0, -0.2, 0.0]);
        event.draw.item(stack, ItemDisplayContext::Ground, None, event.entity.id as i32);
        event.draw.pop();
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn config_loading_accepts_own_file_text() {
        let parsed = rules::parse_config("[general]\nvanilla_flow_behavior = true\n");
        assert!(parsed.general.vanilla_flow_behavior);
    }
    #[test]
    fn default_config_round_trips() {
        assert_eq!(rules::parse_config(rules::DEFAULT_CONFIG), RulesConfig::default());
    }
}
