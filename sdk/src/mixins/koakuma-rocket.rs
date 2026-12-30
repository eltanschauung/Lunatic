// SPDX-License-Identifier: GPL-3.0-or-later
// Before a rocket pushes the local player's glide.
fn koakuma_rocket(game: &mut crate::game::Game<'_>) {
    let Some(p) = game.player.as_mut() else { return };
    let more = ::mod_lunatic::air::rocket(p.entity_id);
    if !p.fall_flying || more <= 0.0 {
        return;
    }
    let look = horizon_world::view_direction::view_vector(p.pitch, p.yaw);
    p.velocity.x += look.x * more;
    p.velocity.y += look.y * more;
    p.velocity.z += look.z * more;
}
