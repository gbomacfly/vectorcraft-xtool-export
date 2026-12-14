//! An xTool Studio project (`.xs`, "Project File v2"): a ZIP of JSON in the layout Studio 1.11
//! writes (`project.json`, a canvas with its displays, a device with processing profiles).
//!
//! Each part is a PATH display in millimetres on one layer per process. With a device, each
//! process gets a profile with the power, speed and passes chosen, bound to its displays, so the
//! file opens ready to frame and start.

use serde_json::{Value, json};

use crate::doc::{Part, Process};
use crate::geom::round;
use crate::layout::Placed;
use crate::opts::{Device, Opts, Setting};
use crate::zip::Zip;

/// The canvas version Studio 1.11 writes; newer than 2.13.129, so it is read as a Studio file
/// rather than migrated as a classic XCS one.
const CANVAS_VERSION: &str = "2.16.1";

/// Deterministic ids: the same document and settings give the same file.
struct Ids(u64);

impl Ids {
    fn new(seed: &[u8]) -> Ids {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for b in seed {
            h = (h ^ *b as u64).wrapping_mul(0x100_0000_01b3);
        }
        Ids(h | 1)
    }
    fn next(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    fn uuid(&mut self) -> String {
        let a = self.next();
        let b = self.next();
        format!(
            "{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
            a >> 32,
            (a >> 16) & 0xffff,
            a & 0x0fff,
            0x8000 | ((b >> 48) & 0x3fff),
            b & 0xffff_ffff_ffff
        )
    }
    fn hex8(&mut self) -> String {
        format!("{:08x}", self.next() >> 32)
    }
}

fn color_int(hex: &str) -> u32 {
    u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0)
}

fn display(p: &Part, id: &str, z: usize, group_tag: &str) -> Option<Value> {
    let [x0, y0, x1, y1] = p.path.bounds()?;
    let layer = p.process.color();
    let engrave = p.process == Process::Engrave;
    let closed = p.path.subs.iter().all(|s| s.closed);
    Some(json!({
        "id": id,
        "name": null,
        "type": "PATH",
        "x": round(x0, 6),
        "y": round(y0, 6),
        "angle": 0,
        "scale": {"x": 1, "y": 1},
        "skew": {"x": 0, "y": 0},
        "pivot": {"x": 0, "y": 0},
        "localSkew": {"x": 0, "y": 0},
        "offsetX": 0,
        "offsetY": 0,
        "lockRatio": true,
        "isClosePath": closed,
        "zOrder": z,
        "sourceId": "",
        "groupTag": group_tag,
        "layerTag": layer,
        "layerColor": layer,
        "visible": true,
        "originColor": "#000000",
        "enableTransform": true,
        "visibleState": true,
        "lockState": false,
        "resourceOrigin": "",
        "customData": {},
        "rootComponentId": "",
        "minCanvasVersion": "0.0.0",
        "fill": {"paintType": "color", "visible": engrave, "color": color_int(layer), "alpha": 1},
        "stroke": {"paintType": "color", "visible": !engrave, "color": color_int(layer), "alpha": 1, "width": 1, "cap": "butt", "join": "miter", "miterLimit": 4, "alignment": 0.5},
        "width": round((x1 - x0).max(0.0), 6),
        "height": round((y1 - y0).max(0.0), 6),
        "isFill": engrave,
        "lineColor": color_int(layer),
        "fillColor": layer,
        "points": [],
        "dPath": p.path.svg_d(4),
        "fillRule": if p.evenodd { "evenodd" } else { "nonzero" },
        "graphicX": 0,
        "graphicY": 0,
        "isCompoundPath": p.path.subs.len() > 1,
        "displayMatrixInVp": [1, 0, 0, 1, 0, 0]
    }))
}

