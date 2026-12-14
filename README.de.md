# xTool-Studio-Export für VectorCraft

[English](README.md) · **Deutsch**

Zwei Export-Plugins für [VectorCraft](https://getartcraft.com/apps/vectorcraft), die eine Zeichnung zum
xTool-Laser bringen:

| Plugin | Datei | Was entsteht |
|---|---|---|
| **xTool-Studio-Projekt** | `.xs` | Ein xTool-Studio-Projekt: je eine Ebene für Schneiden, Ritzen und Flächengravur, jedes Teil schon in Millimetern an seinem Platz, dazu Leistung, Geschwindigkeit und Durchgänge je Ebene für den xTool M2. Doppelklick öffnet es in xTool Studio, bereit zum Rahmen. |
| **SVG für xTool (mm)** | `.svg` | Ein sauberes SVG für den Import in Studio (oder jede andere Laser-Software): Seite in Millimetern, keine Transformationen, rot schneiden, blau ritzen, schwarz gravieren, eine Gruppe je Bearbeitung. |

Dazu gibt es einen kleinen macOS-Helfer, der jede neue `.xs` aus einem Export-Ordner selbst in xTool Studio
öffnet: **Datei › Exportieren als** landet dann direkt in Studio.

## Installieren

Aus den [Releases](https://github.com/gbomacfly/vectorcraft-xtool-export/releases):

| Datei | Plugin | Hinweise auf |
|---|---|---|
| `xtool-studio.wasm` | xTool-Studio-Projekt | Deutsch |
| `xtool-studio-en.wasm` | xTool-Studio-Projekt | Englisch |
| `xtool-svg.wasm` | SVG für xTool (mm) | Deutsch |
| `xtool-svg-en.wasm` | SVG für xTool (mm) | Englisch |

In VectorCraft **Objekt › Plug-ins › Plug-in installieren…** wählen (oder die `.wasm` mit **Datei › Öffnen**
öffnen). Menüs und Dialoge folgen in beiden Fällen der Sprache der Oberfläche; die Datei wählt nur die Sprache der
Hinweise, weil VectorCraft einem Plugin die Sprache nicht mitteilt. Beide Varianten eines Plugins haben dieselbe
ID, die eine ersetzt also die andere.

Export-Plugins brauchen keine zusätzlichen Rechte: Sie lesen das Dokument, die Datei schreibt VectorCraft.

## Bedienung

**Datei › Exportieren › Exportieren als**, **xTool-Studio-Projekt** oder **SVG für xTool (mm)** wählen, Name und
Ordner festlegen, danach die Optionen.

### Was geschnitten, geritzt oder graviert wird

Mit **Bearbeitung nach: Farbe** (Standard):

| In VectorCraft | In xTool Studio |
|---|---|
| rote Kontur | **Schneiden** (Vektorschnitt), Ebene `#FE0002` |
| blaue Kontur | **Ritzen** (Vektorgravur entlang der Linie), Ebene `#2366FF` |
| Füllung (jede Farbe, Verlauf, Muster) ohne rote/blaue Kontur | **Gravieren** (Flächengravur), Ebene `#000000` |
| jede andere Kontur ohne Füllung | wie unter **Andere Konturen** eingestellt: schneiden (Standard), ritzen oder weglassen |

„Rot“ ist jede Farbe nahe reinem Rot (R ≥ 70 %, G und B ≤ 35 %), „Blau“ jede Farbe nahe reinem Blau, in jedem
Farbmodell. Laser-Platten aus [solidcraft-laser-box](https://github.com/gbomacfly/solidcraft-laser-box) mit
*alles auf einer Ebene (rot)* exportieren: Mit *getrennten Ebenen* sind dort die Innenkonturen blau und würden hier
geritzt statt geschnitten. Oder in VectorCraft auf Ebenen namens „Schneiden“ legen und **Bearbeitung nach: Ebene**
wählen.

Mit **Bearbeitung nach: Ebene** entscheidet der Name der VectorCraft-Ebene, auch einer Unterebene:

| Ebenenname enthält | Bearbeitung |
|---|---|
| `Schneid`, `Cut`, `Ausschnitt`, `Outline` | Schneiden |
| `Ritz`, `Score`, `Linie`, `Line`, `Mark` | Ritzen |
| `Grav`, `Engrav`, `Fill`, `Füll` | Gravieren |

Objekte auf anderen Ebenen gehen nach Farbe.

### Optionen

- **Gerät**: *xTool M2* schreibt die Laser-Einstellungen ins Projekt; *Keins* schreibt nur die Zeichnung und
  überlässt Gerät und Einstellungen xTool Studio.
- **Lasermodul** (M2): Diode 40 W (Standard), 20 W, 10 W oder Infrarot 3 W.
- **Position**: *Wie auf der Zeichenfläche*: die linke obere Ecke der Zeichenfläche ist der Nullpunkt des Lasers,
  das Layout bleibt wie gezeichnet. *An den Nullpunkt*: die Grafik wandert mit dem **Randabstand** an den
  Nullpunkt. **Zeichenfläche** wählt, welche Zeichenfläche zählt.
- **Materialstärke** (M2): steht im Projekt, für den Fokus.
- **Schneiden / Ritzen / Gravieren**: Leistung (%), Geschwindigkeit (mm/s) und Durchgänge. Sie kommen in Studio als
  eigene Werte an (nicht als Material-Referenz), Studio behält sie also. Die Standardwerte sind xTools Referenz für
  3 mm Lindensperrholz mit dem 40-W-Modul des M2: schneiden 100 % / 15 mm/s, ritzen 18 % / 80 mm/s, gravieren
  25 % / 180 mm/s. Für das 10- oder 20-W-Modul oder anderes Material eigene Werte eintragen.
- **Konturstärke** (SVG): die Strichstärke im SVG, Standard 0,1 mm. Sie ändert nur das Aussehen; der Laser fährt
  die Mittellinie.

### Was nicht exportiert wird

Der Export nennt es in seinen Hinweisen (die Menünamen in Klammern sind die der englischen Oberfläche):

- **Text**: vorher in Pfade umwandeln, **Schrift › In Pfade umwandeln** (Type › Create Outlines).
- **Bilder**: direkt in xTool Studio platzieren.
- **Effekte** (Schlagschatten, Pfad verschieben, Aufrauen …): exportiert wird die Grundform. Für die sichtbare
  Form vorher **Objekt › Aussehen umwandeln** (Object › Expand Appearance).
- **Symbole, Angleichungen, Hüllen, Wiederholungen, platzierte Dokumente**: vorher **Objekt › Umwandeln** (Object › Expand).
- **Schnittmasken**: die Inhalte kommen ungeschnitten an, die Maske fehlt.
- Ausgeblendete, Vorlagen- und nicht druckbare Ebenen, ausgeblendete Objekte, Hilfslinien.
- Offene Pfade mit Füllung: Flächengravur braucht geschlossene Pfade.

Kerf: das Plugin versetzt nichts. Teile aus solidcraft-laser-box sind schon kompensiert, und xTool Studio hat je
Ebene einen eigenen Kerf-Ausgleich.

## Direkt in xTool Studio öffnen

`.xs`-Dateien gehören zu xTool Studio, ein Doppelklick öffnet sie also. Damit jeder Export von selbst aufgeht:

```sh
helper/install-autoopen.sh                    # überwacht ~/Documents/xTool-Export
helper/install-autoopen.sh ~/Laser/Export     # oder einen anderen Ordner
XTOOL_AUTOOPEN_SVG=1 helper/install-autoopen.sh   # auch .svg-Dateien öffnen
helper/install-autoopen.sh --uninstall
```

Das richtet einen LaunchAgent ein (`de.gbomacfly.xtool-autoopen`), der den Ordner überwacht und jede `.xs`, die
nach der Installation dort landet, mit `open -a "xTool Studio"` öffnet. In diesen Ordner exportieren, und Studio
öffnet das Projekt. (Ein VectorCraft-Plugin läuft in einer Sandbox ohne Datei- und Prozesszugriff und kann Studio
deshalb nicht selbst starten.)

## Das `.xs`-Format

xTool Studios „Project File v2“ ist ein ZIP aus JSON: `project.json`, eine Arbeitsfläche (`canvases/<id>.json`)
mit ihren Objekten (`canvases/<id>/displays-0.json`) und ein Gerät (`devices/device-JS002-1.json`), dessen
Bearbeitungsprofile an die Objekte gebunden sind. Das Plugin schreibt den Aufbau der Dateien, die xTool Studio 1.11
mitbringt, mit den M2-Standardparametern aus Studios `default-params.json`. Jedes Teil ist ein `PATH`-Objekt in
Millimetern, unskaliert, mit seinen exakten Grenzen; Teile aus einer Gruppe behalten eine gemeinsame Gruppe.
Dasselbe Dokument mit denselben Optionen ergibt Byte für Byte dieselbe Datei.

Bisher hat nur der M2 Geräte-Einstellungen, weil nur sein Parametersatz genau bekannt ist. Für eine andere
xTool-Maschine mit **Gerät: Keins** exportieren und Gerät und Werte in Studio wählen; die Ebenen sind schon da.

## Bauen

Braucht Rust mit dem Wasm-Ziel (`rustup target add wasm32-unknown-unknown`).

```sh
cargo test --release      # Einlesen, Zuordnung, .xs und SVG
./build.sh                # die vier Module nach dist/
cargo run --release --bin xtool-convert -- zeichnung.vectorcraft out.xs '{"cutSpeed": 8}'
```

`xtool-convert` führt den Code des Plugins ohne VectorCraft aus: die Endung der Ausgabe wählt das Format, das
dritte Argument nimmt die Optionen als JSON. Es liest unkomprimierte `.vectorcraft`-Dateien.

Zwei Cargo-Features wählen den Build: `svg` den SVG-Export (ein Exporter je Modul), `en` englische Hinweise. Die
Manifeste stehen in `src/manifest.rs`, die deutschen Texte dort als `translations`.

Die CI testet und baut jeden Push. Ein Release: Version in `Cargo.toml` und in beiden Manifesten erhöhen,
`CHANGELOG.md` ergänzen, dann `git tag v<version> && git push --tags`.

## Aufbau

| Pfad | Inhalt |
|---|---|
| `src/doc.rs` | liest das VectorCraft-Dokument: Ebenen, Gruppen, Pfade, zusammengesetzte Pfade, Farben; ordnet die Bearbeitung zu |
| `src/geom.rs` | Pfade aus Linien und Béziers, exakte Grenzen, SVG-Pfaddaten |
| `src/layout.rs` | Punkt in Millimeter, Zeichenfläche oder Nullpunkt |
| `src/xs.rs` | das xTool-Studio-Projekt |
| `src/svg.rs` | das SVG |
| `src/zip.rs` | ein kleiner ZIP-Schreiber (unkomprimiert) |
| `src/manifest.rs`, `src/opts.rs`, `src/i18n.rs` | Manifeste, Optionen, Hinweise |
| `src/lib.rs` | die WebAssembly-Schnittstelle (`vc_manifest`-Abschnitt, `vc_alloc`, `vc_run`) |
| `helper/` | der LaunchAgent zum automatischen Öffnen |
| `ci/check_wasm.py` | prüft Manifest-Abschnitt und Exporte jedes Moduls (CI) |

## Lizenz

MIT oder Apache-2.0, nach Wahl.
