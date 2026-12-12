fn dhmaps_screen_release(
    game: &crate::game::Game<'_>,
    screen: &mod_api::ScreenView<'_>,
    button: i32,
    canceled: &mut bool,
) {
    crate::game::dhmaps::screen_release(game, screen, button, canceled);
}
