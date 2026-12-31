//! Pure ItemPhysic rules and upstream-style configuration (translated from CreativeMD/ItemPhysic).
use std::collections::BTreeMap;

pub const DEFAULT_CONFIG: &str = r#"[general]
vanilla_flow_behavior = false
swimming_items = []
burning_items = []
undestroyable_items = ["minecraft:nether_star", "minecraft:bedrock", "minecraft:obsidian", "minecraft:barrier"]

[rendering]
vanilla_rendering = false
vanilla_rendered = []
"#;

#[derive(Clone, Debug, PartialEq)]
pub struct General {
    pub vanilla_flow_behavior: bool,
    pub swimming_items: Vec<String>,
    pub burning_items: Vec<String>,
    pub undestroyable_items: Vec<String>,
}
impl Default for General {
    fn default() -> Self {
        Self {
            vanilla_flow_behavior: false,
            swimming_items: vec![],
            burning_items: vec![],
            undestroyable_items: vec![
                "minecraft:nether_star".into(), "minecraft:bedrock".into(),
                "minecraft:obsidian".into(), "minecraft:barrier".into(),
            ],
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Rendering {
    pub vanilla_rendering: bool,
    pub vanilla_rendered: Vec<String>,
}
impl Default for Rendering {
    fn default() -> Self { Self { vanilla_rendering: false, vanilla_rendered: vec![] } }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {
    pub general: General,
    pub rendering: Rendering,
}

fn parse_bool(s: &str) -> Option<bool> { match s.trim() { "true" => Some(true), "false" => Some(false), _ => None } }
fn parse_list(s: &str) -> Option<Vec<String>> {
    let inner = s.trim().strip_prefix('[')?.strip_suffix(']')?.trim();
    if inner.is_empty() { return Some(vec![]); }
    let mut out = Vec::new();
    for part in inner.split(',') {
        let t = part.trim().trim_matches('"').trim();
        if !t.is_empty() { out.push(t.to_string()); }
    }
    Some(out)
}

pub fn parse_config(text: &str) -> Config {
    let mut cfg = Config::default();
    let mut section = String::new();
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len()-1].trim().to_string();
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            map.insert(format!("{}.{}", section, k.trim()), v.trim().to_string());
        }
    }
    if let Some(v) = map.get("general.vanilla_flow_behavior").and_then(|s| parse_bool(s)) { cfg.general.vanilla_flow_behavior = v; }
    if let Some(v) = map.get("general.swimming_items").and_then(|s| parse_list(s)) { cfg.general.swimming_items = v; }
    if let Some(v) = map.get("general.burning_items").and_then(|s| parse_list(s)) { cfg.general.burning_items = v; }
    if let Some(v) = map.get("general.undestroyable_items").and_then(|s| parse_list(s)) { cfg.general.undestroyable_items = v; }
    if let Some(v) = map.get("rendering.vanilla_rendering").and_then(|s| parse_bool(s)) { cfg.rendering.vanilla_rendering = v; }
    if let Some(v) = map.get("rendering.vanilla_rendered").and_then(|s| parse_list(s)) { cfg.rendering.vanilla_rendered = v; }
    cfg
}

fn path(id: &str) -> &str { id.strip_prefix("minecraft:").unwrap_or(id) }

/// Material classes covered by upstream `BlockTags.MINEABLE_WITH_AXE`, `LOGS`, `PLANKS`, `ICE`, `LEAVES`,
/// `FLOWERS`, `SNOW`, `WOOL`, `WOOL_CARPETS` and the explicit item list in ItemPhysicConfig.
fn is_wood_or_soft(id: &str) -> bool {
    let p = path(id);
    if p.ends_with("_planks") || p.ends_with("_log") || p.ends_with("_wood") || p.ends_with("_stem") || p.ends_with("_hyphae") { return true; }
    if p.starts_with("stripped_") && (p.ends_with("_log") || p.ends_with("_wood")) { return true; }
    if p.contains("leaves") || p.contains("sapling") || p.contains("flower") || p == "snow" || p == "snow_block" || p == "ice" || p == "packed_ice" || p == "blue_ice" { return true; }
    if p.ends_with("_wool") || p.ends_with("_carpet") || p == "cobweb" || p == "sponge" || p == "wet_sponge" || p == "cactus" || p == "cake" { return true; }
    if p.ends_with("_boat") || p.ends_with("_door") || p.ends_with("_sign") || p.ends_with("_fence") || p.ends_with("_gate") || p.ends_with("_trapdoor") || p.ends_with("_button") || p.ends_with("_pressure_plate") { return true; }
    if ["bowl","bow","arrow","string","feather","wheat","bread","painting","saddle","bone","sugar","egg","fishing_rod","melon","shears","carrot","potato","pumpkin_pie","elytra","mutton","rabbit","rabbit_stew","beetroot","beetroot_seeds","beetroot_soup","shield","snowball","apple"].contains(&p) { return true; }
    false
}
const EXTRA_BURNING: &[&str] = &["paper","book","writable_book","written_book","map","filled_map","name_tag","enchanted_book","leather","spider_eye","rotten_flesh","coal","charcoal","torch","campfire","bamboo","stick","dried_kelp","kelp","ladder","scaffolding","hay_block","dead_bush","vine","lily_pad","bundle","brush"];

pub fn is_swimming(id: &str) -> bool {
    if is_wood_or_soft(id) { return true; }
    let p = path(id);
    ["apple","bow","bowl","arrow","string","feather","wheat","bread","painting","saddle","bone","sugar","egg","fishing_rod","cake","melon","shears","carrot","potato","pumpkin_pie","elytra","mutton","rabbit","rabbit_stew","beetroot","beetroot_seeds","beetroot_soup","shield","snowball"].contains(&p)
}

pub fn is_burning(id: &str) -> bool {
    if is_wood_or_soft(id) { return true; }
    let p = path(id);
    EXTRA_BURNING.contains(&p)
        || p.ends_with("_leather_boots") || p.ends_with("_leather_chestplate") || p.ends_with("_leather_helmet") || p.ends_with("_leather_leggings")
        || p == "lead" || p == "leather"
}
/// `SortingList.canPass(stack)` with upstream defaults when the configured list is empty.
pub fn can_swim(id: &str, cfg: &General) -> bool {
    if cfg.swimming_items.is_empty() { is_swimming(id) } else { cfg.swimming_items.iter().any(|e| e == id) }
}
pub fn can_burn(id: &str, cfg: &General) -> bool {
    if cfg.burning_items.is_empty() { is_burning(id) } else { cfg.burning_items.iter().any(|e| e == id) }
}
pub fn undestroyable(id: &str, cfg: &General) -> bool {
    cfg.undestroyable_items.iter().any(|e| e == id)
}

/// `ItemPhysicServer.updatePre` vertical force. `viscosity` is 1 for water and 2 for lava.
pub fn buoyancy_force(vy: f64, can_swim: bool, is_lava: bool, viscosity: f64) -> (f64, f64) {
    let mut force = -0.02 / viscosity.max(1.0);
    let mut new_vy = vy;
    if can_swim && !is_lava {
        let max_speed = 0.1;
        if vy < max_speed { force = (max_speed - vy).min(0.04); }
    } else if vy < -0.1 {
        force = 0.0;
        new_vy = vy * 0.8;
    }
    (new_vy + force, force)
}
/// `ItemPhysicServer.update` horizontal damping in fluid, 1 / (1.2 * viscosity).
pub fn fluid_drag(viscosity: f64) -> f64 { 1.0 / (1.2 * viscosity.max(1.0)) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_config_round_trips() {
        assert_eq!(parse_config(DEFAULT_CONFIG), Config::default());
    }
    #[test]
    fn upstream_materials_are_recognised() {
        for id in ["minecraft:oak_planks","minecraft:oak_log","minecraft:white_wool","minecraft:cobweb","minecraft:oak_boat","minecraft:apple","minecraft:feather"] {
            assert!(is_swimming(id), "{id}");
        }
        assert!(!is_swimming("minecraft:stone"));
        assert!(is_burning("minecraft:book"));
        assert!(!is_burning("minecraft:iron_ingot"));
        assert!(undestroyable("minecraft:nether_star", &General::default()));
    }
    #[test]
    fn buoyancy_matches_java_formula() {
        let (vy, force) = buoyancy_force(0.0, true, false, 1.0);
        assert!((force - 0.04).abs() < 1e-9 && (vy - 0.04).abs() < 1e-9);
        let (vy2, force2) = buoyancy_force(-0.2, false, false, 1.0);
        assert_eq!(force2, 0.0);
        assert!((vy2 + 0.16).abs() < 1e-9);
        assert!((fluid_drag(1.0) - 1.0/1.2).abs() < 1e-9);
    }
}
