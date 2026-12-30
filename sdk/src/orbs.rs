// SPDX-License-Identifier: GPL-3.0-or-later
//! Reimu's yin-yang orbs, which Touhou Items keeps: while they circle her (it puts [`READY`] on her)
//! the Purification Rod sends them out in place of the ones she carries.
use mod_api::{PlayerRef, ServerHost};
use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};

const READY: &str = "thkaguyamod.orbs_ready";
const ROD: &str = "thkaguyamod.reimu_rod";

static CIRCLING: LazyLock<Mutex<HashSet<u128>>> = LazyLock::new(Default::default);
static ASKED: Mutex<Vec<u128>> = Mutex::new(Vec::new());

/// Her rod used: whether they go.
pub fn ask(player: u128) -> bool {
    let goes = CIRCLING.lock().is_ok_and(|mut c| c.remove(&player));
    if goes && let Ok(mut a) = ASKED.lock() {
        a.push(player);
    }
    goes
}

pub(crate) fn tick(host: &mut dyn ServerHost, players: &[PlayerRef]) {
    let asked = ASKED.lock().map(|mut a| std::mem::take(&mut *a)).unwrap_or_default();
    let mut ready = HashSet::new();
    for p in players {
        if asked.contains(&p.uuid()) {
            let _ = p.entity().add_tag(host, ROD);
        } else if p.entity().tags(host).unwrap_or_default().iter().any(|t| t == READY) {
            ready.insert(p.uuid());
        }
    }
    if let Ok(mut c) = CIRCLING.lock() {
        *c = ready;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_go_once() {
        CIRCLING.lock().unwrap().insert(0x0EB1);
        assert!(ask(0x0EB1) && !ask(0x0EB1) && !ask(0x0EB2));
    }
}
