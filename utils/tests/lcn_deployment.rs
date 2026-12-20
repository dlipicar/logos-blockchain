//! logos-core-nim's blockchain module (`logos_module/`, DECISIONS G441):
//! what its rule for a deployment file with `sha256` set stands on.
//!
//! - Which spellings this crate's YAML loader resolves as the include tag
//!   (`yaml.rs`, `INCLUDE_TAG`). Documentation only: the module refuses every
//!   one of them, whatever serde_yaml makes of it.
//! - The module's flattened standalone deployment loads to the value the
//!   original, with its include, loads to.

use std::path::{Path, PathBuf};

use logos_blockchain_utils::yaml::{OnUnknownKeys, deserialize_value_at_path};
use serde_yaml::Value;

fn load(path: &Path) -> Result<Value, String> {
    deserialize_value_at_path::<Value>(path, OnUnknownKeys::Fail).map_err(|e| e.to_string())
}

/// Whether `main` (the bytes of a file beside `inc.yaml`) loads with `a` set
/// to `inc.yaml`'s content: the tag resolved as the include.
fn includes(dir: &Path, name: &str, main: &[u8]) -> Result<bool, String> {
    let path = dir.join(name);
    std::fs::write(&path, main).unwrap();
    let expected: Value = serde_yaml::from_str("a:\n  included: true\n").unwrap();
    load(&path).map(|value| value == expected)
}

fn utf16le_with_bom(text: &str) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xFE];
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    bytes
}

#[test]
fn include_spellings() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("inc.yaml"), "included: true\n").unwrap();
    // Some(true): resolved as the include; Some(false): loaded, not resolved;
    // None: not loaded at all.
    let cases: Vec<(&str, Vec<u8>, Option<bool>)> = vec![
        ("plain", b"a: !include inc.yaml\n".to_vec(), Some(true)),
        (
            "a %TAG handle",
            b"%TAG !e! !inc\n---\na: !e!lude inc.yaml\n".to_vec(),
            Some(true),
        ),
        (
            "verbatim",
            b"a: !<!include> inc.yaml\n".to_vec(),
            Some(true),
        ),
        ("escaped", b"a: !incl%75de inc.yaml\n".to_vec(), Some(true)),
        (
            "a UTF-8 BOM",
            b"\xEF\xBB\xBFa: !include inc.yaml\n".to_vec(),
            Some(true),
        ),
        (
            "UTF-16 with a BOM",
            utf16le_with_bom("a: !include inc.yaml\n"),
            None,
        ),
        (
            "the secondary handle",
            b"a: !!include inc.yaml\n".to_vec(),
            Some(false),
        ),
    ];
    for (i, (name, main, expected)) in cases.iter().enumerate() {
        let outcome = includes(dir.path(), &format!("main-{i}.yaml"), main);
        println!("{name}: {outcome:?}");
        assert_eq!(outcome.ok(), *expected, "{name}");
    }
}

#[test]
fn flattened_standalone_deployment_loads_as_the_original() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let original = load(&root.join("nodes/node/standalone-deployment-config.yaml")).unwrap();
    let flat = load(&root.join("logos_module/fixtures/standalone-deployment-flat.yaml")).unwrap();
    assert_eq!(original, flat);
}
