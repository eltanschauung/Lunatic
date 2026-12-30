//! Chen's two ways of letting go, one at a time and each until she calls it off: feral, she hits
//! harder, runs faster and leaves wounds that bleed as Koishi's knife does; possessed by her
//! shikigami, she is faster still and Touhou Items fires danmaku from her empty off hand while she
//! has [`POSSESSED_TAG`]. Both leave her with less health.

use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex};

use mod_api::{ActiveEffect, AttributeModifier, AttributeOperation, Identifier, ModifierLifetime, PlayerRef, ServerHost};

pub const CHEN: &str = "lunatic:chen";
const FERAL_TAG: &str = "lunatic.chen_feral";
pub const POSSESSED_TAG: &str = "lunatic.chen_possession";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Feral,
    Possessed,
}

impl Mode {
    fn tag(self) -> &'static str {
        match self {
            Mode::Feral => FERAL_TAG,
            Mode::Possessed => POSSESSED_TAG,
        }
    }
}

/// Damage, speed (as the Speed effect's levels, a fifth each) and health a mode gives.
fn gifts(mode: Option<Mode>) -> [f64; 3] {
    match mode {
        Some(Mode::Feral) => [2.0, 0.2, -2.0],
        Some(Mode::Possessed) => [0.0, 0.4, -4.0],
        None => [0.0; 3],
    }
}

const STATS: [(&str, &str, AttributeOperation); 3] = [
    ("minecraft:attack_damage", "lunatic:chen_harm", AttributeOperation::AddValue),
    ("minecraft:movement_speed", "lunatic:chen_speed", AttributeOperation::AddMultipliedTotal),
    ("minecraft:max_health", "lunatic:chen_health", AttributeOperation::AddValue),
];

/// Koishi's knife's own numbers: one hit in four, for two to four seconds.
const BLEEDS: f32 = 0.25;
pub(crate) const BLEEDING: &str = "lunatic:bleeding";

/// What each Chen has of it now, by entity id: a respawn is a new body.
static NOW: LazyLock<Mutex<HashMap<i32, Mode>>> = LazyLock::new(Default::default);
static WOUNDS: LazyLock<Mutex<Vec<(i32, i32)>>> = LazyLock::new(Default::default);

pub(crate) fn bleed_ticks(roll: f32) -> i32 {
    20 * (2 + ((roll * 3.0) as i32).clamp(0, 2))
}

/// From the damage hook: a melee hit of `hitter`'s.
pub fn hit(hitter: i32, victim: i32) {
    if NOW.lock().is_ok_and(|n| n.get(&hitter) == Some(&Mode::Feral))
        && crate::abilities::roll() < BLEEDS
        && let Ok(mut w) = WOUNDS.lock()
        && w.len() < 64
    {
        w.push((victim, bleed_ticks(crate::abilities::roll())));
    }
}

fn wear(host: &mut dyn ServerHost, p: PlayerRef, mode: Option<Mode>) {
    let Some(living) = host.living(p.entity()) else { return };
    for ((stat, id, how), amount) in STATS.into_iter().zip(gifts(mode)) {
        let Some(id) = Identifier::parse_namespaced(id) else { continue };
        if amount == 0.0 {
            let _ = living.remove_attribute_modifier(host, stat, &id);
        } else {
            let _ = living.replace_attribute_modifier(host, stat, AttributeModifier::new(id, amount, how), ModifierLifetime::Transient);
        }
    }
    crate::perks::no_more_than_full(host, living);
}

impl Mode {
    fn spell(self) -> &'static str {
        match self {
            Mode::Feral => crate::arts::FERAL_SPELL,
            Mode::Possessed => crate::arts::POSSESSION_SPELL,
        }
    }
}

fn mode_of(tags: &[String]) -> Option<Mode> {
    [Mode::Feral, Mode::Possessed].into_iter().find(|m| tags.iter().any(|t| t == m.tag()))
}

/// The spell: into `mode`, out of it if she is in it already.
pub fn turn(host: &mut dyn ServerHost, p: PlayerRef, mode: Mode) -> String {
    let entity = p.entity();
    let was = mode_of(&entity.tags(host).unwrap_or_default());
    if let Some(was) = was {
        let _ = entity.remove_tag(host, was.tag());
    }
    let name = match mode {
        Mode::Feral => "Feral",
        Mode::Possessed => "Possession",
    };
    if was == Some(mode) {
        format!("{name} off")
    } else {
        let _ = entity.add_tag(host, mode.tag());
        format!("{name} on")
    }
}

/// Each server tick.
pub fn tick(host: &mut dyn ServerHost, players: &[(PlayerRef, Option<String>)]) {
    for (victim, ticks) in WOUNDS.lock().map(|mut w| std::mem::take(&mut *w)).unwrap_or_default() {
        let Some(living) = u32::try_from(victim).ok().and_then(|id| host.entity(id)).and_then(|e| host.living(e)) else { continue };
        if let Some(key) = host.effect_key(BLEEDING) {
            living.add_effect(host, &ActiveEffect::new(key, ticks, 0, false, true, true));
        }
    }
    let mut here = HashSet::new();
    for (p, character) in players {
        let entity = p.entity();
        let id = entity.id() as i32;
        here.insert(id);
        let mut mode = mode_of(&entity.tags(host).unwrap_or_default());
        if let Some(m) = mode
            && character.as_deref() != Some(CHEN)
            && !crate::all_mode::lent(p.uuid(), m.spell())
        {
            // Not known yet, just after joining, is not someone else.
            if character.is_some() {
                let _ = entity.remove_tag(host, m.tag());
            }
            mode = None;
        }
        let had = NOW.lock().ok().and_then(|n| n.get(&id).copied());
        if mode != had {
            wear(host, *p, mode);
            if let Ok(mut n) = NOW.lock() {
                match mode {
                    Some(m) => n.insert(id, m),
                    None => n.remove(&id),
                };
            }
        }
    }
    if let Ok(mut n) = NOW.lock() {
        n.retain(|id, _| here.contains(id));
    }
}

pub fn clear() {
    if let Ok(mut n) = NOW.lock() {
        n.clear();
    }
    if let Ok(mut w) = WOUNDS.lock() {
        w.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn she_bleeds_them_as_the_knife_does() {
        assert_eq!([0.0, 0.34, 0.5, 0.67, 0.999].map(bleed_ticks), [40, 60, 60, 80, 80]);
        NOW.lock().unwrap().insert(71, Mode::Feral);
        NOW.lock().unwrap().insert(72, Mode::Possessed);
        for _ in 0..400 {
            hit(71, 1);
            hit(72, 2);
            hit(73, 3);
            let mut w = WOUNDS.lock().unwrap();
            if w.len() > 40 {
                break;
            }
            assert!(w.iter().all(|w| w.0 == 1));
            w.shrink_to_fit();
        }
        let n = WOUNDS.lock().unwrap().len();
        assert!(n > 10, "{n}");
    }

    #[test]
    fn one_mode_at_a_time() {
        assert_eq!(mode_of(&[]), None);
        assert_eq!(mode_of(&["x".into(), POSSESSED_TAG.into()]), Some(Mode::Possessed));
        assert_eq!(gifts(Some(Mode::Feral)), [2.0, 0.2, -2.0]);
        assert_eq!(gifts(Some(Mode::Possessed)), [0.0, 0.4, -4.0]);
    }
}
