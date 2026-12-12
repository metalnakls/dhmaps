fn dhmaps_screen_key(
    game: &crate::game::Game<'_>,
    screen: &mod_api::ScreenView<'_>,
    key: &str,
    canceled: &mut bool,
) {
    crate::game::dhmaps::screen_key(game, screen, key, canceled);
}
