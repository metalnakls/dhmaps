fn dhmaps_screen_drag(
    game: &crate::game::Game<'_>,
    screen: &mod_api::ScreenView<'_>,
    delta: [f32; 2],
    canceled: &mut bool,
) {
    crate::game::dhmaps::screen_drag(game, screen, delta, canceled);
}