/// The M2's processing values: its defaults (from Studio's `default-params.json`) with power,
/// speed, passes and laser module set.
fn m2_values(process: Process, s: Setting, laser: &str) -> Value {
    let base = match process {
        Process::Cut => json!({
            "laser": laser, "cuttingDrop": false, "sinkingMethod": "one", "firstCuttingDropValue": 1,
            "cuttingDropValue": 1, "descentIntervalDescent": 1, "descentPerStep": 1, "enableBreakPoint": false,
            "breakPointGenMode": "auto", "breakPointSize": 0.5, "breakPointMode": "count", "breakPointCount": 2,
            "breakPointDistance": 100, "breakPointPower": 0, "kerfDistance": 0, "enableKerf": false,
            "enableOverCut": false, "overCutDistance": 0.5, "processHead": "LASER",
            "powerCutoffType": "FOLLOW_ACTUALLY_POWER", "powerCutoffValue": 15, "airPump": 100,
            "processingType": "VECTOR_CUTTING"
        }),
        Process::Score => json!({
            "laser": laser, "kerfDistance": 0, "processHead": "LASER", "enableKerf": false,
            "powerCutoffType": "FOLLOW_ACTUALLY_POWER", "powerCutoffValue": 0.1, "airPump": 15,
            "processingType": "VECTOR_ENGRAVING"
        }),
        Process::Engrave => json!({
            "laser": laser, "density": 100, "dpiX": 254, "dpiY": 254, "needGapNumDensity": true,
            "bitmapScanMode": "zMode", "processHead": "LASER", "scanAngle": 0, "angleType": 2,
            "crossAngle": false, "outlineTrace": false, "powerCutoffType": "FOLLOW_ACTUALLY_POWER",
            "powerCutoffValue": 3, "airPump": 15, "ramp": false, "ramp_length": 0.5, "ramp_min_power": 1,
            "ramp_outer_edge": false, "fill_type": "regular", "offset_fill_direction": "IN_TO_OUT",
            "processingType": "FILL_VECTOR_ENGRAVING"
        }),
    };
    let mut v = base;
    v["power"] = json!(round(s.power.clamp(1.0, 100.0), 1));
    v["speed"] = json!(round(s.speed.max(0.1), 1));
    v["repeat"] = json!(s.passes.max(1));
    v
}

/// Power, speed and passes as the user's own values (the `custom` patch's overrides).
fn custom_values(s: Setting) -> Value {
    json!({
        "power": round(s.power.clamp(1.0, 100.0), 1),
        "speed": round(s.speed.max(0.1), 1),
        "repeat": s.passes.max(1)
    })
}

pub fn processing_type(p: Process) -> &'static str {
    match p {
        Process::Cut => "VECTOR_CUTTING",
        Process::Score => "VECTOR_ENGRAVING",
        Process::Engrave => "FILL_VECTOR_ENGRAVING",
    }
}

