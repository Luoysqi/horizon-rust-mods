//! Pure trigger and placement rules transcribed from Visuality's Java source.

pub const DEFAULT_HIT_PARTICLES: &[&str] = &[
    "minecraft:skeleton/visuality:bone",
    "minecraft:skeleton_horse/visuality:bone",
    "minecraft:stray/visuality:bone",
    "minecraft:wither_skeleton/visuality:wither_bone",
    "minecraft:chicken/visuality:feather",
    "minecraft:villager/visuality:emerald",
    "minecraft:zombie_villager/visuality:emerald",
];

pub const DEFAULT_SHINY_ARMOR: &[&str] = &[
    "minecraft:golden_helmet",
    "minecraft:golden_chestplate",
    "minecraft:golden_leggings",
    "minecraft:golden_boots",
    "minecraft:diamond_helmet",
    "minecraft:diamond_chestplate",
    "minecraft:diamond_leggings",
    "minecraft:diamond_boots",
];

pub const DEFAULT_SHINY_BLOCKS: &[&str] = &[
    "#minecraft:gold_ores",
    "#minecraft:diamond_ores",
    "#minecraft:emerald_ores",
    "minecraft:amethyst_cluster",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitParticle {
    Bone,
    WitherBone,
    Feather,
    Emerald,
}

pub fn default_hit_particle(entity_id: &str) -> Option<HitParticle> {
    match entity_id.strip_prefix("minecraft:").unwrap_or(entity_id) {
        "skeleton" | "skeleton_horse" | "stray" => Some(HitParticle::Bone),
        "wither_skeleton" => Some(HitParticle::WitherBone),
        "chicken" => Some(HitParticle::Feather),
        "villager" | "zombie_villager" => Some(HitParticle::Emerald),
        _ => None,
    }
}

/// Parse configured `entity/particle` pairs from `VisualityConfig.hitParticleEntries`.
pub fn parse_hit_entry(entry: &str) -> Option<(String, HitParticle)> {
    let (entity, particle) = entry.split_once('/')?;
    let kind = match particle {
        "visuality:bone" => HitParticle::Bone,
        "visuality:wither_bone" => HitParticle::WitherBone,
        "visuality:feather" | "visuality:cold_feather" | "visuality:warm_feather" => {
            HitParticle::Feather
        }
        "visuality:emerald" => HitParticle::Emerald,
        _ => return None,
    };
    Some((entity.to_string(), kind))
}

/// The upstream mixin set `ticksDelay = 10` per victim before spawning hit particles.
pub const HIT_COOLDOWN_TICKS: i32 = 10;

/// `SlimeEntityMixin.spawnSlimeParticle`: size 1 small, size 2 medium, anything else big.
pub fn slime_variant_for_size(size: i32) -> u8 {
    match size {
        1 => 0,
        2 => 1,
        _ => 2,
    }
}

/// Infer the vanilla slime size from its bounding-box height on the client.
pub fn slime_size_from_height(height: f64) -> i32 {
    if height <= 0.6 {
        1
    } else if height <= 1.2 {
        2
    } else {
        4
    }
}

/// `LivingEntityMixin.spawnHitParticles` uses `random.nextInt(3)`.
pub fn default_hit_count(seed: u64) -> usize {
    (seed % 3) as usize
}

/// `ShinyArmorRegistry.isShiny` against the default item list.
pub fn is_default_shiny_armor(item_id: &str) -> bool {
    DEFAULT_SHINY_ARMOR.contains(&item_id)
}

/// `ShinyBlockRegistry.isShiny` direct id entries (tag entries are handled by the host).
pub fn is_direct_shiny_block(entry: &str, block_id: &str) -> bool {
    !entry.starts_with('#') && entry == block_id
}

/// `CirclesOnWaterEvent`: count = nextInt(density) + density / 2.
pub fn water_circle_attempts(random_value: u64, density: i32) -> i32 {
    if density <= 0 {
        return 0;
    }
    (random_value % density as u64) as i32 + density / 2
}

/// Stable deterministic unit float in `0.0..1.0`.
pub fn unit(seed: u64, salt: u64) -> f32 {
    let mut x = seed ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (x >> 40) as f32 / (1u32 << 24) as f32
}

pub fn jitter(seed: u64, salt: u64) -> f32 {
    unit(seed, salt) - 0.5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_visuality_config() {
        assert_eq!(DEFAULT_HIT_PARTICLES.len(), 7);
        assert_eq!(DEFAULT_SHINY_ARMOR.len(), 8);
        assert_eq!(DEFAULT_SHINY_BLOCKS.len(), 4);
        assert!(DEFAULT_SHINY_BLOCKS.contains(&"#minecraft:gold_ores"));
        assert!(DEFAULT_SHINY_BLOCKS.contains(&"minecraft:amethyst_cluster"));
    }

    #[test]
    fn hit_particle_mapping_matches_mixin_defaults() {
        assert_eq!(default_hit_particle("minecraft:stray"), Some(HitParticle::Bone));
        assert_eq!(default_hit_particle("minecraft:wither_skeleton"), Some(HitParticle::WitherBone));
        assert_eq!(default_hit_particle("minecraft:chicken"), Some(HitParticle::Feather));
        assert_eq!(default_hit_particle("minecraft:zombie_villager"), Some(HitParticle::Emerald));
        assert_eq!(default_hit_particle("minecraft:zombie"), None);
        assert!(parse_hit_entry("minecraft:skeleton/visuality:bone").is_some());
    }

    #[test]
    fn slime_variants_match_size_switch() {
        assert_eq!(slime_variant_for_size(1), 0);
        assert_eq!(slime_variant_for_size(2), 1);
        assert_eq!(slime_variant_for_size(4), 2);
        assert_eq!(slime_size_from_height(0.52), 1);
        assert_eq!(slime_size_from_height(1.02), 2);
    }

    #[test]
    fn water_attempts_use_density_half_offset() {
        assert_eq!(water_circle_attempts(3, 10), 8);
        assert_eq!(water_circle_attempts(9, 10), 14);
        assert_eq!(water_circle_attempts(0, 0), 0);
    }
}
