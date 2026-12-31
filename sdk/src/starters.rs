// SPDX-License-Identifier: GPL-3.0-or-later
//! Items a character starts with that were added after a player chose them: handed out as they join,
//! once each, to whoever doesn't carry one.

/// These had Touhou Items' name before; one of those is the same thing.
const RENAMED: [&str; 14] = [
    "gap_pearl",
    "iku_ribbon",
    "kogasa_parasol",
    "momiji_scimitar",
    "murasa_anchor",
    "nue_trident",
    "ran_shikigami_card",
    "reisen_gun",
    "roukanken",
    "suwako_iron_ring",
    "tenshi_keystone_drill",
    "third_eye",
    "throwing_knives",
    "yuyuko_fan",
];

/// Whether `held` is the starting item `item`.
pub fn same(item: &str, held: &str) -> bool {
    item == held
        || item
            .strip_prefix("lunatic:")
            .is_some_and(|name| RENAMED.contains(&name) && held.strip_prefix("thkaguyamod:") == Some(name))
}

/// Whether an entry is a character's own thing, not food, flowers or a handful of something.
pub fn own(item: &str, most: u32) -> bool {
    most == 1 && !item.is_empty() && !item.starts_with("minecraft:")
}

/// Which of `items` to give, all of them then counting as offered. What is carried is offered too,
/// so putting it away and joining again brings no second one.
pub fn missing<'a>(items: impl IntoIterator<Item = &'a str>, carried: &[String], offered: &mut Vec<String>) -> Vec<&'a str> {
    let mut give = Vec::new();
    for item in items {
        if offered.iter().any(|o| same(item, o)) {
            continue;
        }
        offered.push(item.to_owned());
        if !carried.iter().any(|held| same(item, held)) {
            give.push(item);
        }
    }
    give
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_item_comes_once_and_only_to_those_without_it() {
        let mut offered = Vec::new();
        assert_eq!(missing(["lunatic:junko_spell_card"], &[], &mut offered), ["lunatic:junko_spell_card"]);
        assert!(missing(["lunatic:junko_spell_card"], &[], &mut offered).is_empty());
        let mut offered = Vec::new();
        assert!(missing(["lunatic:murasa_anchor"], &["thkaguyamod:murasa_anchor".into()], &mut offered).is_empty());
        assert!(missing(["lunatic:murasa_anchor"], &[], &mut offered).is_empty(), "put away, then asked for again");
        let mut offered = vec!["thkaguyamod:third_eye".to_owned()];
        assert!(missing(["lunatic:third_eye"], &[], &mut offered).is_empty(), "had it under its old name");
    }

    #[test]
    fn food_and_handfuls_are_no_new_items() {
        assert!(own("lunatic:reisen_gun", 1));
        assert!(!own("minecraft:cookie", 16) && !own("minecraft:cooked_cod", 1) && !own("lunatic:yin_yang_orb_homing", 12) && !own("", 1));
        assert!(!same("lunatic:hourai_elixir", "thkaguyamod:hourai_elixir"));
    }
}
