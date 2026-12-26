// SPDX-License-Identifier: GPL-3.0-or-later
//! Mob AI runs with a scoped mob view. Sample the player's actual effects during
//! the player turn, so both brain and goal target setters use the same decision.
use mod_api::{EntityRef, Host, PlayerRef};
use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, RwLock};

const KOISHI: &str = "lunatic:komeiji_koishi";

#[derive(Default)]
struct Roster<E> {
    selected: HashSet<u128>,
    hidden: HashMap<u128, E>,
}

impl<E: Copy + Eq> Roster<E> {
    fn select(&mut self, uuid: u128, character: Option<&str>) {
        if character == Some(KOISHI) {
            self.selected.insert(uuid);
        } else {
            self.selected.remove(&uuid);
            self.hidden.remove(&uuid);
        }
    }

    fn sample(&mut self, uuid: u128, entity: E, reveal_ticks: i32) {
        if reveal_ticks == 0 && self.selected.contains(&uuid) {
            self.hidden.insert(uuid, entity);
        } else {
            self.hidden.remove(&uuid);
        }
    }

    fn filter(&self, target: &mut Option<E>) {
        if target.is_some_and(|id| self.hidden.values().any(|&other| other == id)) {
            *target = None;
        }
    }
}

fn selections(bytes: &[u8]) -> HashSet<u128> {
    mod_api::serde_json::from_slice::<HashMap<String, String>>(bytes)
        .unwrap_or_default()
        .into_iter()
        .filter(|(uuid, id)| uuid.len() == 32 && id == KOISHI)
        .filter_map(|(uuid, _)| u128::from_str_radix(&uuid, 16).ok())
        .collect()
}

static ROSTER: LazyLock<RwLock<Roster<EntityRef>>> = LazyLock::new(|| {
    RwLock::new(Roster {
        selected: HashSet::new(),
        hidden: HashMap::new(),
    })
});

pub fn start(host: &dyn Host) {
    // The fork persists the authenticated UUID as 32 lowercase hex digits.
    let selected = std::fs::read(host.instance_dir().join("character-selections.json"))
        .map(|bytes| selections(&bytes))
        .unwrap_or_default();
    *ROSTER.write().unwrap() = Roster {
        selected,
        hidden: HashMap::new(),
    };
}

pub fn select(uuid: u128, character: Option<&str>) {
    ROSTER.write().unwrap().select(uuid, character);
}

pub fn update(host: &dyn Host, player: PlayerRef) {
    if !ROSTER.read().unwrap().selected.contains(&player.uuid()) {
        return;
    }
    let ticks = host
        .effect_key("lunatic:revealed")
        .and_then(|key| host.living(player.entity())?.effect(host, key))
        .map_or(0, |effect| effect.duration);
    ROSTER
        .write()
        .unwrap()
        .sample(player.uuid(), player.entity(), ticks);
}

pub fn filter(target: &mut Option<mod_api::LivingRef>) {
    let mut entity = target.map(|living| living.entity());
    ROSTER.read().unwrap().filter(&mut entity);
    if entity.is_none() {
        *target = None;
    }
}

pub fn logout(uuid: u128) {
    ROSTER.write().unwrap().hidden.remove(&uuid);
}

pub fn stop() {
    let mut roster = ROSTER.write().unwrap();
    roster.selected.clear();
    roster.hidden.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_roster_and_reveal() {
        let selected = selections(br#"{"000000000000000000000000000000ab":"lunatic:komeiji_koishi","000000000000000000000000000000cd":"lunatic:cirno","bad":"lunatic:komeiji_koishi"}"#);
        assert_eq!(selected, HashSet::from([0xab]));
        assert!(selections(b"{").is_empty());
        let mut roster = Roster {
            selected,
            ..Roster::<u32>::default()
        };
        let visible = |r: &Roster<u32>, mut target| {
            r.filter(&mut target);
            target
        };
        for ticks in [0, 1200, 1, -1, 0] {
            roster.sample(0xab, 7, ticks);
            roster.sample(0xcd, 8, 0);
            assert_eq!(visible(&roster, Some(7)), (ticks != 0).then_some(7));
            assert_eq!(visible(&roster, Some(8)), Some(8));
            assert_eq!(visible(&roster, None), None);
        }
        roster.sample(0xab, 9, 0);
        assert_eq!(visible(&roster, Some(7)), Some(7));
        roster.select(0xab, None);
        assert_eq!(visible(&roster, Some(9)), Some(9));
        roster.select(0xcd, Some(KOISHI));
        roster.sample(0xcd, 8, 0);
        assert_eq!(visible(&roster, Some(8)), None);
        roster.select(0xcd, Some("lunatic:cirno"));
        assert_eq!(visible(&roster, Some(8)), Some(8));
    }
}
