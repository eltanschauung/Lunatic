//! Kasen: Strength I always, and a drink now and then from what she kills. The drinks are Touhou
//! Items' sake dishes and Ibaraki box. Hers turn a head only a little, last three minutes (five
//! for a lucky, long one), leave no dish behind, and are gone eight minutes after someone first carries them.

use mod_api::{Compound, HostTransaction, Identifier, ItemPlace, ItemResource, ItemStack, PlayerRef, RandomSource as _, ServerHost, Tag};

const KASEN: &str = "lunatic:ibaraki_kasen";
/// In a drink's custom data: 0 until someone carries it, then the game time it goes.
const MARK: &str = "lunatic_kasen_drink";
/// Of a hundred kills, how many leave a drink.
pub const CHANCE: i32 = 7;
/// How long one lasts once carried, in ticks.
pub const LASTS: i64 = 8 * 60 * 20;
/// How long what a drink does lasts at most: the long ones are the lucky ones.
const SIP_TICKS: i32 = 3 * 60 * 20;
const LUCKY_TICKS: i32 = 5 * 60 * 20;
/// What every one of them does besides: Nausea I for half a minute.
const QUEASY: (&str, i32, i32) = ("nausea", 0, 30 * 20);
/// Given again every second.
const STRENGTH_TICKS: i32 = 5 * 20;
/// The player's main inventory; the offhand is looked at too.
const SLOTS: i32 = 36;

pub const DRINKS: [&str; 24] = [
    "ibaraki_box",
    "hoshiguma_dish_speed",
    "hoshiguma_dish_speed_2",
    "hoshiguma_dish_speed_2_long",
    "hoshiguma_dish_speed_3",
    "hoshiguma_dish_strength",
    "hoshiguma_dish_strength_2",
    "hoshiguma_dish_strength_2_long",
    "hoshiguma_dish_strength_3",
    "hoshiguma_dish_healing",
    "hoshiguma_dish_healing_2",
    "hoshiguma_dish_healing_3",
    "hoshiguma_dish_regeneration",
    "hoshiguma_dish_regeneration_2",
    "hoshiguma_dish_regeneration_2_long",
    "hoshiguma_dish_regeneration_3",
    "hoshiguma_dish_fire_resistance",
    "hoshiguma_dish_fire_resistance_long",
    "hoshiguma_dish_night_vision",
    "hoshiguma_dish_night_vision_long",
    "hoshiguma_dish_water_breathing",
    "hoshiguma_dish_water_breathing_long",
    "hoshiguma_dish_invisibility",
    "hoshiguma_dish_invisibility_long",
];

fn is_her(player: u128) -> bool {
    crate::all_mode::has(player, KASEN) || crate::characters::of(player).as_deref() == Some(KASEN)
}

fn mark(until: i64) -> Tag {
    let mut data = Compound::new();
    data.insert(MARK.into(), Tag::Long(until));
    Tag::Compound(data)
}

/// When a drink of hers goes (0: nobody has carried it yet), or None for anything else.
fn until(stack: &ItemStack) -> Option<i64> {
    let components = stack.components()?;
    ["minecraft:custom_data", "custom_data"].iter().find_map(|k| match components.as_nbt().get(&(*k).into()) {
        Some(Tag::Compound(d)) => match d.get(&MARK.into()) {
            Some(Tag::Long(t)) => Some(*t),
            Some(Tag::Int(t)) => Some(i64::from(*t)),
            Some(Tag::Byte(t)) => Some(i64::from(*t)),
            _ => None,
        },
        _ => None,
    })
}

#[derive(Debug, PartialEq)]
enum Age {
    Fresh,
    Keeps,
    Gone,
}

/// The clock may have been set back (another world's time): one never lasts longer than it should.
fn age(until: i64, now: i64) -> Age {
    if until <= 0 || until > now + LASTS {
        Age::Fresh
    } else if now >= until {
        Age::Gone
    } else {
        Age::Keeps
    }
}

/// What one of hers does: the effect, its level above the first, and for how long.
fn sip(id: &str) -> Option<(&str, i32, i32)> {
    let name = id.strip_prefix("hoshiguma_dish_")?;
    let (name, lucky) = name.strip_suffix("_long").map_or((name, false), |n| (n, true));
    let (name, level) = match name.rsplit_once('_') {
        Some((n, "2")) => (n, 1),
        Some((n, "3")) => (n, 2),
        _ => (name, 0),
    };
    // The strongest were short already, and stay so.
    let ticks = match (name, level, lucky) {
        ("healing", ..) => return Some(("instant_health", level, 1)),
        ("regeneration", _, true) => 2400,
        ("regeneration", 2, _) => 450,
        ("regeneration", ..) => 900,
        (_, 2, _) => 1800,
        (.., true) => LUCKY_TICKS,
        _ => SIP_TICKS,
    };
    Some((name, level, ticks))
}

/// The item's own way to be drunk, with that effect and a little nausea.
fn drunk_as(id: &str) -> Compound {
    let mut how = Compound::new();
    how.insert("consume_seconds".into(), Tag::Float((if sip(id).is_some() { 1.0f32 } else { 1.6 }).to_bits()));
    how.insert("animation".into(), Tag::String("drink".into()));
    how.insert("sound".into(), Tag::String("minecraft:entity.generic.drink".into()));
    let effects = sip(id).into_iter().chain([QUEASY]).map(|(effect, level, ticks)| {
        let mut one = Compound::new();
        one.insert("id".into(), Tag::String(format!("minecraft:{effect}").as_str().into()));
        one.insert("duration".into(), Tag::Int(ticks));
        one.insert("amplifier".into(), Tag::Int(level));
        Tag::Compound(one)
    });
    let mut apply = Compound::new();
    apply.insert("type".into(), Tag::String("minecraft:apply_effects".into()));
    apply.insert("effects".into(), Tag::List(effects.collect()));
    how.insert("on_consume_effects".into(), Tag::List(vec![Tag::Compound(apply)]));
    how
}

