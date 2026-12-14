//! Messages for the user. VectorCraft translates the manifest itself, but tells a plug-in nothing
//! of the interface language, so the warnings come in the language the module was built for
//! (German by default, English with the `en` feature).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    De,
    En,
}

impl Lang {
    pub const BUILT: Lang = if cfg!(feature = "en") { Lang::En } else { Lang::De };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Msg {
    NotADocument,
    Empty,
    Text,
    Images,
    Live,
    Effects,
    Clips,
    Unpainted,
    OpenFills,
    HiddenLayers,
    SkippedStrokes,
}

impl Msg {
    pub fn text(self, lang: Lang, n: usize) -> String {
        let de = lang == Lang::De;
        match self {
            Msg::NotADocument => {
                if de { "Das ist kein VectorCraft-Dokument, das dieses Plugin lesen kann.".into() } else { "This is not a VectorCraft document this plug-in can read.".into() }
            }
            Msg::Empty => {
                if de {
                    "Nichts zu exportieren: keine sichtbaren Pfade mit Kontur oder Füllung gefunden.".into()
                } else {
                    "Nothing to export: no visible paths with a stroke or fill.".into()
                }
            }
            Msg::Text => {
                if de {
                    format!("{n} Textobjekt(e) nicht exportiert: vorher Schrift › In Pfade umwandeln (Type › Create Outlines).")
                } else {
                    format!("{n} text object(s) not exported: use Type › Create Outlines first.")
                }
            }
            Msg::Images => {
                if de { format!("{n} Bild(er) nicht exportiert: Bilder in xTool Studio direkt platzieren.") } else { format!("{n} image(s) not exported: place images in xTool Studio itself.") }
            }
            Msg::Live => {
                if de {
                    format!("{n} Objekt(e) wie Symbole, Angleichungen oder Hüllen nicht exportiert: vorher Objekt › Umwandeln (Object › Expand).")
                } else {
                    format!("{n} object(s) such as symbols, blends or envelopes not exported: use Object › Expand first.")
                }
            }
            Msg::Effects => {
                if de {
                    format!("{n} Objekt(e) mit Effekten: exportiert wurde die Grundform. Für die sichtbare Form vorher Objekt › Aussehen umwandeln (Object › Expand Appearance).")
                } else {
                    format!("{n} object(s) with effects: the underlying shape was exported. Use Object › Expand Appearance for what you see.")
                }
            }
            Msg::Clips => {
                if de {
                    format!("{n} Schnittmaske(n): die Maske selbst fehlt, die Inhalte sind ungeschnitten exportiert.")
                } else {
                    format!("{n} clipping mask(s): the mask is left out and the contents are exported unclipped.")
                }
            }
            Msg::Unpainted => {
                if de { format!("{n} Pfad(e) ohne Kontur und Füllung übersprungen.") } else { format!("{n} path(s) without stroke or fill skipped.") }
            }
            Msg::OpenFills => {
                if de {
                    format!("{n} offene(r) Pfad(e) mit Füllung übersprungen: Flächengravur braucht geschlossene Pfade.")
                } else {
                    format!("{n} open path(s) with a fill skipped: fill engraving needs closed paths.")
                }
            }
            Msg::HiddenLayers => {
                if de {
                    format!("{n} ausgeblendete, Vorlagen- oder nicht druckbare Ebene(n) bzw. Objekte weggelassen.")
                } else {
                    format!("{n} hidden, template or non-printing layer(s) or objects left out.")
                }
            }
            Msg::SkippedStrokes => {
                if de {
                    format!("{n} Pfad(e) mit anderer Konturfarbe übersprungen (Einstellung „Andere Konturen“).")
                } else {
                    format!("{n} path(s) with another stroke colour skipped (setting “Other strokes”).")
                }
            }
        }
    }
}
