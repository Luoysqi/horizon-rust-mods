//! Pure ItemPhysic rules: item material classes, burn rules and config parsing.

use std::collections::BTreeMap;

/// Defaults written to `config/itemphysic-common.toml` when the server/client starts.
pub const DEFAULT_CONFIG: &str = "# ItemPhysic (Rust) configuration\n# Changes are picked up on the next start or after saving the file.\n\n# Items float or sink in water according to their material.\nfloating_items = true\n# Only burnable items are destroyed by lava and fire.\nburnable_only = true\n# Dropped items lie still on the ground instead of bobbing and spinning.\nenhanced_animation = true\n# Visual scale of dropped items (0.5 - 2.0).\nitem_scale = 1.0\n# How long dropped items stay in the world, in seconds (300 = vanilla; up to 1800).\ndespawn_time_seconds = 300\n";

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub floating_items: bool,
    pub burnable_only: bool,
    pub enhanced_animation: bool,
    pub item_scale: f32,
    pub despawn_time_seconds: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            floating_items: true,
            burnable_only: true,
            enhanced_animation: true,
            item_scale: 1.0,
            despawn_time_seconds: 300.0,
        }
    }
}

/// Parses the flat `key = value` TOML subset this mod writes. Unknown keys are ignored and
/// invalid values keep their defaults, so a typo never breaks a world.
pub fn parse_config(text: &str) -> Config {
    let mut out = Config::default();
    let mut values: BTreeMap<&str, &str> = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.split('#').next().unwrap_or("").trim();
        values.insert(key, value);
    }
    if let Some(v) = values.get("floating_items").and_then(|v| parse_bool(v)) {
        out.floating_items = v;
    }
    if let Some(v) = values.get("burnable_only").and_then(|v| parse_bool(v)) {
        out.burnable_only = v;
    }
    if let Some(v) = values.get("enhanced_animation").and_then(|v| parse_bool(v)) {
        out.enhanced_animation = v;
    }
    if let Some(v) = values.get("item_scale").and_then(|v| v.parse::<f32>().ok()) {
        if v.is_finite() {
            out.item_scale = v.clamp(0.5, 2.0);
        }
    }
    if let Some(v) = values
        .get("despawn_time_seconds")
        .and_then(|v| v.parse::<f32>().ok())
    {
        if v.is_finite() {
            out.despawn_time_seconds = v.clamp(300.0, 1800.0);
        }
    }
    out
}

