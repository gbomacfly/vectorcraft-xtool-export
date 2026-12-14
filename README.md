# xTool Studio export for VectorCraft

**English** · [Deutsch](README.de.md)

Two exporter plug-ins for [VectorCraft](https://getartcraft.com/apps/vectorcraft) that take a drawing to an
xTool laser:

| Plug-in | File | What you get |
|---|---|---|
| **xTool Studio Project** | `.xs` | An xTool Studio project: one layer each for cutting, scoring and fill engraving, every part already in millimetres at its place, and power, speed and passes per layer for the xTool M2. Double-click opens it in xTool Studio, ready to frame. |
| **SVG for xTool (mm)** | `.svg` | A clean SVG for Studio's import (or any other laser software): millimetre page, no transforms, red cut, blue score, black engrave, one group per process. |

Optionally a small macOS helper opens every new `.xs` from an export folder in xTool Studio by itself, so
**File › Export As** goes straight into Studio.

## Install

From the [releases](https://github.com/gbomacfly/vectorcraft-xtool-export/releases):

| File | Plug-in | Messages |
|---|---|---|
| `xtool-studio.wasm` | xTool Studio Project | German |
| `xtool-studio-en.wasm` | xTool Studio Project | English |
| `xtool-svg.wasm` | SVG for xTool (mm) | German |
| `xtool-svg-en.wasm` | SVG for xTool (mm) | English |

In VectorCraft choose **Object › Plug-ins › Install Plug-in…** (or open the `.wasm` with **File › Open**). The
menus and dialogs follow VectorCraft's interface language either way; the file only picks the language of the
warnings, because VectorCraft does not tell a plug-in which language it shows. Both variants of a plug-in have the
same id, so installing one replaces the other.

Exporters need no extra permissions: they read the document, VectorCraft writes the file.

## Use

**File › Export › Export As**, pick **xTool Studio Project** or **SVG for xTool (mm)**, choose name and folder,
then the options.

### What gets cut, scored or engraved

With **Process from: Colour** (default):

| In VectorCraft | In xTool Studio |
|---|---|
| red stroke | **Cut** (vector cutting), layer `#FE0002` |
| blue stroke | **Score** (vector engraving along the line), layer `#2366FF` |
| fill (any colour, gradient, pattern) and no red/blue stroke | **Engrave** (fill engraving), layer `#000000` |
| any other stroke without a fill | as set in **Other strokes**: cut (default), score or leave out |

"Red" is any colour close to pure red (R ≥ 70 %, G and B ≤ 35 %), "blue" any colour close to pure blue, in any
colour model. Export laser sheets from [solidcraft-laser-box](https://github.com/gbomacfly/solidcraft-laser-box)
with *everything on one layer (red)*: with *separate layers* its inner contours are blue and would be scored here
instead of cut. Or put them on layers named "Cut" in VectorCraft and use **Process from: Layer**.

With **Process from: Layer** the name of the VectorCraft layer decides; it may be a sublayer:

| Layer name contains | Process |
|---|---|
| `Schneid`, `Cut`, `Ausschnitt`, `Outline` | Cut |
| `Ritz`, `Score`, `Linie`, `Line`, `Mark` | Score |
| `Grav`, `Engrav`, `Fill`, `Füll` | Engrave |

Objects on other layers go by colour.

### Options

- **Machine**: *xTool M2* writes the laser settings into the project; *None* writes only the drawing and leaves
  machine and settings to xTool Studio.
- **Laser module** (M2): diode 40 W (default), 20 W, 10 W or infrared 3 W.
- **Position**: *As on the artboard*: the artboard's top-left corner is the laser's origin, so the layout stays
  as drawn. *At the origin*: the art moves to the origin with the **Margin**. **Artboard** picks which
  artboard counts.
- **Material thickness** (M2): goes into the project for the focus.
- **Cut / Score / Engrave**: power (%), speed (mm/s) and passes. They arrive in Studio as your own values
  (not the material's reference), so Studio keeps them. The defaults are xTool's reference for 3 mm basswood
  plywood with the M2 40 W module: cut 100 % / 15 mm/s, score 18 % / 80 mm/s, engrave 25 % / 180 mm/s. For the
  10 or 20 W module, or other material, set your own values.
- **Stroke width** (SVG): the width the strokes are written with, 0.1 mm by default. It only affects the look;
  the laser follows the centre line.

### What is not exported

The export says so in its warnings:

- **Text**: convert it first, **Type › Create Outlines**.
- **Images**: place them in xTool Studio itself.
- **Effects** (drop shadow, offset path, roughen …): the shape underneath is exported. For the shape you see,
  **Object › Expand Appearance** first.
- **Symbols, blends, envelopes, repeats, placed documents**: **Object › Expand** first.
- **Clipping masks**: the contents are exported unclipped, the mask is left out.
- Hidden, template and non-printing layers and hidden objects, guides.
- Open paths with a fill: fill engraving needs closed paths.

Kerf: the plug-in does not offset anything; parts from solidcraft-laser-box are compensated already, and
xTool Studio has its own kerf setting per layer.

## Open in xTool Studio directly

`.xs` files belong to xTool Studio, so a double-click opens them. To have every export open by itself:

```sh
helper/install-autoopen.sh                    # watches ~/Documents/xTool-Export
helper/install-autoopen.sh ~/Laser/Export     # or another folder
XTOOL_AUTOOPEN_SVG=1 helper/install-autoopen.sh   # also open .svg files
helper/install-autoopen.sh --uninstall
```

It installs a LaunchAgent (`de.gbomacfly.xtool-autoopen`) that watches the folder and runs
`open -a "xTool Studio"` on every `.xs` written there after the install. Export into that folder and Studio opens
the project. (A VectorCraft plug-in runs in a sandbox without file or process access, so it cannot start Studio
itself.)

## The `.xs` format

xTool Studio's "Project File v2" is a ZIP of JSON: `project.json`, a canvas (`canvases/<id>.json`) with its
displays (`canvases/<id>/displays-0.json`) and a device (`devices/device-JS002-1.json`) whose processing
profiles are bound to the displays. The plug-in writes the layout of the files xTool Studio 1.11 ships, with the
M2's default parameters from Studio's `default-params.json`. Each part is a `PATH` display in millimetres, unscaled,
with its exact bounds; a part from a group keeps a common group tag. The same document and options give the same
file, byte for byte.

Only the M2 has machine settings so far, since only its parameter set is known exactly. For another xTool
machine, export with **Machine: None** and choose machine and settings in Studio; the layers are already there.

## Build

Needs Rust with the wasm target (`rustup target add wasm32-unknown-unknown`).

```sh
cargo test --release      # reading, classification, .xs and SVG
./build.sh                # the four modules into dist/
cargo run --release --bin xtool-convert -- drawing.vectorcraft out.xs '{"cutSpeed": 8}'
```

`xtool-convert` runs the plug-in's code outside VectorCraft: the output's extension picks the format, the third
argument takes the plug-in's options as JSON. It reads uncompressed `.vectorcraft` files.

Two cargo features choose the build: `svg` the SVG exporter (one exporter per module), `en` English warnings.
The manifests are in `src/manifest.rs`, with the German texts as `translations`.

CI tests and builds each push. A release: bump the version in `Cargo.toml` and in both manifests, add to
`CHANGELOG.md`, then `git tag v<version> && git push --tags`.

## Layout

| Path | Content |
|---|---|
| `src/doc.rs` | reads the VectorCraft document: layers, groups, paths, compound paths, paints; decides the process |
| `src/geom.rs` | paths of lines and Béziers, exact bounds, SVG path data |
| `src/layout.rs` | points to millimetres, artboard or origin |
| `src/xs.rs` | the xTool Studio project |
| `src/svg.rs` | the SVG |
| `src/zip.rs` | a small ZIP writer (stored entries) |
| `src/manifest.rs`, `src/opts.rs`, `src/i18n.rs` | manifests, options, warnings |
| `src/lib.rs` | the WebAssembly ABI (`vc_manifest` section, `vc_alloc`, `vc_run`) |
| `helper/` | the auto-open LaunchAgent |
| `ci/check_wasm.py` | checks each module's manifest section and exports (CI) |

## Licence

MIT or Apache-2.0, at your choice.
