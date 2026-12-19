# DHMaps

Rust port of [DHMap 1.7.2](https://www.curseforge.com/minecraft/mc-mods/dhmaps/files/10313524) by RayRayBornAgain, with camera design credited upstream to VoxyMap by raben12paste.

The SDK key and screen hooks in src/integration/runtime.rs own the map screen. src/camera.rs projects the orbit and src/lib.rs applies the pose and fog distance through the client hooks. By default the map inherits the live sky, time and weather during entry, orbit and exit. The host draws its current terrain and LODs. No player teleport, terrain generation request or graphics setting change is needed.

Build with ./dev mods dhmaps from the MCR workspace. In an isolated world check the sky at dawn, noon and night with Metal on and off. Check M, pan, rotate, zoom, Space to recenter, Escape to return and K for Diorama. Verify the player is still at the original position.

## In-game settings

Initial orbit distance and pitch apply on M or Space. The distant fog switch changes map visibility only. The host still owns LOD generation and streaming. Check reopening and recentering after restart.

Daylight sets the map sky to noon. Clear weather hides rain and thunder on the map. Both are off by default. Each follows the orbit transition independently and leaves the world unchanged.

While the orbit map is focused the movement bindings pan its center relative to camera heading. Space resets it. Verify W after rotating 90 degrees and check the player stays in place.

With Diorama enabled the map reads its live list while open. Click a pin to open its existing Diorama editor. Save or Delete there. The handoff checks the dimension and creation time. U opens the list. Only terrain in the active dimension is rendered.
