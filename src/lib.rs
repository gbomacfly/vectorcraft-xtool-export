#![recursion_limit = "256"]
//! VectorCraft exporter plug-ins for xTool Studio (plug-in ABI v1, see VectorCraft's
//! `docs/plugins.md`).
//!
//! The host hands an exporter the native document JSON; this crate reads its paths, decides per
//! path whether the laser cuts, scores or engraves it, and writes either an xTool Studio project
//! (`.xs`, with the laser settings per layer) or a clean millimetre SVG. No imports, no WASI.

pub mod doc;
pub mod geom;
pub mod i18n;
pub mod layout;
pub mod manifest;
pub mod opts;
pub mod svg;
pub mod xs;
pub mod zip;

use serde_json::Value;

use i18n::{Lang, Msg};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Xs,
    Svg,
}

impl Format {
    pub const BUILT: Format = if cfg!(feature = "svg") { Format::Svg } else { Format::Xs };
}

/// The file and the warnings for the user.
pub struct Exported {
    pub data: Vec<u8>,
    pub warnings: Vec<String>,
    pub counts: [usize; 3],
}

/// Exports `input` (the native file or document JSON) with `params` (the plug-in's parameters,
/// `_context` included) as `format`.
pub fn export(input: &Value, params: &Value, format: Format, lang: Lang) -> Result<Exported, String> {
    let opts = opts::Opts::from_params(params);
    let doc = doc::read(input, &opts).map_err(|m| m.text(lang, 0))?;
    let mut warnings = doc.notes.warnings(lang);
    if doc.parts.is_empty() {
        let mut msg = Msg::Empty.text(lang, 0);
        if let Some(w) = warnings.first() {
            msg.push(' ');
            msg.push_str(w);
        }
        return Err(msg);
    }
    let placed = layout::place(&doc, &opts);
    let mut counts = [0; 3];
    for p in &placed.parts {
        counts[p.process as usize] += 1;
    }
    let name = params.pointer("/_context/name").and_then(Value::as_str).filter(|s| !s.is_empty()).unwrap_or(&doc.title).to_string();
    let data = match format {
        Format::Svg => svg::write(&placed, &opts, &name).into_bytes(),
        Format::Xs => {
            let mut seed = serde_json::to_vec(params).unwrap_or_default();
            seed.extend_from_slice(name.as_bytes());
            seed.extend_from_slice(&(placed.parts.len() as u64).to_le_bytes());
            if let Some(b) = placed.parts.first().and_then(|p| p.path.bounds()) {
                seed.extend_from_slice(&b[0].to_le_bytes());
            }
            xs::write(&placed, &opts, &name, doc.created_ms, &seed)
        }
    };
    warnings.truncate(100);
    Ok(Exported { data, warnings, counts })
}

/// Base64 with padding, for the host's `dataBase64`.
pub fn base64(data: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        s.push(A[(n >> 18) as usize & 63] as char);
        s.push(A[(n >> 12) as usize & 63] as char);
        s.push(if c.len() > 1 { A[(n >> 6) as usize & 63] as char } else { '=' });
        s.push(if c.len() > 2 { A[n as usize & 63] as char } else { '=' });
    }
    s
}

/// The exporter's answer to the host: `{dataBase64, warnings}` or `{error}`.
pub fn run_json(input: &[u8], params: &[u8]) -> Value {
    let lang = Lang::BUILT;
    let (Ok(input), Ok(params)) = (serde_json::from_slice::<Value>(input), serde_json::from_slice::<Value>(params)) else {
        return serde_json::json!({"error": Msg::NotADocument.text(lang, 0)});
    };
    match export(&input, &params, Format::BUILT, lang) {
        Ok(e) => serde_json::json!({"dataBase64": base64(&e.data), "warnings": e.warnings}),
        Err(msg) => serde_json::json!({"error": msg}),
    }
}

#[cfg(target_arch = "wasm32")]
mod abi {
    use crate::manifest::MANIFEST;

    /// The manifest in the `vc_manifest` custom section, with its `abi`, so the host reads it
    /// without running the module; the `vc_manifest` export returns it for older hosts.
    #[used]
    #[unsafe(link_section = "vc_manifest")]
    static MANIFEST_SECTION: [u8; MANIFEST.len()] = section_bytes();

    const fn section_bytes<const N: usize>() -> [u8; N] {
        let text = MANIFEST.as_bytes();
        let mut out = [0; N];
        let mut i = 0;
        while i < N {
            out[i] = text[i];
            i += 1;
        }
        out
    }

    fn pack(bytes: &[u8]) -> u64 {
        ((bytes.len() as u64) << 32) | bytes.as_ptr() as u64
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn vc_abi_version() -> u32 {
        1
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn vc_manifest() -> u64 {
        pack(MANIFEST.as_bytes())
    }

    /// Never freed: each run gets a fresh instance.
    #[unsafe(no_mangle)]
    pub extern "C" fn vc_alloc(size: u32) -> u32 {
        let mut block = Vec::<u8>::with_capacity(size as usize);
        let ptr = block.as_mut_ptr();
        std::mem::forget(block);
        ptr as u32
    }

    /// # Safety
    /// The host guarantees both blocks came from `vc_alloc` and hold `*_len` bytes.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn vc_run(input: *const u8, input_len: u32, params: *const u8, params_len: u32) -> i64 {
        // SAFETY: see the function's contract.
        let (input, params) = unsafe { (std::slice::from_raw_parts(input, input_len as usize), std::slice::from_raw_parts(params, params_len as usize)) };
        let out = serde_json::to_vec(&crate::run_json(input, params)).unwrap_or_default();
        let packed = pack(&out) as i64;
        std::mem::forget(out);
        packed
    }
}
