//! [IMPL] I133: the library's environment names, which `_init` refuses.
//!
//! The library reads its process's environment through clap's `env =`
//! attributes (`nodes/node/binary/src/config/mod.rs`) at call time:
//! `generate_user_config`, `get_deployment_info`, and `start_lb_node`.
//! `_init` refuses before any library call, naming the first one present:
//! only presence counts, so an empty value counts as set.

/// Sorted list of all environment variables read by the blockchain library.
pub const LIBRARY_ENV_NAMES: &[&str] = &[
    "BLEND_ABSTAIN_ON_FAILURE",
    "BLEND_ADDR",
    "BLEND_SECRET_KEY_ID",
    "BLEND_SIGNING_KEY_ID",
    "CRYPTARCHIA_FUNDING_PK",
    "DEPLOYMENT",
    "HTTP_ALLOWED_HOST",
    "HTTP_CORS_ORIGIN",
    "HTTP_HOST",
    "LOG_ADDR",
    "LOG_APPENDER",
    "LOG_APPENDER_MAX_FILES",
    "LOG_BACKEND",
    "LOG_DIR",
    "LOG_FILTER",
    "LOG_FORMAT",
    "LOG_LEVEL",
    "LOG_PATH",
    "NET_HOST",
    "NET_INITIAL_PEERS",
    "NET_NODE_KEY",
    "NET_PORT",
    "SDP_FUNDING_PK",
    "STATE_PATH",
];

/// Returns the first of [`LIBRARY_ENV_NAMES`] set in this process's environment,
/// empty or not.
pub fn library_env_present() -> Option<&'static str> {
    for &name in LIBRARY_ENV_NAMES {
        if std::env::var_os(name).is_some() {
            return Some(name);
        }
    }
    None
}

pub fn library_env_refusal(name: &str) -> String {
    format!(
        "the environment sets {name}, which the blockchain library reads in place of the module's configuration; remove it from module_host_env or from the embedding process (I133)"
    )
}
