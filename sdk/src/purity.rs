//! Junko's way with ore: gold, iron and copper drop as with Fortune two levels higher than what she
//! holds has, and come out smelted.

use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex};

use mod_api::{Identifier, ItemKey, ServerHost};

const JUNKO: &str = "lunatic:junko";
pub const MORE_FORTUNE: u32 = 2;
const SMELTS: [(&str, &str); 3] = [
    ("minecraft:raw_gold", "minecraft:gold_ingot"),
    ("minecraft:raw_iron", "minecraft:iron_ingot"),
    ("minecraft:raw_copper", "minecraft:copper_ingot"),
];

/// Junkos online, by entity id and by uuid.
static JUNKOS: LazyLock<Mutex<(HashSet<u32>, HashSet<u128>)>> = LazyLock::new(Default::default);
/// What each raw metal smelts into; found once, as the drop hook can't look items up.
static INGOTS: LazyLock<Mutex<HashMap<ItemKey, ItemKey>>> = LazyLock::new(Default::default);

/// Once a second.
pub fn tick(host: &dyn ServerHost, players: &[(mod_api::PlayerRef, Option<String>)]) {
    if let Ok(mut j) = JUNKOS.lock() {
        let hers = || players.iter().filter(|(p, c)| c.as_deref() == Some(JUNKO) || crate::all_mode::has(p.uuid(), JUNKO));
        *j = (hers().map(|(p, _)| p.entity().id()).collect(), hers().map(|(p, _)| p.uuid()).collect());
    }
    if let Ok(mut m) = INGOTS.lock()
        && m.is_empty()
    {
        let key = |id: &str| Identifier::parse_namespaced(id).and_then(|id| host.item_key(&id));
        m.extend(SMELTS.iter().filter_map(|(raw, ingot)| Some((key(raw)?, key(ingot)?))));
    }
}

/// Whether `block` is an ore she purifies: any gold, iron or copper ore, deepslate ones too.
pub fn ore(block: &str) -> bool {
    let name = block.split('[').next().unwrap_or(block);
    ["gold_ore", "iron_ore", "copper_ore"].iter().any(|o| name.ends_with(o))
}

/// From the block loot hook: the level of `enchantment` the table of `block` reads for `entity`.
pub fn fortune(enchantment: &str, entity: Option<u32>, block: Option<&str>, level: u32) -> u32 {
    let hers = enchantment == "minecraft:fortune"
        && block.is_some_and(ore)
        && entity.is_some_and(|e| JUNKOS.lock().is_ok_and(|j| j.0.contains(&e)));
    if hers { level + MORE_FORTUNE } else { level }
}

/// What she broke `block` for, smelted.
pub fn smelt(breaker: Option<u128>, block: Option<&str>, drops: &mut [mod_api::ItemDrop]) {
    if !block.is_some_and(ore) || !breaker.is_some_and(|b| JUNKOS.lock().is_ok_and(|j| j.1.contains(&b))) {
        return;
    }
    let Ok(ingots) = INGOTS.lock() else { return };
    for d in drops {
        if let Some(stack) = ingots.get(&d.stack.item()).and_then(|i| mod_api::ItemStack::new(*i, d.stack.count())) {
            d.stack = stack;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_levels_more_on_the_three_metals_only() {
        JUNKOS.lock().unwrap().0.insert(9901);
        let f = |block, level| fortune("minecraft:fortune", Some(9901), Some(block), level);
        assert_eq!(f("minecraft:deepslate_iron_ore", 3), 5);
        assert_eq!(f("minecraft:copper_ore[lit=false]", 0), 2);
        assert_eq!(f("minecraft:nether_gold_ore", 1), 3);
        assert_eq!(f("minecraft:diamond_ore", 3), 3);
        assert_eq!(fortune("minecraft:silk_touch", Some(9901), Some("minecraft:iron_ore"), 0), 0);
        assert_eq!(fortune("minecraft:fortune", Some(1), Some("minecraft:iron_ore"), 1), 1);
    }
}
