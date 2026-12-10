# Hopper ports

Fabric and NeoForge client mods ported to [Horizon](https://playhorizon.dev) with [Hopper](https://usehopper.dev), one folder per mod. Each one is tested in game before it is released.

**Hopper is not an official Horizon or Sunrise project, and these ports are not made by the original mods' authors.** Each port credits the mod it comes from.

| Mod | Original | License |
| --- | --- | --- |
| [ShowFPS](showfps) | [ShowFPS](https://modrinth.com/mod/showfps) by Minecraft_duda | MIT |
| [Logical Zoom](logical_zoom) | [Logical Zoom](https://modrinth.com/mod/logical-zoom) by LogicalGeekBoy and others | MIT |

## How it's laid out

Each folder is a whole Horizon mod project, as `cargo horizon-mod new` makes one:

```
showfps/
  Cargo.toml
  horizon-mod.toml   # id, version, the Horizon build it's pinned to, credits
  LICENSE            # the original mod's license, kept as it is
  README.md          # what it does, how it was ported, how it was tested
  src/
  assets/
```

Every folder has its own license: **the license of the mod it ports.** There is no license for the repository as a whole.

## Building one

```sh
cd showfps
cargo horizon-mod build
```

The first `cargo horizon-mod` command fetches the pinned Horizon SDK into `.horizon/`.

## Checks

GitHub runs [`check.yml`](.github/workflows/check.yml) on every pull request, on main and once a day. For each port it runs Horizon's own tool: `cargo horizon-mod check` (it still builds for the Horizon build it's pinned to) and `cargo horizon-mod fits` (it also fits the newest Nightly on Horizon's download mirror). A port that stops fitting a new Nightly fails the daily run, so it can be repinned and re-released before players find out.

## Releases

Each mod is released on its own, tagged `<id>-v<version>` (for example `showfps-v0.1.0`), with its `.hmod` attached. These ports are **not on the Horizon registry**: download the `.hmod` from its release and add it in the Horizon launcher. [usehopper.dev/ports](https://usehopper.dev/ports) lists them with a link to each release.

## Adding a port

1. The original's license must allow a port (Hopper checks this first). Keep its `LICENSE` and copyright notices, and credit it in `README.md` and `credits` in `horizon-mod.toml`.
2. Add the mod as a new folder, and say in its README how it was ported and how you tested it in game.
3. Open a pull request. Once it's merged and released, list it in Hopper's [`ports/`](https://github.com/hopper-rust/hopper/tree/main/ports) folder with its release as `download` and its folder as `source`, so usehopper.dev shows it as already ported.

A port you keep in your own repository doesn't need to be here: list it in Hopper's `ports/` folder all the same, with its registry id or its own release and source.
