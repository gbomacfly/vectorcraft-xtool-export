//! The export settings, read from the validated parameters the host passes.

use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Assign {
    /// Red stroke cuts, blue stroke scores, a fill engraves.
    Color,
    /// The VectorCraft layer's name decides (Schneiden/Cut, Ritzen/Score, Gravur/Engrave), else the colour.
    Layer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Other {
    Cut,
    Score,
    Skip,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Where the art sits on the artboard: the artboard's top-left corner is the laser's origin.
    Artboard,
    /// The art moved to the origin, `margin` mm from it.
    Origin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    M2,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Laser {
    Blue10,
    Blue20,
    Blue40,
    Ir3,
}

impl Laser {
    pub fn id(self) -> &'static str {
        match self {
            Laser::Blue10 => "laser_blue_10W",
            Laser::Blue20 => "laser_blue_20W",
            Laser::Blue40 => "laser_blue_40W",
            Laser::Ir3 => "laser_red_3W",
        }
    }
    pub fn watts(self) -> u32 {
        match self {
            Laser::Blue10 => 10,
            Laser::Blue20 => 20,
            Laser::Blue40 => 40,
            Laser::Ir3 => 3,
        }
    }
}

/// Power (%), speed (mm/s) and passes of one process.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setting {
    pub power: f64,
    pub speed: f64,
    pub passes: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Opts {
    pub assign: Assign,
    pub other: Other,
    pub place: Place,
    pub artboard: u32,
    pub margin: f64,
    pub device: Device,
    pub laser: Laser,
    pub thickness: f64,
    pub cut: Setting,
    pub score: Setting,
    pub engrave: Setting,
    /// SVG only: the stroke width written, mm.
    pub stroke_mm: f64,
}

impl Default for Opts {
    fn default() -> Self {
        Opts::from_params(&Value::Null)
    }
}

impl Opts {
    pub fn from_params(p: &Value) -> Opts {
        let s = |k: &str| p.get(k).and_then(Value::as_str).unwrap_or("");
        let n = |k: &str, d: f64| p.get(k).and_then(Value::as_f64).filter(|v| v.is_finite()).unwrap_or(d);
        let i = |k: &str, d: u32| p.get(k).and_then(Value::as_u64).map_or(d, |v| v as u32);
        Opts {
            assign: if s("assign") == "layer" { Assign::Layer } else { Assign::Color },
            other: match s("otherStrokes") {
                "score" => Other::Score,
                "skip" => Other::Skip,
                _ => Other::Cut,
            },
            place: if s("position") == "origin" { Place::Origin } else { Place::Artboard },
            artboard: i("artboard", 1).max(1),
            margin: n("margin", 5.0).max(0.0),
            device: if s("device") == "none" { Device::None } else { Device::M2 },
            laser: match s("laser") {
                "blue10" => Laser::Blue10,
                "blue20" => Laser::Blue20,
                "ir3" => Laser::Ir3,
                _ => Laser::Blue40,
            },
            thickness: n("thickness", 3.0).max(0.0),
            cut: Setting { power: n("cutPower", 100.0), speed: n("cutSpeed", 15.0), passes: i("cutPasses", 1).max(1) },
            score: Setting { power: n("scorePower", 18.0), speed: n("scoreSpeed", 80.0), passes: i("scorePasses", 1).max(1) },
            engrave: Setting { power: n("engravePower", 25.0), speed: n("engraveSpeed", 180.0), passes: i("engravePasses", 1).max(1) },
            stroke_mm: n("strokeWidth", 0.1).max(0.001),
        }
    }
}
