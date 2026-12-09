# ShowFPS for Horizon

Port of ShowFPS by Minecraft_duda (MIT, https://modrinth.com/mod/showfps), started with Hopper and finished by hand. Not affiliated with ShowFPS.

Shows the frame rate in the HUD's top-left corner: red under 60, green from 60 to 120, blue above, on a dark box. Three options turn the counter, its box and its colours on or off, on Horizon's settings page or on a small screen the N key opens, as in the original. The counter hides while F3's debug screen takes that corner.

## How it was ported

- Hopper made the project (manifest, hooks, key mapping with the original's default N, lang file) and converted the key loop of the original's tick listener.
- By hand: the frame counter (Horizon has no FPS call, so the mod counts frames in `render_frame_pre`), the HUD drawing in `render_gui_post`, the three options as Horizon settings, and the N screen with Horizon's widgets instead of a Minecraft `Screen`.
- Differences from the original: the counter is placed with Horizon's corner layout (so it stacks with other mods' boxes) instead of at a fixed 10, 10, and the options are saved by Horizon instead of in `config/showfps.json`.

## Tested

In game on Horizon build 11cd443 (2026-12-09, version 0.1.1): the counter shows and matches the game's own FPS, the colours follow the frame rate, N opens the screen, its buttons switch the options at once, Done closes it, and F3 hides the counter. First tested on f1bb66f (2026-11-24, version 0.1.0).

## Versions

- 0.1.1: pinned to Horizon 11cd443. 0.1.0 was pinned to f1bb66f, which the launcher no longer has since Horizon moved to its own download mirror, so it refused to build 0.1.0. The code is the same.

## License

MIT, as the original: see [LICENSE](LICENSE).
