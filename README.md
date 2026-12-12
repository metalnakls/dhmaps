# DHMaps

Rust port of [DHMap 1.7.1](https://www.curseforge.com/minecraft/mc-mods/dhmaps) by RayRayBornAgain, with camera design credited upstream to VoxyMap by raben12paste.

The SDK key and screen hooks in src/integration/runtime.rs own the map screen. src/camera.rs projects the orbit and src/lib.rs applies the pose and lighting through the client hooks. The host draws its current terrain and LODs. No player teleport, terrain generation request or graphics setting change is needed.

Build with ./dev mods dhmaps from the MCR workspace. In an isolated world check K, pan, rotate, zoom, Space to recenter, Escape to return and M for Diorama. Verify the player is still at the original position.
