# Logical Zoom for Horizon

Port of Logical Zoom by LogicalGeekBoy, mraspberry, wifi-left, cythorg, BJTMastermind, 0xJoeMama, OpenBagTwo, Ruben, Fulgar and R00tB33rMan (MIT, https://modrinth.com/mod/logical-zoom), started with Hopper and finished by hand. Not affiliated with Logical Zoom.

Hold **C** to zoom in about 4.3 times. While you zoom, the camera turns smoothly (like the cinematic camera) and, in first person, your hands and held item are hidden. Let go and everything is as before. The key can be changed in Controls, under Logical Zoom.

## How it was ported

- Hopper made the project (manifest, the key mapping and its lang file, and the `render_hand` hook for the original's hand mixin). Its verdict was *easy*: everything the original uses has a mapping.
- By hand: the zoom itself in the `zoom` hook (1 / 0.23, the original's zoom level, where the original scaled the projection matrix in a `GameRenderer.renderLevel` mixin), the smooth camera in `calculate_player_turn`, and hiding the hands in `render_hand`, with the original's default key C.
- Differences from the original: the original switched the `smoothCamera` option on while zooming and back after; this port turns the cinematic camera on for each mouse turn while zoomed, so the option itself is never changed.

## Tested

In game on Horizon build 11cd443 (2026-12-09), in first person with a sword in hand: holding C zooms in and hides the sword, mouse turns are smoothed while zoomed (one 200-unit move turned 0.5° in its frame, against 30° unzoomed), and letting go brings back the normal view and the sword.

## License

MIT, as the original: see [LICENSE](LICENSE).
