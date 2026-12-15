//! Every file in `vectors/` is one case: what goes in, what must
//! come out. The bindings and the tools that embed the engine run
//! the same files.
//!
//! `UPDATE_VECTORS=1 cargo test` rewrites the expected output from
//! what the engine says now — read the diff before keeping it.

use std::{env, fs, path::PathBuf};

use serde_json::Value;

#[test]
fn vectors() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../vectors");
    let update = env::var_os("UPDATE_VECTORS").is_some();
    let mut paths: Vec<PathBuf> = fs::read_dir(&dir)
        .expect("the vectors folder")
        .map(|e| e.expect("a folder entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "no vectors found in {}", dir.display());

    let mut failed = Vec::new();
    for path in paths {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let mut case: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap())
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let input = serde_json::to_string(&case["input"]).unwrap();
        let got: Value = match eight_bells_engine::judge_json(&input) {
            Ok(text) => serde_json::from_str(&text).unwrap(),
            Err(error) => serde_json::json!({ "error": error }),
        };
        if update {
            case["expected"] = got;
            let mut text = serde_json::to_string_pretty(&case).unwrap();
            text.push('\n');
            fs::write(&path, text).unwrap();
        } else if case["expected"] != got {
            failed.push(format!(
                "{name}\n  got: {}",
                serde_json::to_string_pretty(&got).unwrap()
            ));
        }
    }
    assert!(failed.is_empty(), "vectors differ:\n{}", failed.join("\n"));
}
