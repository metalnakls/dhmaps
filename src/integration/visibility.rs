fn dhmaps_visibility(game: &mut crate::game::Game<'_>) -> std::ops::ControlFlow<Result<bool>> {
    use std::ops::ControlFlow::*;
    if !game.on("dhmaps") || game.title.is_some() || game.pending_entry.is_some() {
        return Continue(());
    }
    let Some(player) = game.native_player() else { return Continue(()); };
    let original = game.streaming.radius;
    let Some(reach) = mod_dhmaps::state(|m| m.as_ref()
        .filter(|o| o.weight() > 0.)
        .map(|o| o.draw_radius([player.x, player.y, player.z], original)))
    else { return Continue(()); };

    // The occlusion walk is rooted at the gameplay eye and can exclude
    // exposed sections seen from above. Only change the draw pass, never
    // the streaming tick, server distance, player or stored preferences.
    let culling = game.settings.horizon.cave_culling;
    let panorama = game.settings.extras.menu_panorama;
    game.settings.horizon.cave_culling = false;
    game.streaming.radius = reach;
    let result = game.render_with(|renderer, frame| {
        renderer.set_menu_panorama(panorama);
        horizon_client::spans::time("renderer", || renderer.render(frame))
    });
    game.streaming.radius = original;
    game.settings.horizon.cave_culling = culling;
    Break(result)
}
