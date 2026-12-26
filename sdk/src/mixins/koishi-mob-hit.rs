fn hit(game: &mut crate::game::Game<'_>, index: usize) {
    if let Some(id) = game.mobs.get(index).map(|mob| mob.id) {
        crate::game::koishi_knife::record(game, id);
    }
}
