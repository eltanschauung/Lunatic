// SPDX-License-Identifier: GPL-3.0-or-later
// Rumia has steady lightmap vision even in the last ten seconds.
fn rumia_vision(game: &Game<'_>) -> std::ops::ControlFlow<f32> {
    if game.potions.effects.get("lunatic:rumia_night_vision").is_some() {
        std::ops::ControlFlow::Break(1.0)
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
