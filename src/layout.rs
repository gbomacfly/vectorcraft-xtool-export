//! Puts the parts into the laser's space: millimetres, y down, origin top-left.

use crate::doc::{Doc, Part};
use crate::geom::{Bounds, MM_PER_PT, Pt};
use crate::opts::{Opts, Place};

pub struct Placed {
    pub parts: Vec<Part>,
    /// Width and height of the page the parts sit on, mm (the artboard, or the art plus margins).
    pub size: (f64, f64),
}

pub fn place(doc: &Doc, opts: &Opts) -> Placed {
    let [ax0, ay0, ax1, ay1] = doc.artboard;
    let (ox, oy, size) = match opts.place {
        Place::Artboard => (ax0, ay0, ((ax1 - ax0) * MM_PER_PT, (ay1 - ay0) * MM_PER_PT)),
        Place::Origin => {
            let mut b = Bounds::default();
            for p in &doc.parts {
                if let Some(r) = p.path.bounds() {
                    b.add_box(r);
                }
            }
            let [x0, y0, x1, y1] = b.get().unwrap_or([0.0; 4]);
            let m = opts.margin / MM_PER_PT;
            (x0 - m, y0 - m, ((x1 - x0) * MM_PER_PT + 2.0 * opts.margin, (y1 - y0) * MM_PER_PT + 2.0 * opts.margin))
        }
    };
    let parts = doc
        .parts
        .iter()
        .map(|p| Part { path: p.path.map(|q| Pt((q.0 - ox) * MM_PER_PT, (q.1 - oy) * MM_PER_PT)), ..p.clone() })
        .collect();
    Placed { parts, size }
}
