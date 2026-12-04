fn mods_search_text(
    game: &mut crate::game::Game<'_>,
    text: &str,
) -> ::core::ops::ControlFlow<Result<()>> {
    if game.ui.options.page() == horizon_client::options_ui::Page::Mods
        && game.ui.options.typing()
        && (game.title.is_some() || game.screen == crate::game::Screen::Options)
    {
        game.ui.options.type_text(&game.gui.atlas, text);
        return ::core::ops::ControlFlow::Break(Ok(()));
    }
    ::core::ops::ControlFlow::Continue(())
}
