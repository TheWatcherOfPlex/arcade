# Arcade

Arcade is a personal fork of [Irori](https://github.com/irori-app/irori). The first pass changes presentation defaults while retaining the existing native launcher, stores, library tools, emulator features, and controller navigation. The original license and attribution remain in place.

## Appearance

- The default desktop theme is Arcade Night: black and charcoal surfaces, near-white text, and purple focus and action colors.
- Arcade Day remains available as a light sibling. The original Irori and community themes remain in the gallery.
- The Arcade Big Screen theme uses dark pink-to-blue gradients with a purple midpoint and bright purple focus indicators.
- Opaque desktop surfaces and a solid library backdrop keep the appearance independent of the wallpaper and selected game's artwork. System accessibility overrides remain supported.
- Connecting a controller opens Big Screen. Hold Start, Options, or + for one second to open it from desktop mode. The existing setting can disable automatic entry.

## Controls

The existing gamepad reader recognizes Xbox, PlayStation and Nintendo families. PS3 devices use the shared PlayStation navigation and glyph family. The controller must first be visible to Windows through a working driver; USB and Bluetooth behavior require tests on the actual devices. This fork does not install drivers or change Bluetooth pairing.

| Input | Xbox | PS3 / PS4 | Nintendo Switch |
| --- | --- | --- | --- |
| Select | A | Cross | A |
| Back | B | Circle | B |
| Move | D-pad / left stick | D-pad / left stick | D-pad / left stick |
| Change tabs | LB / RB | L1 / R1 | L / R |

Nintendo's A/B positions differ from Xbox; the existing family-aware mapping is preserved. Controller Studio retains remapping and glyph preferences. Mouse and keyboard controls remain available.

## Local preparation

Run the development build with an isolated `IRORI_HOME`, or place a `portable` marker beside the packaged executable. A portable package keeps its settings, cache, and library in that folder instead of another Irori installation's directories.

Game-library imports and game path setup are deferred until their final directories are supplied. This theme change contains no game records, drive targets, or mod-switching scripts. Use the separate local handoff for the Rockstar game inventory. Revalidate those paths before integration and exclude the other computer's export drive.

For initial local UI testing, keep Steam discovery, third-party launcher imports, automatic updates, and online refreshes off in that isolated profile. Do not enable the upstream self-updater on this fork: an upstream binary would replace Arcade's changes. Upstream source updates should be merged and rebuilt deliberately.

## Build and checks

The repository's engineering instructions remain in [AGENTS.md](AGENTS.md). Use its pinned Rust toolchain, or a compatible installed newer toolchain explicitly. The first local Windows build used Rust 1.98.1 with the unchanged lockfile.

```text
cargo build --locked --profile quick -p irori -p irori-sign-in -p irori-ext-host
python scripts/test_arcade_theme.py
cargo fmt --all -- --check
```

The additional contrast check covers both desktop modes, primary-button states, semantic labels, navigation focus, and the entire Big Screen gradient. Logical controller tests are independent of physical USB or Bluetooth validation.
