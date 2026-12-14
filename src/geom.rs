//! Paths of lines and cubic Béziers: transforms, bounds and SVG path data.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pt(pub f64, pub f64);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    Line(Pt),
    /// Control points, end point.
    Cubic(Pt, Pt, Pt),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub {
    pub start: Pt,
    pub segs: Vec<Seg>,
    pub closed: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path {
    pub subs: Vec<Sub>,
}

/// Millimetres per point.
pub const MM_PER_PT: f64 = 25.4 / 72.0;

impl Path {
    pub fn map(&self, f: impl Fn(Pt) -> Pt) -> Path {
        Path {
            subs: self
                .subs
                .iter()
                .map(|s| Sub {
                    start: f(s.start),
                    closed: s.closed,
                    segs: s
                        .segs
                        .iter()
                        .map(|g| match *g {
                            Seg::Line(p) => Seg::Line(f(p)),
                            Seg::Cubic(a, b, c) => Seg::Cubic(f(a), f(b), f(c)),
                        })
                        .collect(),
                })
                .collect(),
        }
    }

    /// Exact bounds: end points and the extrema of each cubic.
    pub fn bounds(&self) -> Option<[f64; 4]> {
        let mut b = Bounds::default();
        for s in &self.subs {
            b.add(s.start);
            let mut cur = s.start;
            for g in &s.segs {
                match *g {
                    Seg::Line(p) => {
                        b.add(p);
                        cur = p;
                    }
                    Seg::Cubic(c1, c2, p) => {
                        b.add(p);
                        for t in extrema(cur.0, c1.0, c2.0, p.0).into_iter().chain(extrema(cur.1, c1.1, c2.1, p.1)) {
                            b.add(cubic_at(cur, c1, c2, p, t));
                        }
                        cur = p;
                    }
                }
            }
        }
        b.get()
    }

    /// SVG path data with absolute commands, numbers to `digits` decimals.
    pub fn svg_d(&self, digits: usize) -> String {
        let mut d = String::new();
        let f = |v: f64| fmt_num(v, digits);
        for s in &self.subs {
            if !d.is_empty() {
                d.push(' ');
            }
            d.push_str(&format!("M{} {}", f(s.start.0), f(s.start.1)));
            for g in &s.segs {
                match *g {
                    Seg::Line(p) => d.push_str(&format!("L{} {}", f(p.0), f(p.1))),
                    Seg::Cubic(a, b, c) => d.push_str(&format!("C{} {} {} {} {} {}", f(a.0), f(a.1), f(b.0), f(b.1), f(c.0), f(c.1))),
                }
            }
            if s.closed {
                d.push('Z');
            }
        }
        d
    }
}

#[derive(Default)]
pub struct Bounds(Option<[f64; 4]>);

impl Bounds {
    pub fn add(&mut self, p: Pt) {
        if !(p.0.is_finite() && p.1.is_finite()) {
            return;
        }
        self.0 = Some(match self.0 {
            None => [p.0, p.1, p.0, p.1],
            Some([x0, y0, x1, y1]) => [x0.min(p.0), y0.min(p.1), x1.max(p.0), y1.max(p.1)],
        });
    }
    pub fn add_box(&mut self, r: [f64; 4]) {
        self.add(Pt(r[0], r[1]));
        self.add(Pt(r[2], r[3]));
    }
    pub fn get(&self) -> Option<[f64; 4]> {
        self.0
    }
}

fn cubic_at(p0: Pt, p1: Pt, p2: Pt, p3: Pt, t: f64) -> Pt {
    let u = 1.0 - t;
    let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    Pt(a * p0.0 + b * p1.0 + c * p2.0 + d * p3.0, a * p0.1 + b * p1.1 + c * p2.1 + d * p3.1)
}

/// Parameters in (0, 1) where one coordinate of a cubic has a zero derivative.
fn extrema(p0: f64, p1: f64, p2: f64, p3: f64) -> Vec<f64> {
    let a = -p0 + 3.0 * p1 - 3.0 * p2 + p3;
    let b = 2.0 * (p0 - 2.0 * p1 + p2);
    let c = p1 - p0;
    let mut out = Vec::new();
    if a.abs() < 1e-12 {
        if b.abs() > 1e-12 {
            out.push(-c / b);
        }
    } else {
        let disc = b * b - 4.0 * a * c;
        if disc >= 0.0 {
            let s = disc.sqrt();
            out.push((-b + s) / (2.0 * a));
            out.push((-b - s) / (2.0 * a));
        }
    }
    out.retain(|t| *t > 0.0 && *t < 1.0);
    out
}

/// A number with at most `digits` decimals, without trailing zeros or `-0`.
pub fn fmt_num(v: f64, digits: usize) -> String {
    let s = format!("{:.*}", digits, v);
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    if s == "-0" { "0".to_string() } else { s }
}

/// Rounds to `digits` decimals (for JSON numbers).
pub fn round(v: f64, digits: i32) -> f64 {
    let m = 10f64.powi(digits);
    let r = (v * m).round() / m;
    if r == 0.0 { 0.0 } else { r }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_of_a_curve_include_its_bulge() {
        let p = Path { subs: vec![Sub { start: Pt(0.0, 0.0), segs: vec![Seg::Cubic(Pt(0.0, 10.0), Pt(10.0, 10.0), Pt(10.0, 0.0))], closed: false }] };
        let b = p.bounds().unwrap();
        assert!((b[3] - 7.5).abs() < 1e-9, "{b:?}");
    }

    #[test]
    fn numbers_are_trimmed() {
        assert_eq!(fmt_num(1.50000, 4), "1.5");
        assert_eq!(fmt_num(-0.00001, 4), "0");
        assert_eq!(fmt_num(3.0, 4), "3");
    }
}
