//! The Yorigami sisters' way with things: Jo'on's Fortune is a level higher than what she holds
//! has (Fortune I with none), and Shion's Unbreaking on whatever she wears or uses, up to IV.

use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};

const JOON: &str = "lunatic:yorigami_joon";
const SHION: &str = "lunatic:yorigami_shion";
/// The highest level Shion's extra one reaches.
pub const MOST_UNBREAKING: u32 = 4;

/// Jo'ons online, by entity id.
static JOONS: LazyLock<Mutex<HashSet<u32>>> = LazyLock::new(Default::default);

fn plays(player: u128, character: Option<&str>, who: &str) -> bool {
    character == Some(who) || crate::all_mode::has(player, who)
}

/// Once a second.
pub fn tick(players: &[(mod_api::PlayerRef, Option<String>)]) {
    if let Ok(mut j) = JOONS.lock() {
        *j = players.iter().filter(|(p, c)| plays(p.uuid(), c.as_deref(), JOON)).map(|(p, _)| p.entity().id()).collect();
    }
}

/// From the block loot hook: the level of `enchantment` its table reads for breaker `entity`.
pub fn fortune(enchantment: &str, entity: Option<u32>, level: u32) -> u32 {
    let hers = enchantment == "minecraft:fortune" && entity.is_some_and(|e| JOONS.lock().is_ok_and(|j| j.contains(&e)));
    if hers { level + 1 } else { level }
}

/// Whether wear on `player`'s things is Shion's.
pub fn is_shion(player: u128) -> bool {
    plays(player, crate::characters::of(player).as_deref(), SHION)
}

/// How often a point of wear gets past Unbreaking `level`, as its vanilla numbers say.
fn wears(level: u32, armour: bool) -> f32 {
    let l = level as f32;
    if level == 0 {
        1.0
    } else if armour {
        1.0 - 2.0 * l / (5.0 + 5.0 * l)
    } else {
        1.0 / (l + 1.0)
    }
}

/// Of the points that got past Unbreaking `level` on `item`, the share that would get past the next.
pub fn next_level(item: &str, level: u32) -> f32 {
    if level >= MOST_UNBREAKING {
        return 1.0;
    }
    let armour = ["_helmet", "_chestplate", "_leggings", "_boots"].iter().any(|end| item.ends_with(end));
    wears(level + 1, armour) / wears(level, armour)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shions_tools_wear_as_a_level_higher() {
        assert_eq!(next_level("minecraft:iron_pickaxe", 0), 0.5);
        assert!((wears(3, false) * next_level("minecraft:iron_pickaxe", 3) - 0.2).abs() < 1e-6);
        assert!((wears(3, true) * next_level("minecraft:iron_boots", 3) - 0.68).abs() < 1e-6);
        assert_eq!(next_level("minecraft:iron_pickaxe", 4), 1.0);
    }

    #[test]
    fn joons_fortune_is_one_higher() {
        JOONS.lock().unwrap().insert(77);
        assert_eq!(fortune("minecraft:fortune", Some(77), 3), 4);
        assert_eq!(fortune("minecraft:fortune", Some(77), 0), 1);
        assert_eq!(fortune("minecraft:silk_touch", Some(77), 0), 0);
        assert_eq!(fortune("minecraft:fortune", Some(78), 3), 3);
        assert_eq!(fortune("minecraft:fortune", None, 3), 3);
    }
}
