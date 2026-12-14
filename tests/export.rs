use serde_json::{Value, json};
use vectorcraft_xtool_export::{Format, export, i18n::Lang, zip};

fn fixture() -> Value {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/test1.vectorcraft")).unwrap();
    serde_json::Deserializer::from_slice(&bytes).into_iter::<Value>().next().unwrap().unwrap()
}

fn entry<'a>(e: &'a [(String, Vec<u8>)], suffix: &str) -> Value {
    let (_, b) = e.iter().find(|(n, _)| n.ends_with(suffix)).unwrap_or_else(|| panic!("no {suffix}"));
    serde_json::from_slice(b).unwrap()
}

#[test]
fn classifies_by_colour() {
    let e = export(&fixture(), &json!({}), Format::Xs, Lang::En).unwrap();
    // Red: rectangle, curve and the two paths of the group; blue: rounded rectangle and ellipse;
    // black fill: star and compound path. The text is reported, not exported.
    assert_eq!(e.counts, [4, 2, 2]);
    assert_eq!(e.warnings.len(), 1);
    assert!(e.warnings[0].contains("text"));
}

#[test]
fn project_has_studios_layout() {
    let e = export(&fixture(), &json!({"cutSpeed": 8, "laser": "blue20"}), Format::Xs, Lang::De).unwrap();
    let entries = zip::entries(&e.data).unwrap();
    let names: Vec<&str> = entries.iter().map(|(n, _)| n.as_str()).collect();
    for n in ["meta/persistence-meta.json", "project.json", "devices/device-JS002-1.json", ".format"] {
        assert!(names.contains(&n), "{n} missing in {names:?}");
    }
    let project = entry(&entries, "project.json");
    let cid = project["activeCanvasId"].as_str().unwrap();
    assert_eq!(project["modules"]["canvases"], json!([cid]));

    let chunk = entry(&entries, "displays-0.json");
    let displays = chunk["displays"].as_array().unwrap();
    assert_eq!(displays.len(), 8);
    // Millimetres from the artboard: the 100 x 60 pt rectangle at (20, 20) pt.
    let rect = &displays[0];
    assert_eq!(rect["layerTag"], "#fe0002");
    assert!((rect["x"].as_f64().unwrap() - 7.055556).abs() < 1e-6);
    assert!((rect["width"].as_f64().unwrap() - 35.277778).abs() < 1e-6);
    // The group's two paths share a group tag.
    let tags: Vec<&str> = displays.iter().filter_map(|d| d["groupTag"].as_str()).filter(|t| !t.is_empty()).collect();
    assert_eq!(tags.len(), 2);
    assert_eq!(tags[0], tags[1]);

    let device = entry(&entries, "device-JS002-1.json");
    let mode = &device["processing"][cid]["modes"]["LASER_PLANE"];
    let bindings = mode["bindings"].as_array().unwrap();
    assert_eq!(bindings.len(), 3);
    let bound: usize = bindings.iter().map(|b| b["displayIds"].as_array().unwrap().len()).sum();
    assert_eq!(bound, 8);
    let cut = mode["profiles"].as_object().unwrap().values().find(|p| p["processingType"] == "VECTOR_CUTTING").unwrap();
    assert_eq!(cut["values"]["speed"], json!(8.0));
    assert_eq!(cut["values"]["laser"], "laser_blue_20W");
    // The values come as the user's own (a `custom` patch), which Studio keeps over the material.
    let patch_id = bindings.iter().find(|b| b["baseProfileId"] == cut["id"]).unwrap()["patchIds"][0].as_str().unwrap();
    let patch = &mode["patches"][patch_id];
    assert_eq!(patch["source"], "custom");
    assert_eq!(patch["overrides"]["speed"], json!(8.0));
    assert_eq!(device["power"], json!([20]));
}

#[test]
fn same_input_same_file() {
    let a = export(&fixture(), &json!({}), Format::Xs, Lang::En).unwrap().data;
    let b = export(&fixture(), &json!({}), Format::Xs, Lang::En).unwrap().data;
    assert_eq!(a, b);
}

#[test]
fn without_device_there_is_no_device_file() {
    let e = export(&fixture(), &json!({"device": "none"}), Format::Xs, Lang::En).unwrap();
    let entries = zip::entries(&e.data).unwrap();
    assert!(!entries.iter().any(|(n, _)| n.starts_with("devices/device-")));
    assert_eq!(entry(&entries, "project.json")["modules"]["devices"], json!([]));
}

#[test]
fn svg_is_millimetres_without_transforms() {
    let e = export(&fixture(), &json!({"position": "origin", "margin": 2}), Format::Svg, Lang::En).unwrap();
    let s = String::from_utf8(e.data).unwrap();
    assert!(s.contains("mm\" height=\""));
    assert!(!s.contains("transform"));
    for id in ["cut", "score", "engrave"] {
        assert!(s.contains(&format!("<g id=\"{id}\"")));
    }
}

#[test]
fn layer_names_decide_when_asked() {
    let mut doc = fixture();
    doc["document"]["layers"][0]["name"] = json!("Gravur");
    let e = export(&doc, &json!({"assign": "layer"}), Format::Xs, Lang::De).unwrap();
    assert_eq!(e.counts, [0, 0, 8]);
}

#[test]
fn skipping_other_strokes_and_empty_documents() {
    let mut doc = fixture();
    doc["document"]["layers"][0]["kind"]["children"] = json!([]);
    let err = export(&doc, &json!({}), Format::Svg, Lang::De).err().unwrap();
    assert!(err.contains("Nichts zu exportieren"));
}

#[test]
fn hidden_layers_are_left_out() {
    let mut doc = fixture();
    doc["document"]["layers"][0]["visible"] = json!(false);
    let err = export(&doc, &json!({}), Format::Xs, Lang::En).err().unwrap();
    assert!(err.contains("hidden"));
}
