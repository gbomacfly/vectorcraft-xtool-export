//! A clean SVG for xTool Studio's import: millimetre page, no transforms, one group per process,
//! colours that become one layer each in Studio (red cut, blue score, black engrave).

use crate::doc::Process;
use crate::layout::Placed;
use crate::opts::Opts;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn write(placed: &Placed, opts: &Opts, title: &str) -> String {
    let f = |v: f64| crate::geom::fmt_num(v, 4);
    let (w, h) = placed.size;
    let mut s = String::new();
    s.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" version=\"1.1\" width=\"{w}mm\" height=\"{h}mm\" viewBox=\"0 0 {w} {h}\">\n",
        w = f(w),
        h = f(h)
    ));
    s.push_str(&format!("  <title>{}</title>\n", esc(title)));
    for process in Process::ALL {
        let parts: Vec<_> = placed.parts.iter().filter(|p| p.process == process).collect();
        if parts.is_empty() {
            continue;
        }
        let color = svg_color(process);
        let style = match process {
            Process::Engrave => format!("fill=\"{color}\" stroke=\"none\""),
            _ => format!("fill=\"none\" stroke=\"{color}\" stroke-width=\"{}\" stroke-linejoin=\"round\" stroke-linecap=\"round\"", f(opts.stroke_mm)),
        };
        s.push_str(&format!("  <g id=\"{}\" {style}>\n", process.svg_id()));
        for p in parts {
            let rule = if p.evenodd { " fill-rule=\"evenodd\"" } else { "" };
            s.push_str(&format!("    <path d=\"{}\"{rule}/>\n", p.path.svg_d(4)));
        }
        s.push_str("  </g>\n");
    }
    s.push_str("</svg>\n");
    s
}

/// Pure colours, as most laser software expects them.
fn svg_color(p: Process) -> &'static str {
    match p {
        Process::Cut => "#ff0000",
        Process::Score => "#0000ff",
        Process::Engrave => "#000000",
    }
}
