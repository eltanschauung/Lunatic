// SPDX-License-Identifier: GPL-3.0-or-later
fn visual_key(key: &'static str, game: &Game<'_>) -> &'static str {
    crate::game::lunatic_drunk::key(&game.potions.effects, key)
}
