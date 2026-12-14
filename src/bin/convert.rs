//! Converts a `.vectorcraft` file without VectorCraft, with the plug-in's code:
//!
//! ```sh
//! cargo run --bin xtool-convert -- drawing.vectorcraft out.xs '{"cutSpeed": 8}'
//! cargo run --bin xtool-convert -- drawing.vectorcraft out.svg
//! ```
//!
//! The output's extension picks the format. Compressed `.vectorcraft` files are not read: save
//! without Use Compression, or export from VectorCraft with the plug-in.

use std::process::ExitCode;

use serde_json::Value;
use vectorcraft_xtool_export::{Format, export, i18n::Lang};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [input, output, rest @ ..] = args.as_slice() else {
        eprintln!("usage: xtool-convert <in.vectorcraft> <out.xs|out.svg> ['{{\"param\": value}}']");
        return ExitCode::from(2);
    };
    let bytes = match std::fs::read(input) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{input}: {e}");
            return ExitCode::FAILURE;
        }
    };
    if bytes.starts_with(&[0x1f, 0x8b]) {
        eprintln!("{input}: compressed file; save it without Use Compression");
        return ExitCode::FAILURE;
    }
    // A v4 file may carry binary data after its JSON: read only the JSON.
    let mut de = serde_json::Deserializer::from_slice(&bytes).into_iter::<Value>();
    let doc = match de.next() {
        Some(Ok(v)) => v,
        _ => {
            eprintln!("{input}: not a VectorCraft file");
            return ExitCode::FAILURE;
        }
    };
    let mut params: Value = match rest.first() {
        Some(p) => match serde_json::from_str(p) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("params: {e}");
                return ExitCode::from(2);
            }
        },
        None => serde_json::json!({}),
    };
    let stem = std::path::Path::new(output).file_stem().and_then(|s| s.to_str()).unwrap_or("export").to_string();
    params["_context"] = serde_json::json!({"mode": "export", "name": stem});
    let format = if output.ends_with(".svg") { Format::Svg } else { Format::Xs };
    let lang = if std::env::var("LANG").unwrap_or_default().starts_with("de") { Lang::De } else { Lang::BUILT };
    match export(&doc, &params, format, lang) {
        Ok(e) => {
            if let Err(err) = std::fs::write(output, &e.data) {
                eprintln!("{output}: {err}");
                return ExitCode::FAILURE;
            }
            println!("{output}: {} bytes, cut {}, score {}, engrave {}", e.data.len(), e.counts[0], e.counts[1], e.counts[2]);
            for w in e.warnings {
                println!("  - {w}");
            }
            ExitCode::SUCCESS
        }
        Err(msg) => {
            eprintln!("{msg}");
            ExitCode::FAILURE
        }
    }
}
