# Changelog

## Unreleased
- Add hierarchical scene graph with metadata and snapshot views.
- Wire world/player/camera nodes into simulation, exposing world transforms in `FrameOutcome`.
- Add snapshot byte encode/decode and richer checksums that include scene data.
- Seed default world/camera/static nodes and expose helpers to spawn static geometry.
- Add scene node flags plus filtered transform buffers for renderers/consumers.
- Implement simple projectile physics (spawn, gravity, lifetime, ground removal) with telemetry.
- Add projectile collision/hit events against ground, player, and static nodes.
- Add damage payloads, hit callbacks, and explicit static colliders (Sphere/AABB) for projectile collision.
- Add swept projectile collision to reduce tunneling and apply damage to player health when no callback is installed.
- Add basic tooling hooks: log buffer, profiler counters, materials/mesh nodes, and renderer-facing transform buffer.
