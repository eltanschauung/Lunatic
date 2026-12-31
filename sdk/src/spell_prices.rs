// SPDX-License-Identifier: GPL-3.0-or-later
//! What the spells take whose price isn't in their entry (it says 0): Touhou Items, Gensokyo Flight
//! or this mod takes it as they are cast. The Magic page shows it in place of "Cost: 0".

/// Saturation (then food), levels (VEXP first, at double), and what else.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Price {
    pub food: f32,
    pub levels: f32,
    pub more: &'static str,
}

const fn price(food: f32, levels: f32, more: &'static str) -> Option<Price> {
    Some(Price { food, levels, more })
}

pub fn of(spell: &str) -> Option<Price> {
    match spell.strip_prefix("lunatic:")? {
        "yin_yang_barrage" => price(1.0, 0.4, "needs an awake heart"),
        "comet_spark" => price(1.0, 0.4, "10 PE"),
        "hand_charge" => price(0.0, 0.0, "1 PE and 0.1 VEXP a second"),
        "orbs_on_off" | "bugs_on_off" | "charged_leap" | "vampire_night_vision" | "ambient_darkness" | "feral_mode" => price(0.0, 0.0, ""),
        "fairy_mist" => price(0.0, 0.0, "PE to fly in it outside Gensokyo"),
        "open_gap" => price(0.0, 0.0, "what a gap trip costs"),
        "copy_spell_card" => price(2.0, 4.0, "or more, and most of your PE, once cast"),
        "wolf_shield" => price(2.0, 0.0, "half your PE"),
        "jiang_shi_danmaku" | "freezing_danmaku" => price(1.0, 0.4, ""),
        "steal_danmaku" | "two_swords" => price(2.0, 0.0, ""),
        "cherry_tree" => price(2.0, 0.4, ""),
        "turnabout" | "dragon_stomp" => price(1.0, 0.0, ""),
        "lightning" => price(0.5, 0.5, "more for each charge"),
        "golden_tornado" => price(1.0, 0.4, "a wealth level for each charge past the first"),
        "gather_bugs" => price(1.0, 0.5, ""),
        "night_bug_storm" => price(0.5, 0.25, ""),
        "possession_mode" => price(0.125, 0.02, "a shot"),
        "ground_swim" => price(SWIM_FOOD, 0.1, "every 6 seconds of swimming"),
        "quadruple_barrier" | "princess_tenko" | "scarlet_meister" | "cranberry_trap" | "little_devils_updraft" | "winter_sign" | "purify_danmaku"
        | "reverse_needle" | "unidentified_seeds" | "tsunami" | "resurrection_butterfly" | "poison_raze" | "frog_statue" | "lava_eruption" | "rain"
        | "time_stop" | "queen_of_bubble" => price(1.0, 0.4, ""),
        _ => None,
    }
}

/// What a spell takes over the price in its entry.
pub fn also(spell: &str) -> Option<&'static str> {
    (spell == "lunatic:gigantification").then_some(", 1 XP level (VEXP first, at double)")
}

/// Half an exhaustion every 40 ticks of it.
const SWIM_FOOD: f32 = 0.375;

#[cfg(test)]
mod tests {
    #[test]
    fn no_spell_says_it_costs_nothing_when_it_does() {
        let magic: mod_api::serde_json::Value = mod_api::serde_json::from_str(include_str!("../assets/lunatic/horizon/magic.json")).unwrap();
        for s in magic["spells"].as_array().unwrap() {
            let id = s["id"].as_str().unwrap();
            let shown = s["cost"].as_i64().unwrap_or(0) + s["hunger"].as_i64().unwrap_or(0);
            assert!(shown > 0 || crate::passive_spells::is_passive(id) || super::of(id).is_some(), "{id}");
            assert!(shown == 0 || super::of(id).is_none(), "{id} has two prices");
        }
    }
}
