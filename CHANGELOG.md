# Changelog

## 1.0.0

- First release: xTool Studio project exporter (`.xs`) with layers for cut, score and fill engraving and the
  laser settings for the xTool M2 (10/20/40 W diode, 3 W IR), and a clean millimetre SVG exporter.
- Process from colour (red cuts, blue scores, a fill engraves) or from the VectorCraft layer's name.
- Warnings for what is not exported (text, images, effects, clipping masks, hidden layers).
- `helper/install-autoopen.sh`: a LaunchAgent that opens new `.xs` files from an export folder in xTool Studio.