fn parse_bool(value: &str) -> Option<bool> {
    match value.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// Extra lifetime (in ticks) to add to vanilla's 6000-tick item lifetime. Shorter lifetimes
/// cannot be expressed through Horizon's `item_expire` hook, so values below 300 seconds add 0.
pub fn extra_life_ticks(despawn_seconds: f32) -> i32 {
    if !despawn_seconds.is_finite() {
        return 0;
    }
    let extra = ((despawn_seconds - 300.0) * 20.0).round();
    if extra <= 0.0 {
        0
    } else {
        (extra as i32).min(32_766)
    }
}

fn path(id: &str) -> &str {
    id.strip_prefix("minecraft:").unwrap_or(id)
}

/// Material keywords for wood, plant fibre and other things that float and burn.
const FLOAT_WORDS: &[&str] = &[
    "planks",
    "log",
    "wood",
    "stem",
    "hyphae",
    "leaves",
    "sapling",
    "boat",
    "raft",
    "bamboo",
    "wool",
    "carpet",
    "banner",
    "bed",
    "door",
    "trapdoor",
    "fence",
    "gate",
    "sign",
    "button",
    "pressure_plate",
    "ladder",
    "scaffolding",
    "stick",
    "bowl",
    "chest",
    "barrel",
    "paper",
    "book",
    "map",
    "torch",
    "campfire",
    "hay_block",
    "dried_kelp",
    "composter",
    "lectern",
    "bookshelf",
    "cartography_table",
    "fletching_table",
    "smithing_table",
    "loom",
    "note_block",
    "jukebox",
    "beehive",
    "target",
    "dead_bush",
    "vine",
    "lily_pad",
    "bundle",
    "brush",
    "rooted_dirt",
    "mangrove_roots",
    "crimson_roots",
    "warped_roots",
];

/// Material keywords for items that burn even without being wooden.
const BURN_WORDS: &[&str] = &[
    "coal",
    "charcoal",
    "cloth",
    "leather",
    "feather",
    "string",
    "bow",
    "crossbow",
    "fishing_rod",
    "shield",
    "arrow",
    "honeycomb",
    "honey_bottle",
    "kelp",
    "dried_kelp",
    "bamboo",
    "stick",
    "bowl",
    "paper",
    "book",
    "map",
    "torch",
    "campfire",
    "hay_block",
    "dead_bush",
    "vine",
    "lily_pad",
    "wool",
    "carpet",
    "banner",
    "bed",
];

fn matches_any(id: &str, words: &[&str]) -> bool {
    let path = path(id);
    words.iter().any(|word| path.contains(word))
}

/// Whether an item floats in water (and therefore usually also burns).
pub fn is_floatable(id: &str) -> bool {
    let path = path(id);
    // These are named after wood-like words but are not buoyant enough in practice.
    if matches!(path, "stick" | "bowl") {
        return true;
    }
    matches_any(id, FLOAT_WORDS)
}

/// Whether lava or fire should be allowed to destroy this item.
pub fn is_burnable(id: &str) -> bool {
    let path = path(id);
    // Netherite and metal gear never burn even when a name contains "wood" etc.
    if path.contains("netherite") || path.contains("ancient_debris") {
        return false;
    }
    if matches_any(id, BURN_WORDS) {
        return true;
    }
    matches_any(id, FLOAT_WORDS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_valid_when_parsed() {
        assert_eq!(parse_config(DEFAULT_CONFIG), Config::default());
    }

    #[test]
    fn bad_values_fall_back_to_defaults() {
        let cfg = parse_config(
            "floating_items = nope\nitem_scale = NaN\ndespawn_time_seconds = 99999\nunknown = 1\n",
        );
        assert!(cfg.floating_items);
        assert_eq!(cfg.item_scale, 1.0);
        assert_eq!(cfg.despawn_time_seconds, 1800.0);
    }

    #[test]
    fn valid_values_are_clamped() {
        let cfg = parse_config(
            "floating_items = false\nitem_scale = 9.0\ndespawn_time_seconds = 10\n",
        );
        assert!(!cfg.floating_items);
        assert_eq!(cfg.item_scale, 2.0);
        assert_eq!(cfg.despawn_time_seconds, 300.0);
    }

    #[test]
    fn wood_and_wool_float_while_stone_and_metal_sink() {
        for id in [
            "minecraft:oak_planks",
            "minecraft:oak_log",
            "minecraft:oak_boat",
            "minecraft:white_wool",
            "minecraft:white_carpet",
        ] {
            assert!(is_floatable(id), "{id}");
        }
        for id in [
            "minecraft:stone",
            "minecraft:iron_ingot",
            "minecraft:diamond",
            "minecraft:cobblestone",
            "minecraft:netherite_ingot",
        ] {
            assert!(!is_floatable(id), "{id}");
        }
    }

    #[test]
    fn burnable_rule_matches_material() {
        assert!(is_burnable("minecraft:oak_planks"));
        assert!(is_burnable("minecraft:coal"));
        assert!(is_burnable("minecraft:book"));
        assert!(!is_burnable("minecraft:stone"));
        assert!(!is_burnable("minecraft:iron_ingot"));
        assert!(!is_burnable("minecraft:netherite_pickaxe"));
        assert!(!is_burnable("minecraft:ancient_debris"));
    }

    #[test]
    fn extra_life_never_shortens_vanilla() {
        assert_eq!(extra_life_ticks(300.0), 0);
        assert_eq!(extra_life_ticks(100.0), 0);
        assert_eq!(extra_life_ticks(f32::NAN), 0);
        assert_eq!(extra_life_ticks(600.0), 6000);
        assert_eq!(extra_life_ticks(99999.0), 32_766);
    }
}
