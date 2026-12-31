<p align="center">
  <img src="assets/icon.png" width="128" alt="FarisEDA icon">
</p>

# FarisEDA

FarisEDA is a desktop EDA (Electronic Design Automation) app for PCB design, built from scratch in Rust.
The first milestone (Phase 1) is a complete two-layer board editor: place footprints, assign nets, route
copper with vias, run a design rule check, and export a Gerber package.

## Screenshots

![Main editor](assets/screenshots/app.png)

*Main editor — built-in LED Blinker example board: footprint library and layer panel on the left, board
canvas in the middle, properties panel on the right.*

![Routing](assets/screenshots/route.png)

*Routing with the Route tool — click a pad, click to add corners, `X` drops a via and switches layers.*

![Dark theme](assets/screenshots/dark.png)

*Dark theme.*

![DRC](assets/screenshots/drc.png)

*Design rule check — violations are listed in the DRC panel and marked on the canvas.*

## Features

- **Board canvas** — zoom with wheel / pinch / `+` `-`, pan with middle-drag, fit with `Home` / `0`,
  grid with snapping, dark PCB-style canvas with cream chrome (light and dark themes).
- **Footprint library** — resistors, capacitors, LEDs, pin headers, diodes, crystals, switches and more,
  grouped by category, with a live preview; place with click, `R` rotates, `F` flips to the bottom side.
- **Nets** — create, rename and delete nets; assign pads with the Net tool or the Nets panel; unrouted
  connections show as a ratsnest.
- **Interactive routing** — click a pad to start, click to add corners, `X` drops a via and
  switches between `F.Cu` and `B.Cu`, click a pad on the same net to finish. Right-click / `Enter` /
  double-click ends the route; `Esc` cancels.
- **Selection & editing** — click, shift-click, or drag a box; drag to move (grid-snapped), arrow keys
  nudge one grid step (Shift = 5x), rotate, flip, delete; dragging or nudging a footprint stretches the
  tracks attached to its pads so the component stays wired up; unlimited undo / redo.
- **Design rule check** — minimum track width, clearance, hole size and edge clearance; issues are listed
  in the DRC panel and marked on the canvas; clicking an issue selects it.
- **Gerber export** — writes `F.Cu`, `B.Cu`, `F.SilkS`, `B.SilkS`, `F.Mask`, `B.Mask`, `Edge.Cuts`
  (Gerber RS-274X) and an Excellon drill file into a single ZIP with a README.
- **Projects** — save / open `.fedproj` files (JSON), unsaved-change prompts, built-in example board
  "LED Blinker", new board from scratch, board setup (size, outline, rules).
- **View options** — theme (system / light / dark), units (mm / mil), grid size, snap toggle, layer
  visibility.
- **Languages** — English, 中文, 日本語, Deutsch, العربية, Français, Español, Русский. Follows the macOS
  system language on first launch; switch at any time with **View → Language** (the choice is saved in
  `settings.json`). Arabic is shaped and laid out right-to-left, with the side panels mirrored.

## Keyboard shortcuts

| Key | Action |
| --- | --- |
| `1`–`7` | Select / Route / Via / Net / Measure / Rect / Poly tools |
| `X` | Switch copper layer (drops a via while routing) |
| `R` | Rotate selection or ghost footprint |
| `F` | Flip footprints to the other side |
| `Del` | Delete selection |
| `Esc` | Cancel tool / clear selection / close dialog |
| `Enter` | Finish route or close polygon outline |
| `G` | Toggle grid snapping |
| `Home` / `0` | Fit board |
| `+` / `-` | Zoom in / out |
| Arrow keys | Nudge selection by one grid step (Shift = 5x) |
| `Cmd+Z` / `Cmd+Shift+Z` | Undo / redo |
| `Cmd+A` | Select all |
| `Cmd+S` / `Cmd+Shift+S` | Save / Save As |
| `Cmd+N` / `Cmd+O` | New board / open board |
| `Cmd+E` | Export Gerber ZIP |
| `F9` | Run DRC |
| `Cmd+Q` | Quit |

## Build and run

Requirements: macOS (Apple Silicon), Rust toolchain (`cargo`).

```sh
cargo run -p fariseda-app
```

Pass a `.fedproj` path to open a board directly:

```sh
cargo run -p fariseda-app -- path/to/board.fedproj
```

### Tests

```sh
cargo test --workspace
```

`fariseda-core` has unit/integration tests for geometry, connectivity, DRC, Gerber output and project
files. `fariseda-app` has state-level tests and headless UI tests that drive the real egui interface with
synthetic pointer/keyboard events.

### Packaging (macOS DMG)

```sh
./packaging/build_dmg.sh
```

This builds the release binary, creates `dist/FarisEDA.app` (ad-hoc signed, with icon) and a drag-to-install
disk image `dist/FarisEDA-<version>-arm64.dmg`.

### Visual smoke test

```sh
FARISEDA_AUTOSHOT=/tmp/fariseda.png cargo run -p fariseda-app
# or a specific state (dark, shortcuts, about, setup, new, export, netdlg, drc, fp, nets, route)
FARISEDA_AUTOSHOT=/tmp/dark.png cargo run -p fariseda-app --example shot -- dark
# prefix lang:<code> to render in another UI language (en, zh, ja, de, ar, fr, es, ru)
FARISEDA_AUTOSHOT=/tmp/ar.png cargo run -p fariseda-app --example shot -- lang:ar:drc
```

## Project layout

```
crates/
  fariseda-core/   model, footprint library, geometry, connectivity, DRC, Gerber writer, project I/O
  fariseda-app/    eframe/egui desktop UI: canvas, panels, dialogs, theme; bin target `fariseda`
packaging/         DMG build script and install notes
assets/            app icon and README screenshots
```

## License

Apache-2.0
