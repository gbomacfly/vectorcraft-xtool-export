//! Reads the native VectorCraft document (the JSON an exporter is given) into laser parts:
//! paths and compound paths with their geometry in document points and the process they get.

use serde_json::Value;

use crate::geom::{Path, Pt, Seg, Sub};
use crate::i18n::Msg;
use crate::opts::{Assign, Opts, Other};

/// What the laser does with a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Process {
    Cut,
    Score,
    Engrave,
}

impl Process {
    pub const ALL: [Process; 3] = [Process::Cut, Process::Score, Process::Engrave];

    /// The layer colour in xTool Studio (its own default colours for these processes).
    pub fn color(self) -> &'static str {
        match self {
            Process::Cut => "#fe0002",
            Process::Score => "#2366ff",
            Process::Engrave => "#000000",
        }
    }

    pub fn svg_id(self) -> &'static str {
        match self {
            Process::Cut => "cut",
            Process::Score => "score",
            Process::Engrave => "engrave",
        }
    }
}

/// One part for the laser.
#[derive(Clone, Debug)]
pub struct Part {
    pub path: Path,
    pub process: Process,
    pub evenodd: bool,
    /// Parts drawn from the same top-level group share it (xTool keeps them grouped).
    pub group: Option<usize>,
}

/// The document read: parts, the artboard rectangle (points) and what was left out.
pub struct Doc {
    pub title: String,
    pub created_ms: u64,
    pub artboard: [f64; 4],
    pub parts: Vec<Part>,
    pub notes: Notes,
}

/// Counts of what the export left out or changed, turned into warnings at the end.
#[derive(Default)]
pub struct Notes {
    pub text: usize,
    pub images: usize,
    pub live: usize,
    pub effects: usize,
    pub clips: usize,
    pub unpainted: usize,
    pub open_fills: usize,
    pub hidden_layers: usize,
    pub skipped_strokes: usize,
}

impl Notes {
    pub fn warnings(&self, lang: crate::i18n::Lang) -> Vec<String> {
        let mut w = Vec::new();
        let mut add = |n: usize, m: Msg| {
            if n > 0 {
                w.push(m.text(lang, n));
            }
        };
        add(self.text, Msg::Text);
        add(self.images, Msg::Images);
        add(self.live, Msg::Live);
        add(self.effects, Msg::Effects);
        add(self.clips, Msg::Clips);
        add(self.unpainted, Msg::Unpainted);
        add(self.open_fills, Msg::OpenFills);
        add(self.hidden_layers, Msg::HiddenLayers);
        add(self.skipped_strokes, Msg::SkippedStrokes);
        w
    }
}

/// Reads the exporter's input: the native file JSON (`{"format", "version", "document"}`) or the
/// document itself.
pub fn read(input: &Value, opts: &Opts) -> Result<Doc, Msg> {
    let doc = input.get("document").unwrap_or(input);
    let layers = doc.get("layers").and_then(Value::as_array).ok_or(Msg::NotADocument)?;
    let boards = doc.get("artboards").and_then(Value::as_array).cloned().unwrap_or_default();
    let artboard = if boards.is_empty() {
        [0.0, 0.0, 612.0, 792.0]
    } else {
        let i = (opts.artboard.max(1) as usize - 1).min(boards.len() - 1);
        let r = &boards[i]["rect"];
        [num(&r["x0"]), num(&r["y0"]), num(&r["x1"]), num(&r["y1"])]
    };
    let title = doc.get("title").and_then(Value::as_str).unwrap_or("VectorCraft").to_string();
    let created_ms = doc.pointer("/metadata/modified").and_then(Value::as_u64).or_else(|| doc.pointer("/metadata/created").and_then(Value::as_u64)).unwrap_or(0) * 1000;
    let mut r = Reader { opts, parts: Vec::new(), notes: Notes::default(), groups: 0 };
    for layer in layers {
        r.node(layer, None, None);
    }
    Ok(Doc { title, created_ms, artboard, parts: r.parts, notes: r.notes })
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

struct Reader<'a> {
    opts: &'a Opts,
    parts: Vec<Part>,
    notes: Notes,
    groups: usize,
}

/// A paint reduced to what decides the process.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ink {
    None,
    Rgb(f64, f64, f64),
    /// A gradient or pattern: it paints, of no single colour.
    Other,
}

