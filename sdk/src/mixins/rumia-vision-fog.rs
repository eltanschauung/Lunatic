// SPDX-License-Identifier: GPL-3.0-or-later
// Fog has its own vision reader on c666da0. Darkness still suppresses this path.
fn rumia_fog(game: &Game<'_>) -> std::ops::ControlFlow<f32> {
    let effects = &game.potions.effects;
    if effects.get("darkness").is_none()
        && effects.get("lunatic:drunk").is_none()
        && effects.get("lunatic:rumia_night_vision").is_some()
    {
        std::ops::ControlFlow::Break(1.0)
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
