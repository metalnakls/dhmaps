fn shared_surface(
    game: &Game<'_>,
    camera: glam::DVec3,
    out: &mut Vec<horizon_client::mesher::Vertex>,
) {
    #[cfg(mcr_mod = "diorama")]
    {
        if game.mod_screen() != Some("dhmaps") || !game.on("dhmaps") {
            return;
        }
        let Some((x, z)) = crate::game::dhmaps::terrain_center() else {
            return;
        };
        let center = ((x.floor() as i32) >> 4, (z.floor() as i32) >> 4);
        let uv = horizon_client::gfx::lightning::white_uv(&game.gui.atlas.font.white());
        crate::game::diorama::with_land(game, |tiles| {
            mod_dhmaps::shared::geometry(
                tiles,
                center,
                |key| game.world.chunks.contains_key(&key),
                |face, color| {
                    for p in face {
                        out.push(horizon_client::mesher::Vertex {
                            pos: [
                                (p[0] as f64 - camera.x) as f32,
                                (p[1] as f64 - camera.y) as f32,
                                (p[2] as f64 - camera.z) as f32,
                            ],
                            uv,
                            layer: 0,
                            color,
                            light: 240,
                            normal: [0; 4],
                            glint_uv: [0., 0.],
                        });
                    }
                },
            );
        });
    }
}
