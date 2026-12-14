//! The plug-in manifests: one module is one exporter, so the project exporter and the SVG exporter
//! are two builds of this crate (the `svg` feature picks the second).

/// The xTool Studio project exporter (`.xs`).
pub const XS: &str = r#"{
  "id": "de.gbomacfly.xtool-studio",
  "name": "xTool Studio Project",
  "version": "1.0.2",
  "kind": "exporter",
  "abi": 1,
  "author": "Sascha (gbomacfly)",
  "description": "Writes an xTool Studio project (.xs) with one layer per process (cut, score, engrave) and the laser settings for each. Double-click opens it in xTool Studio.",
  "extensions": ["xs"],
  "params": {
    "device": {"type": "choice", "options": ["m2", "none"], "default": "m2", "label": "Machine", "help": "With a machine the file carries power, speed and passes per layer. None leaves the settings to xTool Studio."},
    "laser": {"type": "choice", "options": ["blue40", "blue20", "blue10", "ir3"], "default": "blue40", "label": "Laser module", "visibleWhen": {"device": ["m2"]}},
    "assign": {"type": "choice", "options": ["color", "layer"], "default": "color", "label": "Process from", "help": "Colour: red stroke cuts, blue stroke scores, a fill engraves.\nLayer: a VectorCraft layer named Cut/Schneiden, Score/Ritzen or Engrave/Gravur decides; other layers go by colour."},
    "otherStrokes": {"type": "choice", "options": ["cut", "score", "skip"], "default": "cut", "label": "Other strokes", "help": "Strokes that are neither red nor blue and have no fill."},
    "position": {"type": "choice", "options": ["artboard", "origin"], "default": "artboard", "label": "Position", "help": "Artboard: the artboard's top-left corner is the laser's origin. Origin: the art is moved to the origin, with the margin."},
    "artboard": {"type": "int", "min": 1, "max": 1000, "default": 1, "label": "Artboard", "visibleWhen": {"position": ["artboard"]}},
    "margin": {"type": "number", "min": 0, "max": 100, "default": 5, "unit": "mm", "label": "Margin", "visibleWhen": {"position": ["origin"]}},
    "thickness": {"type": "number", "min": 0, "max": 50, "default": 3, "unit": "mm", "label": "Material thickness", "visibleWhen": {"device": ["m2"]}},
    "cutPower": {"type": "number", "min": 1, "max": 100, "default": 100, "unit": "%", "label": "Cut power", "group": "Cut", "visibleWhen": {"device": ["m2"]}},
    "cutSpeed": {"type": "number", "min": 0.1, "max": 600, "default": 15, "unit": "mm/s", "label": "Cut speed", "group": "Cut", "visibleWhen": {"device": ["m2"]}},
    "cutPasses": {"type": "int", "min": 1, "max": 50, "default": 1, "label": "Cut passes", "group": "Cut", "visibleWhen": {"device": ["m2"]}},
    "scorePower": {"type": "number", "min": 1, "max": 100, "default": 18, "unit": "%", "label": "Score power", "group": "Score", "visibleWhen": {"device": ["m2"]}},
    "scoreSpeed": {"type": "number", "min": 0.1, "max": 600, "default": 80, "unit": "mm/s", "label": "Score speed", "group": "Score", "visibleWhen": {"device": ["m2"]}},
    "scorePasses": {"type": "int", "min": 1, "max": 50, "default": 1, "label": "Score passes", "group": "Score", "visibleWhen": {"device": ["m2"]}},
    "engravePower": {"type": "number", "min": 1, "max": 100, "default": 25, "unit": "%", "label": "Engrave power", "group": "Engrave", "visibleWhen": {"device": ["m2"]}},
    "engraveSpeed": {"type": "number", "min": 0.1, "max": 600, "default": 180, "unit": "mm/s", "label": "Engrave speed", "group": "Engrave", "visibleWhen": {"device": ["m2"]}},
    "engravePasses": {"type": "int", "min": 1, "max": 50, "default": 1, "label": "Engrave passes", "group": "Engrave", "visibleWhen": {"device": ["m2"]}}
  },
  "translations": {
    "de": {
      "name": "xTool-Studio-Projekt",
      "params": {
        "device": {"label": "Gerät", "help": "Mit Gerät stehen Leistung, Geschwindigkeit und Durchgänge je Ebene in der Datei. Keins überlässt die Einstellungen xTool Studio.", "options": {"m2": "xTool M2", "none": "Keins (in Studio wählen)"}},
        "laser": {"label": "Lasermodul", "options": {"blue10": "Diode 10 W", "blue20": "Diode 20 W", "blue40": "Diode 40 W", "ir3": "Infrarot 3 W"}},
        "assign": {"label": "Bearbeitung nach", "help": "Farbe: rote Kontur schneidet, blaue Kontur ritzt, eine Füllung wird graviert.\nEbene: eine VectorCraft-Ebene namens Schneiden/Cut, Ritzen/Score oder Gravur/Engrave entscheidet; andere Ebenen gehen nach Farbe.", "options": {"color": "Farbe", "layer": "Ebene"}},
        "otherStrokes": {"label": "Andere Konturen", "help": "Konturen, die weder rot noch blau sind und keine Füllung haben.", "options": {"cut": "Schneiden", "score": "Ritzen", "skip": "Weglassen"}},
        "position": {"label": "Position", "help": "Zeichenfläche: die linke obere Ecke der Zeichenfläche ist der Nullpunkt des Lasers. Nullpunkt: die Grafik wird mit dem Randabstand an den Nullpunkt geschoben.", "options": {"artboard": "Wie auf der Zeichenfläche", "origin": "An den Nullpunkt"}},
        "artboard": {"label": "Zeichenfläche"},
        "margin": {"label": "Randabstand"},
        "thickness": {"label": "Materialstärke"},
        "cutPower": {"label": "Schneiden: Leistung"},
        "cutSpeed": {"label": "Schneiden: Geschwindigkeit"},
        "cutPasses": {"label": "Schneiden: Durchgänge"},
        "scorePower": {"label": "Ritzen: Leistung"},
        "scoreSpeed": {"label": "Ritzen: Geschwindigkeit"},
        "scorePasses": {"label": "Ritzen: Durchgänge"},
        "engravePower": {"label": "Gravieren: Leistung"},
        "engraveSpeed": {"label": "Gravieren: Geschwindigkeit"},
        "engravePasses": {"label": "Gravieren: Durchgänge"}
      },
      "groups": {"Cut": "Schneiden", "Score": "Ritzen", "Engrave": "Gravieren"}
    }
  }
}"#;

