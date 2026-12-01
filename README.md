# TreeCraft

**A procedural tree modeler - design trees node by node, in real time.**

TreeCraft is a standalone desktop tree modeler: a node graph drives generators (trunk, branches, leaves, fronds, roots), a CPU renderer shows the result as you edit, and the whole tree rebuilds live. Inspired by SpeedTree, built to be fast, approachable, and fully under your control.

![TreeCraft](docs/assets/hero.jpg)

- **Website & docs:** https://fpc-art.github.io/TreeCraft/
- **Download (Windows):** [latest release](https://github.com/fpc-art/TreeCraft/releases/latest/download/TreeCraft-windows.zip)

---

## Features

- **Node-graph generators** - trunk, branches, leaves, fronds, roots, knots, caps, cuts, flakes, zones, and photogrammetry nodes, arranged in a live graph.
- **Spine shaping** - length, radius, gravity, noise, path, twist, break, and **bifurcation** (branches fork into two arms).
- **Distribution** - absolute, proportional, stepped, phyllotaxy, interval, flood, and parent placement; opposite pairs sit flat/coplanar.
- **Skin** - polygons or SubD, radius tapering, displacement, and squash; or spine-only lines.
- **Multiple displacement layers** per branch, each with its own map and settings.
- **Forces & collisions** - direction, magnet, gnarl, twist, curl, planar, return, seasonal, and geometry forces; sphere/box/capsule/mesh colliders. Add, select, edit in the panel, move/rotate/scale with a gizmo, and pick per-generator which forces apply.
- **Wind** - preview sway, plus bones/joints for export.
- **Materials** - multi-map materials, material sets, leaf cutouts, and a seasonal cycle.
- **Export** - Wavefront OBJ; **external data** embeds textures in the file (or keeps them beside it).

## Screenshots

| Broadleaf | Conifer | Palm |
|---|---|---|
| ![Broadleaf](docs/assets/hero.jpg) | ![Conifer](docs/assets/conifer.jpg) | ![Palm](docs/assets/palm.jpg) |

## Download

Grab the latest Windows build from the [releases page](https://github.com/fpc-art/TreeCraft/releases/latest/download/TreeCraft-windows.zip). Unzip and run `treecraft.exe` - no installer.

## Build from source

TreeCraft is written in Rust ([eframe/egui](https://github.com/emilk/egui)).

```sh
cargo build --release --manifest-path app/Cargo.toml
# binary at app/target/release/treecraft.exe
```

## Documentation

Full documentation lives at **https://fpc-art.github.io/TreeCraft/docs.html** - the interface, every generator and panel, forces, wind, export, and keyboard shortcuts.
