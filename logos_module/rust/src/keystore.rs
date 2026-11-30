//! The state directory's layout and the first-init keystore (stepN-3-plan.md §3.4; DECISIONS G422).

use std::fs;
use std::path::{Path, PathBuf};

use crate::sys;

pub const KEYSTORE_NAME: &str = "keystore.yaml";
pub const KEYGEN_PREFIX: &str = ".keygen-";
pub const GENERATED_CONFIG: &str = "user_config.yaml";
pub const KEYSTORE_COPY: &str = "keystore.yaml.tmp";
pub const PROVER_LOG_NAME: &str = "MyLogFile.log";
/// [IMPL] bytes: about 730 proofs, some twelve minutes on a node that leads every 1s slot.
pub const PROVER_LOG_BOUND: usize = 1 << 20;

pub fn keystore_path(state_dir: &Path) -> PathBuf {
    state_dir.join(KEYSTORE_NAME)
}

pub fn user_config_path(state_dir: &Path) -> PathBuf {
    state_dir.join("run").join("user_config.yaml")
}

pub fn deployment_copy_path(state_dir: &Path) -> PathBuf {
    state_dir.join("run").join("deployment.yaml")
}

pub fn node_dir(state_dir: &Path) -> PathBuf {
    state_dir.join("node")
}

pub fn prover_dir(state_dir: &Path) -> PathBuf {
    state_dir.join("prover")
}

pub fn prover_log_path(state_dir: &Path) -> PathBuf {
    prover_dir(state_dir).join(PROVER_LOG_NAME)
}

pub fn has_keystore(state_dir: &Path) -> bool {
    keystore_path(state_dir).is_file()
}

pub fn tmp_of(path: &Path) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(".tmp");
    PathBuf::from(os)
}

/// Lays out `node/`, `run/`, `prover/`, and removes any `.keygen-*` or `keystore.yaml.tmp`
/// a crash left behind.
pub fn lay_out(state_dir: &Path) -> Result<(), String> {
    let entries = fs::read_dir(state_dir)
        .map_err(|e| format!("cannot list the state directory: {e}"))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("cannot list the state directory: {e}"))?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let ft = entry
            .file_type()
            .map_err(|e| format!("cannot list the state directory: {e}"))?;
        if ft.is_dir() && name.starts_with(KEYGEN_PREFIX) {
            let _ = fs::remove_dir_all(&path);
        } else if ft.is_file() && name == KEYSTORE_COPY {
            let _ = fs::remove_file(&path);
        }
    }
    sys::private_dir(&node_dir(state_dir))?;
    sys::private_dir(&state_dir.join("run"))?;
    sys::private_dir(&prover_dir(state_dir))?;
    Ok(())
}

pub fn remove_keygen_dir(dir: &Path) {
    let _ = fs::remove_dir_all(dir);
}

/// The generated keystore, 0600, renamed into `<state_dir>/keystore.yaml`.
pub fn install_keystore(keygen_dir: &Path, state_dir: &Path) -> Result<(), String> {
    let made = keygen_dir.join(KEYSTORE_NAME);
    if !made.is_file() {
        return Err("the library made no keystore".into());
    }
    sys::chmod_0600(&made).map_err(|e| format!("cannot set the keystore's mode: {e}"))?;
    if has_keystore(state_dir) {
        return Err("a keystore appeared in the state directory during the first start".into());
    }
    sys::rename_file(&made, &keystore_path(state_dir))
        .map_err(|e| format!("cannot move the keystore into place: {e}"))?;
    Ok(())
}

/// The `version` the library wrote first in its generated user configuration.
pub fn config_version(keygen_dir: &Path) -> Result<String, String> {
    let path = keygen_dir.join(GENERATED_CONFIG);
    let text = fs::read_to_string(&path)
        .map_err(|e| format!("the library wrote no user configuration: {e}"))?;
    for raw in text.lines() {
        let line = raw.trim();
        if let Some(rest) = line.strip_prefix("version:") {
            let mut v = rest.trim();
            let b = v.as_bytes();
            if b.len() >= 2 && (b[0] == b'"' || b[0] == b'\'') && b[b.len() - 1] == b[0] {
                v = &v[1..v.len() - 1];
            }
            if v.is_empty() || v.len() > 64 {
                break;
            }
            return Ok(v.to_owned());
        }
    }
    Err("the library's user configuration names no version".into())
}
