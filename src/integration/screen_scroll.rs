fn dhmaps_screen_scroll(
    game: &crate::game::Game<'_>,
    screen: &mod_api::ScreenView<'_>,
    scroll: [f64; 2],
    canceled: &mut bool,
) {
    crate::game::dhmaps::screen_scroll(game, screen, scroll, canceled);
}
