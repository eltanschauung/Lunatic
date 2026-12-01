// SPDX-License-Identifier: GPL-3.0-or-later
fn rumia_dawn(game: &mut Game<'_>) {
    if (!game.world.shape.sky_light || game.world.day_time.rem_euclid(24000) < 13000)
        && let Some(index) = game
            .potions
            .effects
            .get(crate::game::lunatic_rumia::VISION)
            .and_then(|effect| effect.registry_index)
    {
        game.remove_player_effects(Some(index));
    }
}
