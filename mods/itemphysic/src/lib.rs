//! ItemPhysic (Rust) for Horizon: dropped-item buoyancy, burn rules, despawn time and a still
//! ground pose. The server owns gameplay; the client only changes how dropped items are drawn.
#![forbid(unsafe_code)]

mod rules;

use mod_api::{
    ClientHost, Config, ConfigKind, ConfigLoadingEvent, ConfigReloadingEvent, EntityTickListenedEvent,
    EntityTickPreEvent, Flow, HostSide, Hooks, ItemDisplayContext, ItemExpireEvent,
    RegisterConfigsEvent, RenderNonLivingPreEvent, ServerHost,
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

fn is_own(event: &ConfigLoadingEvent<'_>) -> bool {
    event.config.mod_id == MOD_ID
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event.configs.push(Config::new(
            MOD_ID,
            ConfigKind::Common,
            rules::DEFAULT_CONFIG,
        ));
    }

    fn config_loading(&self, _host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        if is_own(event) {
            *lock_config(&self.config) = rules::parse_config(&event.config.text);
        }
    }

    fn config_reloading(&self, _host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        if event.config.mod_id == MOD_ID {
            *lock_config(&self.config) = rules::parse_config(&event.config.text);
        }
    }

    fn entity_tick_listened(&self, _host: &mut dyn ServerHost, event: &mut EntityTickListenedEvent) {
        event.listened = true;
    }

    fn entity_tick_pre(&self, host: &mut dyn ServerHost, event: &mut EntityTickPreEvent<'_>) -> Flow {
        if event.kind != "minecraft:item" {
            return Flow::Continue;
        }
        let cfg = lock_config(&self.config).clone();
        let Some(entity) = host.entity(event.entity) else {
            return Flow::Continue;
        };
        let Some(item) = host.item_entity(entity) else {
            return Flow::Continue;
        };
        let Some(stack) = item.stack(host) else {
            return Flow::Continue;
        };
        let id = stack.item().id(host);
        let in_water = entity.is_in_water(host) == Some(true);
        let in_lava = entity.is_in_lava(host) == Some(true);
        let on_fire = entity.is_on_fire(host) == Some(true);
        let burnable = rules::is_burnable(&id);

        if cfg.burnable_only && !burnable && (in_lava || on_fire) {
            entity.clear_fire(host);
            if in_lava {
                // Vanilla destroys every item entity in lava inside its tick; cancelling the
                // tick for non-burnable items keeps them intact until the lava moves away.
                return Flow::Cancel;
            }
            return Flow::Continue;
        }

        if cfg.floating_items && in_water {
            if let Some(mut velocity) = entity.velocity(host) {
                if rules::is_floatable(&id) {
                    if velocity[1] < 0.055 {
                        velocity[1] = 0.055;
                    }
                } else if velocity[1] > -0.035 {
                    velocity[1] = -0.035;
                }
                entity.set_velocity(host, velocity);
            }
        }
        Flow::Continue
    }

    fn item_expire(&self, _host: &mut dyn ServerHost, event: &mut ItemExpireEvent<'_>) {
        let cfg = lock_config(&self.config).clone();
        let extra = rules::extra_life_ticks(cfg.despawn_time_seconds);
        if extra > 0 {
            event.extra_life = event.extra_life.saturating_add(extra);
        }
    }

    fn render_non_living_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut RenderNonLivingPreEvent<'_>,
    ) -> Flow {
        if event.kind != "minecraft:item" {
            return Flow::Continue;
        }
        let cfg = lock_config(&self.config).clone();
        if !cfg.enhanced_animation {
            return Flow::Continue;
        }
        let Some(item) = &event.entity.item else {
            return Flow::Continue;
        };
        let Some(stack) = &item.stack else {
            return Flow::Continue;
        };
        let id = event.entity.id as u64;
        // A fixed, varied yaw keeps a pile of drops from looking like one stamped sprite.
        let angle = (id.wrapping_mul(2_654_435_761) % 360) as f32;
        event.draw.push();
        event.draw.rotate_about([0.0, 1.0, 0.0], angle, [0.0, 0.0, 0.0]);
        event.draw.scale([cfg.item_scale, cfg.item_scale, cfg.item_scale]);
        event.draw.item(
            stack,
            ItemDisplayContext::Ground,
            None,
            event.entity.id as i32,
        );
        event.draw.pop();
        // Cancel the default bob and spin; the item still ticks, collides and can be picked up.
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_loading_accepts_own_file_text() {
        let parsed = rules::parse_config("enhanced_animation = false\nitem_scale = 1.5\n");
        assert!(!parsed.enhanced_animation);
        assert_eq!(parsed.item_scale, 1.5);
    }

    #[test]
    fn default_config_round_trips() {
        assert_eq!(rules::parse_config(rules::DEFAULT_CONFIG), RulesConfig::default());
    }
}