fn drink(host: &dyn ServerHost, id: &str) -> Option<ItemStack> {
    let key = host.item_key(&Identifier::parse(&format!("thkaguyamod:{id}")).ok()?)?;
    let mut stack = ItemStack::new(key, 1)?;
    let mut line = Compound::new();
    line.insert("text".into(), Tag::String("From Kasen: gone 8 minutes after it's picked up".into()));
    line.insert("color".into(), Tag::String("light_purple".into()));
    line.insert("italic".into(), Tag::Byte(0));
    let mut patch = Compound::new();
    patch.insert("minecraft:custom_data".into(), mark(0));
    patch.insert("minecraft:lore".into(), Tag::List(vec![Tag::Compound(line)]));
    patch.insert("minecraft:consumable".into(), Tag::Compound(drunk_as(id)));
    patch.insert("!minecraft:use_remainder".into(), Tag::Compound(Compound::new()));
    stack.apply_components(&patch).ok()?;
    Some(stack)
}

/// From the death hook: `entity` died, `causing` its killer.
pub fn killed(host: &mut dyn ServerHost, entity: u32, causing: i32) {
    let Some(killer) = u32::try_from(causing).ok().filter(|id| *id != 0 && *id != entity) else { return };
    let hers = host.players().server_players().iter().any(|p| p.entity().id() == killer && is_her(p.uuid()));
    let Some(dead) = host.entity(entity).filter(|e| hers && host.mob(*e).is_some()) else { return };
    let (Some(level), Some(at)) = (dead.level(host), dead.position(host)) else { return };
    let Some(mut random) = level.random(host) else { return };
    let drops = random.next_int_between_inclusive(1, 100).is_ok_and(|n| n <= CHANCE);
    let which = random.next_int_between_inclusive(0, DRINKS.len() as i32 - 1).unwrap_or(0) as usize;
    level.set_random(host, random);
    if drops && let Some(stack) = drink(host, DRINKS[which.min(DRINKS.len() - 1)]) {
        let _ = level.spawn_item(host, at[0], at[1] + 0.5, at[2], stack, 10);
    }
}

/// Once a second for each player.
pub fn tick(host: &mut dyn ServerHost, p: PlayerRef) {
    if is_her(p.uuid())
        && let (Some(living), Some(key)) = (host.living(p.entity()), host.effect_key("minecraft:strength"))
        && living.health(host).is_some_and(|h| h > 0.0)
    {
        living.add_effect(host, &mod_api::ActiveEffect::new(key, STRENGTH_TICKS, 0, true, false, true));
    }
    let Some(now) = p.entity().level(host).and_then(|l| l.game_time(host)) else { return };
    let places = (0..SLOTS)
        .map(|slot| ItemPlace::PlayerSlot { player: p.uuid(), slot })
        .chain([ItemPlace::PlayerHand { player: p.uuid(), hand: mod_api::Hand::Off }]);
    for at in places {
        let Some(stack) = at.stack(host) else { continue };
        let Some(until) = until(&stack) else { continue };
        let age = age(until, now);
        if age == Age::Keeps {
            continue;
        }
        let kept = if age == Age::Fresh {
            let mut kept = stack.clone();
            let mut patch = Compound::new();
            patch.insert("minecraft:custom_data".into(), mark(now + LASTS));
            if kept.apply_components(&patch).is_err() {
                continue;
            }
            Some(ItemResource::of(&kept))
        } else {
            None
        };
        let (old, n) = (ItemResource::of(&stack), stack.count());
        let done = host.transaction(|host, tx| {
            let out = at.extract(host, tx, &old, n) == n;
            let back = kept.as_ref().is_none_or(|k| at.insert(host, tx, k, n) == n);
            if out && back { Ok(()) } else { Err(()) }
        });
        if done.is_ok() && age == Age::Gone {
            let _ = p.action_bar(host, mod_api::Text::literal("Kasen's drink faded away"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drink_lasts_eight_minutes_from_first_carried() {
        assert_eq!(LASTS, 9600);
        assert_eq!(age(0, 500), Age::Fresh);
        assert_eq!(age(500 + LASTS, 500), Age::Keeps);
        assert_eq!(age(500 + LASTS, 499 + LASTS), Age::Keeps);
        assert_eq!(age(500 + LASTS, 500 + LASTS), Age::Gone);
        assert_eq!(age(900_000, 500), Age::Fresh);
    }

    #[test]
    fn what_a_drink_does_lasts_three_minutes_or_five() {
        assert_eq!(sip("hoshiguma_dish_strength_2"), Some(("strength", 1, 3600)));
        assert_eq!(sip("hoshiguma_dish_fire_resistance"), Some(("fire_resistance", 0, 3600)));
        assert_eq!(sip("hoshiguma_dish_water_breathing_long"), Some(("water_breathing", 0, 6000)));
        assert_eq!(sip("hoshiguma_dish_healing_3"), Some(("instant_health", 2, 1)));
        assert_eq!(sip("ibaraki_box"), None);
        for id in DRINKS {
            let Some((effect, _, ticks)) = sip(id) else { continue };
            assert!(["speed", "strength", "instant_health", "regeneration", "fire_resistance", "night_vision", "water_breathing", "invisibility"].contains(&effect), "{id}");
            assert!(ticks <= LUCKY_TICKS);
        }
    }

    #[test]
    fn no_drink_is_listed_twice() {
        assert_eq!(DRINKS.iter().collect::<std::collections::HashSet<_>>().len(), DRINKS.len());
    }
}
