fn dhmaps_key(game: &mut crate::game::Game<'_>, key: &str, action: mod_api::KeyAction) {
    crate::game::dhmaps::key(game, key, action == mod_api::KeyAction::Press);
}
