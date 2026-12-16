//! The engine for the web: JSON in, JSON out, the same as
//! everywhere. Nothing is judged here.

use wasm_bindgen::prelude::*;

/// What the engine makes of the facts given: both are JSON, as in
/// the files of `vectors/`. Facts it cannot use throw an `Error`.
#[wasm_bindgen]
pub fn judge(input: &str) -> Result<String, JsError> {
    eight_bells_engine::judge_json(input).map_err(|why| JsError::new(&why))
}

/// The version of the engine in this package.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