impl Ink {
    fn paints(self) -> bool {
        self != Ink::None
    }
    fn is_red(self) -> bool {
        matches!(self, Ink::Rgb(r, g, b) if r >= 0.7 && g <= 0.35 && b <= 0.35)
    }
    fn is_blue(self) -> bool {
        matches!(self, Ink::Rgb(r, g, b) if b >= 0.6 && r <= 0.35 && g <= 0.55)
    }
}

fn ink(paint: &Value) -> Ink {
    match paint.get("type").and_then(Value::as_str) {
        Some("solid") => rgb(&paint["color"]).map_or(Ink::Other, |(r, g, b)| Ink::Rgb(r, g, b)),
        Some("none") | None => Ink::None,
        Some(_) => Ink::Other,
    }
}

/// A colour of any model as RGB 0–1 (process colours converted naively: good enough to tell red
/// from blue from black).
fn rgb(c: &Value) -> Option<(f64, f64, f64)> {
    let f = |k: &str| c.get(k).and_then(Value::as_f64).unwrap_or(0.0);
    match c.get("model").and_then(Value::as_str)? {
        "rgb" => Some((f("r"), f("g"), f("b"))),
        "gray" => {
            let v = 1.0 - f("k");
            Some((v, v, v))
        }
        "cmyk" => {
            let k = 1.0 - f("k");
            Some(((1.0 - f("c")) * k, (1.0 - f("m")) * k, (1.0 - f("y")) * k))
        }
        "lab" => {
            // Lightness and the sign of a/b are enough here.
            let l = (f("l") / 100.0).clamp(0.0, 1.0);
            let (a, b) = (f("a"), f("b"));
            Some(((l + a.max(0.0) / 128.0).min(1.0), (l + (-a).max(0.0) / 256.0).min(1.0), (l + (-b).max(0.0) / 128.0).min(1.0)))
        }
        _ => None,
    }
}

/// Fill and stroke of an appearance: the topmost visible ones.
fn paints(app: &Value) -> (Ink, Ink, bool) {
    let mut fill = Ink::None;
    let mut stroke = Ink::None;
    let mut effects = app.get("effects").and_then(Value::as_array).is_some_and(|e| !e.is_empty());
    for item in app.get("items").and_then(Value::as_array).into_iter().flatten() {
        if item.get("visible").and_then(Value::as_bool) == Some(false) {
            continue;
        }
        if item.get("effects").and_then(Value::as_array).is_some_and(|e| !e.is_empty()) {
            effects = true;
        }
        let p = ink(&item["paint"]);
        match item.get("kind").and_then(Value::as_str) {
            Some("fill") if p.paints() => fill = p,
            Some("stroke") if p.paints() => {
                let w = item.get("width").and_then(Value::as_f64).unwrap_or(1.0);
                if w > 0.0 {
                    stroke = p;
                }
            }
            _ => {}
        }
    }
    (fill, stroke, effects)
}

fn layer_process(name: &str) -> Option<Process> {
    let n = name.to_lowercase();
    let any = |words: &[&str]| words.iter().any(|w| n.contains(w));
    if any(&["schneid", "cut", "ausschnitt", "outline"]) {
        Some(Process::Cut)
    } else if any(&["ritz", "score", "linie", "line", "mark"]) {
        Some(Process::Score)
    } else if any(&["grav", "engrav", "fill", "füll"]) {
        Some(Process::Engrave)
    } else {
        None
    }
}

