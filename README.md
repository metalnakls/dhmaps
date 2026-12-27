# DHMaps

Rust port of [DHMap 1.7.2](https://www.curseforge.com/minecraft/mc-mods/dhmaps/files/10313524) by RayRayBornAgain, with camera design credited upstream to VoxyMap by raben12paste.

The SDK key and screen hooks in src/integration/runtime.rs own the map screen. src/camera.rs projects the orbit and src/lib.rs applies the pose and fog distance through the client hooks. By default the map inherits the live sky, time and weather during entry, orbit and exit. The host draws its current terrain and LODs. No player teleport, terrain generation request or graphics setting change is needed.

Build with ./dev mods dhmaps from the MCR workspace. In an isolated world check the sky at dawn, noon and night with Metal on and off. Check M, pan, rotate, zoom, Space to recenter, Escape to return and K for Diorama. Verify the player is still at the original position.

## In-game settings

Initial orbit distance and pitch apply on M or Space. The distant fog switch changes map visibility only. The host still owns LOD generation and streaming. Check reopening and recentering after restart.

Daylight sets the map sky to noon. Clear weather hides rain and thunder on the map. Both are off by default. Each follows the orbit transition independently and leaves the world unchanged.

While the orbit map is focused the movement bindings pan its center relative to camera heading. Space resets it. Verify W after rotating 90 degrees and check the player stays in place.

With Diorama enabled the map reads its live list while open. Click a pin to open its existing Diorama editor. Save or Delete there. The handoff checks the dimension and creation time. U opens the list. Only terrain in the active dimension is rendered.

## Release layers

- `upstream/REVISION` identifies the original Fabric release. The upstream Java source is not bundled.
- `src/camera.rs` and the pose callbacks in `src/lib.rs` own the Rust orbit implementation. Camera roll fades out with the map transition.
- `src/shared.rs` and `src/integration/terrain.rs` add our shared terrain. The game adapter in `src/integration/runtime.rs` connects orbit position, picking and server pins to Diorama. Keep these changes separate from upstream reference updates.

With Diorama enabled on both ends, opening M requests missing surface chunks around the orbit center. The renderer draws depth-tested surface geometry for the active dimension while the map is open. It leaves loaded chunks and the player streaming origin alone. This is a bounded surface preview with approximate tint and lighting. It does not import distant terrain into the save.

Check with two players on a dedicated server. Pan to a chunk known only to the other player. Check height when placing a pin there. Reconnect and verify the pin is present. Change dimensions and check for stale geometry. Close M and check that shared surfaces disappear.

The orbit keeps shared terrain visible until Horizon reports a complete local mesh. The orbit visibility hook keeps resident chunks inside the camera draw radius and skips cave occlusion during the detached frame. It restores the gameplay radius and culling before returning. Verify oblique views, panning, zoom and closing the map over loaded terrain.