/// The clean SVG exporter for xTool Studio's import (and any other laser software).
pub const SVG: &str = r#"{
  "id": "de.gbomacfly.xtool-svg",
  "name": "SVG for xTool (mm)",
  "version": "1.0.2",
  "kind": "exporter",
  "abi": 1,
  "author": "Sascha (gbomacfly)",
  "description": "Writes an SVG in millimetres for xTool Studio: no transforms, red cut, blue score and black engrave, one group per process.",
  "extensions": ["svg"],
  "params": {
    "assign": {"type": "choice", "options": ["color", "layer"], "default": "color", "label": "Process from", "help": "Colour: red stroke cuts, blue stroke scores, a fill engraves.\nLayer: a VectorCraft layer named Cut/Schneiden, Score/Ritzen or Engrave/Gravur decides; other layers go by colour."},
    "otherStrokes": {"type": "choice", "options": ["cut", "score", "skip"], "default": "cut", "label": "Other strokes", "help": "Strokes that are neither red nor blue and have no fill."},
    "position": {"type": "choice", "options": ["artboard", "origin"], "default": "artboard", "label": "Position", "help": "Artboard: the page is the artboard. Origin: the page is the art plus the margin."},
    "artboard": {"type": "int", "min": 1, "max": 1000, "default": 1, "label": "Artboard", "visibleWhen": {"position": ["artboard"]}},
    "margin": {"type": "number", "min": 0, "max": 100, "default": 5, "unit": "mm", "label": "Margin", "visibleWhen": {"position": ["origin"]}},
    "strokeWidth": {"type": "number", "min": 0.01, "max": 2, "default": 0.1, "unit": "mm", "label": "Stroke width"}
  },
  "translations": {
    "de": {
      "name": "SVG für xTool (mm)",
      "params": {
        "assign": {"label": "Bearbeitung nach", "help": "Farbe: rote Kontur schneidet, blaue Kontur ritzt, eine Füllung wird graviert.\nEbene: eine VectorCraft-Ebene namens Schneiden/Cut, Ritzen/Score oder Gravur/Engrave entscheidet; andere Ebenen gehen nach Farbe.", "options": {"color": "Farbe", "layer": "Ebene"}},
        "otherStrokes": {"label": "Andere Konturen", "help": "Konturen, die weder rot noch blau sind und keine Füllung haben.", "options": {"cut": "Schneiden", "score": "Ritzen", "skip": "Weglassen"}},
        "position": {"label": "Position", "help": "Zeichenfläche: die Seite ist die Zeichenfläche. Nullpunkt: die Seite ist die Grafik plus Randabstand.", "options": {"artboard": "Wie auf der Zeichenfläche", "origin": "An den Nullpunkt"}},
        "artboard": {"label": "Zeichenfläche"},
        "margin": {"label": "Randabstand"},
        "strokeWidth": {"label": "Konturstärke"}
      }
    }
  }
}"#;

pub const MANIFEST: &str = if cfg!(feature = "svg") { SVG } else { XS };