impl Reader<'_> {
    fn node(&mut self, n: &Value, layer: Option<Process>, group: Option<usize>) {
        if n.get("visible").and_then(Value::as_bool) == Some(false) {
            self.notes.hidden_layers += 1;
            return;
        }
        let kind = &n["kind"];
        let empty = Vec::new();
        let children = |k: &str| kind.get(k).and_then(Value::as_array).unwrap_or(&empty);
        match kind.get("type").and_then(Value::as_str).unwrap_or("") {
            "layer" => {
                let template = kind.get("template").and_then(Value::as_bool) == Some(true);
                let printable = kind.get("printable").and_then(Value::as_bool) != Some(false);
                if template || !printable {
                    self.notes.hidden_layers += 1;
                    return;
                }
                let from_name = n.get("name").and_then(Value::as_str).and_then(layer_process);
                let lp = from_name.or(layer);
                for c in children("children") {
                    self.node(c, lp, None);
                }
            }
            "group" => {
                let clip = kind.get("clip").and_then(Value::as_bool) == Some(true);
                if clip {
                    self.notes.clips += 1;
                }
                let g = group.or_else(|| {
                    self.groups += 1;
                    Some(self.groups)
                });
                if paints(&n["appearance"]).2 {
                    self.notes.effects += 1;
                }
                for c in children("children") {
                    if clip && c.pointer("/kind/clipping").and_then(Value::as_bool) == Some(true) {
                        continue;
                    }
                    self.node(c, layer, g);
                }
            }
            "path" => {
                if kind.get("guide").and_then(Value::as_bool) == Some(true) || kind.get("clipping").and_then(Value::as_bool) == Some(true) {
                    return;
                }
                let path = read_path(&kind["path"]);
                let evenodd = kind.get("rule").and_then(Value::as_str).is_some_and(|r| r.eq_ignore_ascii_case("evenodd"));
                self.part(path, evenodd, &n["appearance"], layer, group);
            }
            "compound" => {
                let mut path = Path::default();
                for c in children("children") {
                    if c.get("visible").and_then(Value::as_bool) == Some(false) {
                        continue;
                    }
                    if c.pointer("/kind/type").and_then(Value::as_str) == Some("path") {
                        path.subs.extend(read_path(&c["kind"]["path"]).subs);
                    }
                }
                let evenodd = kind.get("rule").and_then(Value::as_str).is_some_and(|r| r.eq_ignore_ascii_case("evenodd"));
                self.part(path, evenodd, &n["appearance"], layer, group);
            }
            "text" => self.notes.text += 1,
            "image" => self.notes.images += 1,
            "rulerguide" => {}
            _ => self.notes.live += 1,
        }
    }

    fn part(&mut self, path: Path, evenodd: bool, app: &Value, layer: Option<Process>, group: Option<usize>) {
        if path.subs.is_empty() {
            return;
        }
        let (fill, stroke, effects) = paints(app);
        if effects {
            self.notes.effects += 1;
        }
        let by_color = || -> Option<Process> {
            if stroke.is_red() {
                Some(Process::Cut)
            } else if stroke.is_blue() {
                Some(Process::Score)
            } else if fill.paints() {
                Some(Process::Engrave)
            } else if stroke.paints() {
                match self.opts.other {
                    Other::Cut => Some(Process::Cut),
                    Other::Score => Some(Process::Score),
                    Other::Skip => None,
                }
            } else {
                None
            }
        };
        let process = match self.opts.assign {
            Assign::Layer => layer.or_else(by_color),
            Assign::Color => by_color(),
        };
        let Some(process) = process else {
            if fill.paints() || stroke.paints() {
                self.notes.skipped_strokes += 1;
            } else {
                self.notes.unpainted += 1;
            }
            return;
        };
        if process == Process::Engrave && path.subs.iter().all(|s| !s.closed) {
            self.notes.open_fills += 1;
            return;
        }
        self.parts.push(Part { path, process, evenodd, group });
    }
}

fn pt(v: &Value) -> Option<Pt> {
    let a = v.as_array()?;
    Some(Pt(a.first()?.as_f64()?, a.get(1)?.as_f64()?))
}

/// VectorCraft's path form: subpaths of anchors with optional handles (format v2 and later; v1's
/// `{x, y}` points are read too).
fn read_path(p: &Value) -> Path {
    let mut out = Path::default();
    for sp in p.get("subpaths").and_then(Value::as_array).into_iter().flatten() {
        let anchors: Vec<(Pt, Option<Pt>, Option<Pt>)> = sp
            .get("anchors")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|a| {
                let get = |k: &str| a.get(k).and_then(|v| pt(v).or_else(|| Some(Pt(v.get("x")?.as_f64()?, v.get("y")?.as_f64()?))));
                Some((get("p")?, get("in"), get("out")))
            })
            .collect();
        if anchors.is_empty() {
            continue;
        }
        let closed = sp.get("closed").and_then(Value::as_bool).unwrap_or(false);
        let mut segs = Vec::new();
        let n = anchors.len();
        let count = if closed { n } else { n - 1 };
        for i in 0..count {
            let (a, _, a_out) = anchors[i];
            let (b, b_in, _) = anchors[(i + 1) % n];
            let line = a_out.is_none() && b_in.is_none();
            if closed && i == n - 1 && line {
                // The closing line is drawn by the close itself.
                break;
            }
            segs.push(if line { Seg::Line(b) } else { Seg::Cubic(a_out.unwrap_or(a), b_in.unwrap_or(b), b) });
        }
        out.subs.push(Sub { start: anchors[0].0, segs, closed });
    }
    out
}
