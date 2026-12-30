// SPDX-License-Identifier: GPL-3.0-or-later
//! A vampire in bat form bites with whatever they click on: weak, whatever they hold, but it drinks.
//! Now and then the wound bleeds, as one of Koishi's knife does.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use mod_api::{ActiveEffect, PlayerRef, ServerHost};

const FORM: &str = "lunatic:bat_transformation";
const BITE: f32 = 2.0;
/// What one bite heals, and the ticks before another drinks again.
const DRINKS: f32 = 2.0;
const REST: u64 = 20;
const BLEEDS: f32 = 0.25;

#[derive(Default)]
struct Bats {
    now: u64,
    /// By entity id: when they may drink again.
    out: HashMap<i32, u64>,
    bites: Vec<(i32, i32)>,
}

static BATS: LazyLock<Mutex<Bats>> = LazyLock::new(Default::default);

impl Bats {
    fn bite(&mut self, by: i32, victim: i32) -> Option<f32> {
        let next = self.out.get_mut(&by)?;
        if self.now >= *next {
            *next = self.now + REST;
            self.bites.push((by, victim));
        }
        Some(BITE)
    }
}

/// From the damage hook, a melee hit of `by`'s: what it does instead, if they are a bat.
pub fn bite(by: i32, victim: i32) -> Option<f32> {
    BATS.lock().ok()?.bite(by, victim)
}

/// Each server tick.
pub fn tick(host: &mut dyn ServerHost, players: &[(PlayerRef, Option<String>)], tick: u64) {
    let bites = BATS.lock().map(|mut b| std::mem::take(&mut b.bites)).unwrap_or_default();
    for (by, victim) in bites {
        if let Some(l) = u32::try_from(by).ok().and_then(|id| host.entity(id)).and_then(|e| host.living(e)) {
            l.heal(host, DRINKS);
        }
        if crate::abilities::roll() < BLEEDS
            && let Some(l) = u32::try_from(victim).ok().and_then(|id| host.entity(id)).and_then(|e| host.living(e))
            && let Some(key) = host.effect_key(crate::chen::BLEEDING)
        {
            l.add_effect(host, &ActiveEffect::new(key, crate::chen::bleed_ticks(crate::abilities::roll()), 0, false, true, true));
        }
    }
    let Some(form) = host.effect_key(FORM) else { return };
    let now: Vec<i32> = players
        .iter()
        .map(|(p, _)| p.entity())
        .filter(|e| host.living(*e).is_some_and(|l| l.effect(host, form).is_some()))
        .map(|e| e.id() as i32)
        .collect();
    if let Ok(mut b) = BATS.lock() {
        b.now = tick;
        b.out.retain(|id, _| now.contains(id));
        for id in now {
            b.out.entry(id).or_insert(0);
        }
    }
}

pub fn clear() {
    if let Ok(mut b) = BATS.lock() {
        *b = Bats::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bat_bites_weakly_and_drinks_once_a_second() {
        let mut b = Bats { now: 100, out: [(5, 0)].into(), bites: vec![] };
        assert_eq!(b.bite(6, 9), None, "no bat");
        assert_eq!((b.bite(5, 9), b.bite(5, 9)), (Some(BITE), Some(BITE)));
        assert_eq!(b.bites, [(5, 9)]);
        b.now += REST;
        b.bite(5, 9);
        assert_eq!(b.bites.len(), 2);
    }
}
