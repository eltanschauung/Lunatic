// SPDX-License-Identifier: GPL-3.0-or-later
use super::Game;
use horizon_core::random::RandomSource;
use std::cell::RefCell;

pub(super) struct Hit {
    dimension: String,
    pub(super) id: u32,
    pub(super) ticks: i32,
}

thread_local! {
    static HITS: RefCell<Vec<Hit>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn record(game: &mut Game<'_>, id: u32) {
    if game.remote.is_some() || !game.on("lunatic")
        || !game.held().is_some_and(|s| s.item.as_ref() == "lunatic:koishi_knife")
    {
        return;
    }
    if game.world.random.next_int_bound(4).unwrap_or(1) != 0 {
        return;
    }
    let ticks = 20 * (2 + game.world.random.next_int_bound(3).unwrap_or(0));
    HITS.with_borrow_mut(|q| q.push(Hit { dimension: game.dim.id().into(), id, ticks }));
}

pub(super) fn take(dimension: &str) -> Vec<Hit> {
    HITS.with_borrow_mut(|queue| {
        let (here, other) = queue.drain(..).partition(|h| h.dimension == dimension);
        *queue = other;
        here
    })
}

pub(super) fn clear() {
    HITS.with_borrow_mut(Vec::clear);
}
