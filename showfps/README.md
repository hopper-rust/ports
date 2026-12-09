# ShowFPS for Horizon

Port of ShowFPS by Minecraft_duda (MIT, https://modrinth.com/mod/showfps), started with Hopper and finished by hand. Not affiliated with ShowFPS.

Shows the frame rate in the HUD's top-left corner: red under 60, green from 60 to 120, blue above, on a dark box. Three options turn the counter, its box and its colours on or off, on Horizon's settings page or on a small screen the N key opens, as in the original. The counter hides while F3's debug screen takes that corner.

## How it was ported

- Hopper made the project (manifest, hooks, key mapping with the original's default N, lang file) and converted the key loop of the original's tick listener.
- By hand: the frame counter (Horizon has no FPS call, so the mod counts frames in `render_frame_pre`), the HUD drawing in `render_gui_post`, the three options as Horizon settings, and the N screen with Horizon's widgets instead of a Minecraft `Screen`.
- Differences from the original: see the table below.

## Tested

In game on Horizon build 11cd443 (2026-12-09, version 1.0.0): the counter shows and matches the game's own FPS, the colours follow the frame rate, N opens the screen, its buttons switch the options at once, Done closes it, and F3 and F1 hide the counter. First tested on f1bb66f (2026-11-24, version 0.1.0).

## Compared with the original

Checked against the original's source (github.com/minecraft-duda/ShowFPS, 1.9.0) and its 2.0.0 jar for Minecraft 26.3, which has the same classes, methods, language files and icon:

| | Original 2.0.0 | This port |
| --- | --- | --- |
| Counter | `N FPS` at 10, 10, shadowed text | the same text, in the HUD's top-left corner slot (so it stacks with other mods' boxes) |
| Colours | red under 60, green 60 to 120, blue above | the same |
| Box | `0x80000000`, 2 px around the text | the same |
| Hidden | with F3's debug screen, and with the HUD (F1) | the same |
| Frame rate | `Minecraft.getFps()` | counted by the mod each second (Horizon has no FPS call) |
| Options | Show FPS, Show Background, Color by FPS, all on by default | the same, also on Horizon's settings page |
| Settings screen | N opens it: title, three on/off buttons, Done | the same layout |
| Saved in | `config/showfps.json` | Horizon's mod settings |
| Languages | English, Chinese | English, Chinese |
| Icon | the original's | the same |

The original also draws its counter just under the chat; Horizon's HUD hook draws after the HUD, so here the chat doesn't cover it.

## Versions

- 1.0.0: the original's Chinese translation and icon added, and pinned to Horizon 11cd443. 0.1.0 was pinned to f1bb66f, which the launcher no longer has since Horizon moved to its own download mirror, so it refused to build 0.1.0.

## License

MIT, as the original: see [LICENSE](LICENSE).
