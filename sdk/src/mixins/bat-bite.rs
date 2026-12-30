// SPDX-License-Identifier: GPL-3.0-or-later
// A bat (`mod_lunatic::bat`) may bite what it looks at, and does nothing else with its hands.
use super::Game;

/// A click by a bat playing on their own or hosting: the game would only forget it.
pub(in crate::game) fn clicked(game: &mut Game<'_>) {
    if game.magic_is_bat() && game.screen == super::Screen::Playing && game.title.is_none() && game.attack_clicks.take_tick() > 0 {
        // With nothing in its hand.
        let slot = game.selected;
        let held = game.stack_in_mut(slot).take();
        game.attack();
        *game.stack_in_mut(slot) = held;
    }
}

/// The same on a server, which hears of it as of any other blow.
pub(in crate::game) fn clicked_remote(game: &mut Game<'_>) {
    if let Some((i, distance, _)) = game.mob_hit()
        && game.before_block(distance)
    {
        game.remote_attack_entity(game.mobs[i].id as i32, distance);
    }
    game.remote_swing_packet();
}
