fn end_portal_view(
    game: &crate::game::Game<'_>,
    view: &mod_api::WorldRenderView,
    draw: &mut horizon_client::world_geometry::WorldGeometry,
) {
    use horizon_client::containers::BlockEntity;
    use mod_api::{WorldDepth, WorldQuad};

    let mut quads = Vec::new();
    for (&(x, y, z), entity) in &game.world.block_entities {
        if !matches!(entity, BlockEntity::EndPortal) {
            continue;
        }
        let [x, y, z] = [f64::from(x), f64::from(y), f64::from(z)];
        if [x, y, z].into_iter().zip(view.camera).any(|(a, b)| (a - b).abs() > 64.0) {
            continue;
        }
        let top = y + 0.749;
        let quad = |x, y, z, size, color| WorldQuad::new(
            [[x,y,z],[x,y,z+size],[x+size,y,z+size],[x+size,y,z]],
            color, WorldDepth::Tested,
        );
        quads.push(quad(x, top, z, 1.0, 0xff060910));
        quads.push(quad(x, y + 0.376, z, 1.0, 0xff060910));
        for index in 0..5 {
            let hash = (x as i64).wrapping_mul(73856093) ^ (z as i64).wrapping_mul(19349663)
                ^ (index as i64 + 1).wrapping_mul(83492791);
            let dx = ((hash & 255) as f64 / 255.0 * 0.86) + 0.05;
            let dz = (((hash >> 12) & 255) as f64 / 255.0 * 0.86) + 0.05;
            let bright = ((view.game_time as f64 * 0.06 + index as f64).sin() * 18.0 + 74.0) as u32;
            let color = 0xff000000 | ((bright / 3) << 16) | (bright << 8) | (bright + 25);
            quads.push(quad(x+dx,top+0.0001,z+dz,0.025,color));
        }
        if quads.len() >= 3500 { break; }
    }
    let _ = draw.quads(&quads);
}