pub fn write(placed: &Placed, opts: &Opts, name: &str, created_ms: u64, seed: &[u8]) -> Vec<u8> {
    let mut ids = Ids::new(seed);
    let canvas_id = ids.uuid();
    let device_id = "JS002-1";
    let with_device = opts.device == Device::M2;

    // Displays, in paint order (zOrder counts up).
    let mut displays = Vec::new();
    let mut by_process: Vec<(Process, Vec<String>)> = Process::ALL.iter().map(|p| (*p, Vec::new())).collect();
    let mut group_tags: Vec<(usize, String)> = Vec::new();
    let mut groups = serde_json::Map::new();
    for (i, p) in placed.parts.iter().enumerate() {
        let id = ids.uuid();
        let tag = match p.group {
            Some(g) => match group_tags.iter().find(|(k, _)| *k == g) {
                Some((_, t)) => t.clone(),
                None => {
                    let t = format!("g-{}", ids.uuid());
                    group_tags.push((g, t.clone()));
                    t
                }
            },
            None => String::new(),
        };
        if let Some(d) = display(p, &id, i + 1, &tag) {
            displays.push(d);
            by_process.iter_mut().find(|(k, _)| *k == p.process).unwrap().1.push(id);
        }
    }
    // A group of one part is no group.
    for (_, tag) in &group_tags {
        let members = displays.iter().filter(|d| d["groupTag"] == json!(tag)).count();
        if members < 2 {
            for d in displays.iter_mut().filter(|d| d["groupTag"] == json!(tag)) {
                d["groupTag"] = json!("");
            }
        } else {
            let z = displays.iter().filter(|d| d["groupTag"] == json!(tag)).filter_map(|d| d["zOrder"].as_u64()).max().unwrap_or(0);
            groups.insert(tag.clone(), json!({"groupName": "", "groupTag": tag, "visible": true, "enableTransform": true, "zOrder": z, "rotation": 0}));
        }
    }

    let mut layers = serde_json::Map::new();
    let mut order = 0;
    for (process, list) in &by_process {
        if list.is_empty() {
            continue;
        }
        order += 1;
        let c = process.color();
        layers.insert(c.to_string(), json!({"name": c.to_uppercase(), "order": order, "visible": true}));
    }

    let count = displays.len();
    let canvas = json!({
        "id": canvas_id,
        "title": "{panel}1",
        "hidden": false,
        "extendInfo": {
            "version": CANVAS_VERSION,
            "minCanvasVersion": "0.0.0",
            "displayProcessConfigMap": {},
            "rulerPluginData": {"rulerGuide": []},
            "type": "2d",
            "gridOptions": {"color": "normal", "isShow": true}
        },
        "layerData": layers,
        "groupData": groups,
        "chunkLayout": {
            "displayCount": count,
            "chunkCount": if count > 0 { 1 } else { 0 },
            "chunkIndexes": if count > 0 { json!([0]) } else { json!([]) }
        }
    });
    let chunk = json!({"canvasId": canvas_id, "chunkIndex": 0, "displays": displays});

    let project = json!({
        "__v2__": true,
        "version": "2.0.0",
        "schemaMeta": {"schemaVersion": "2", "format": "directory"},
        "projectName": name,
        "activeCanvasId": canvas_id,
        "activeDeviceId": if with_device { device_id } else { "" },
        "created": created_ms,
        "modify": created_ms,
        "modules": {"canvases": [canvas_id], "devices": if with_device { json!([device_id]) } else { json!([]) }}
    });

    let mut zip = Zip::new();
    zip.add("meta/", b"");
    zip.add("meta/persistence-meta.json", &pretty(&json!({"schemaVersion": "2.0.0", "protocol": "xcs-workspace-v2"})));
    zip.add("project.json", &pretty(&project));
    zip.add("canvases/", b"");
    zip.add(&format!("canvases/{canvas_id}.json"), &pretty(&canvas));
    zip.add(&format!("canvases/{canvas_id}/"), b"");
    if count > 0 {
        zip.add(&format!("canvases/{canvas_id}/displays-0.json"), &compact(&chunk));
    }
    zip.add("devices/", b"");
    if with_device {
        let mut profiles = serde_json::Map::new();
        let mut patches = serde_json::Map::new();
        let mut bindings = Vec::new();
        for (process, list) in &by_process {
            if list.is_empty() {
                continue;
            }
            let setting = match process {
                Process::Cut => opts.cut,
                Process::Score => opts.score,
                Process::Engrave => opts.engrave,
            };
            let pid = format!("profile_{}", ids.hex8());
            profiles.insert(pid.clone(), json!({"id": pid, "processingType": processing_type(*process), "values": m2_values(*process, setting, opts.laser.id())}));
            // Studio lays the material's reference values over a bare profile when it opens the
            // file; values the user set live in a patch of source `custom` on top, which it keeps.
            let patch = format!("patch_{}", ids.hex8());
            patches.insert(patch.clone(), json!({"id": patch, "profileId": pid, "source": "custom", "overrides": custom_values(setting)}));
            bindings.push(json!({"bindingId": format!("binding_{}", ids.hex8()), "baseProfileId": pid, "patchIds": [patch], "displayIds": list}));
        }
        let device = json!({
            "id": device_id,
            "deviceCode": "JS002",
            "extId": "JS002",
            "extName": "M2",
            "power": [opts.laser.watts()],
            "processing": {
                canvas_id.clone(): {
                    "id": canvas_id,
                    "activeMode": "LASER_PLANE",
                    "modes": {
                        "LASER_PLANE": {
                            "ignoredDisplayIds": [],
                            "data": {
                                "material": 1,
                                "thickness": round(opts.thickness, 3),
                                "perimeter": null,
                                "diameter": null,
                                "processPath": "auto",
                                "pathPlanning": "auto",
                                "fillPlanning": "separate",
                                "glbModel": null,
                                "xcsUsed": ["glbModel"],
                                "fanGear": 3,
                                "purifierGear": 2
                            },
                            "profiles": profiles,
                            "patches": patches,
                            "bindings": bindings
                        }
                    }
                }
            },
            "customProjectData": {}
        });
        zip.add(&format!("devices/device-{device_id}.json"), &pretty(&device));
    }
    zip.add("resources/", b"");
    zip.add(".format", b"v2");
    zip.finish()
}

fn pretty(v: &Value) -> Vec<u8> {
    serde_json::to_vec_pretty(v).unwrap_or_default()
}

fn compact(v: &Value) -> Vec<u8> {
    serde_json::to_vec(v).unwrap_or_default()
}
