# Changelog

## 1.0.2

- The power, speed and passes fields name their process ("Cut power", "Schneiden: Leistung"): VectorCraft's
  export dialog does not show parameter groups as sections.

## 1.0.1

- The laser settings now arrive in xTool Studio as the user's own values (a `custom` patch), so Studio no longer
  replaces them with the material's reference values when it opens the project.
- Defaults for the M2 40 W module (xTool's reference for 3 mm basswood plywood): cut 100 % / 15 mm/s, score
  18 % / 80 mm/s, engrave 25 % / 180 mm/s.

## 1.0.0

- First release: xTool Studio project exporter (`.xs`) with layers for cut, score and fill engraving and the
  laser settings for the xTool M2 (10/20/40 W diode, 3 W IR), and a clean millimetre SVG exporter.
- Process from colour (red cuts, blue scores, a fill engraves) or from the VectorCraft layer's name.
- Warnings for what is not exported (text, images, effects, clipping masks, hidden layers).
- `helper/install-autoopen.sh`: a LaunchAgent that opens new `.xs` files from an export folder in xTool Studio.
