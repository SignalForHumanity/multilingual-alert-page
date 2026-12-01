//! Thin browser binding: strings in, JSON strings out.
use wasm_bindgen::prelude::*;

use crate::Fields;

#[wasm_bindgen]
pub fn catalog() -> String {
    crate::catalog_json()
}

/// Returns JSON, or a JSON object with an "error" key.
#[wasm_bindgen]
pub fn generate(
    template_id: &str,
    agency: &str,
    location: &str,
    time: &str,
    url: &str,
    lang_codes: &str,
    updated: &str,
) -> String {
    let fields = Fields {
        agency: agency.to_string(),
        location: location.to_string(),
        time: time.to_string(),
        url: url.to_string(),
    };
    match crate::generate_json(template_id, &fields, lang_codes, updated) {
        Ok(j) => j,
        Err(e) => format!("{{\"error\":{}}}", crate::json_str(&e)),
    }
}
