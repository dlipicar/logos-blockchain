//! The embedded start: a node run by a host that loads this library into its
//! own process (logos-core-nim's `tier5-plans/stepN-3-plan.md` §3.9).
//!
//! [`start_lb_node_embedded`] differs from
//! [`start_lb_node`](super::lifecycle::start_lb_node) in three ways:
//! - it reads no environment variable: the configuration file and the
//!   deployment alone decide the node's configuration;
//! - it builds the tokio runtime with an optional worker count;
//! - it starts every service except `SystemSig` and the HTTP API. The host
//!   owns the process's signals, and an embedded node serves no HTTP API.
//!
//! Everything else, the node handle included, is the same as
//! [`start_lb_node`](super::lifecycle::start_lb_node)'s.

use std::ffi::c_char;

use lb_c_macros::panic_to_error;
use lb_node::{
    RuntimeServiceId,
    config::{RunConfig, apply_default_log_filter, cryptarchia::serde::service::BootstrapConfig},
    get_services_to_start, run_node_from_config,
};
use tokio::runtime::Builder;

use crate::{
    LogosBlockchainNode, OperationStatus,
    api::lifecycle::{
        FfiInitializedLogosBlockchainNodeResult, get_deployment_config, get_user_config,
    },
    errors::OperationStatusCode,
    result::StatusResult,
    return_error_if_null_pointer,
};

/// Options for [`start_lb_node_embedded`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EmbeddedStartOptions {
    /// The number of tokio worker threads. 0 keeps tokio's default, one per
    /// CPU.
    pub runtime_threads: u16,
}

/// Creates and starts a Logos blockchain node for a host that embeds this
/// library.
///
/// # Arguments
///
/// - `config_path`: A pointer to a string representing the path to the user
///   configuration file.
/// - `custom_deployment_path`: An optional pointer to a string representing the
///   path to the deployment configuration file. If null, the library's
///   built-in deployment is used. The `DEPLOYMENT` environment variable is not
///   consulted.
/// - `options`: See [`EmbeddedStartOptions`].
///
/// Unlike `start_lb_node`, no environment variable overrides the configuration
/// file: only the default log filter and the deployment are applied to it.
/// The `SystemSig` service, which would take over the process's SIGINT, and
/// the HTTP API are not started.
///
/// # Returns
///
/// An [`FfiInitializedLogosBlockchainNodeResult`] containing either a pointer
/// to the initialized [`LogosBlockchainNode`] or an error code. The pointer is
/// the same opaque handle `start_lb_node` returns, and is shut down with
/// `shutdown_node`.
///
/// # Safety
///
/// The caller must ensure that `config_path` is a valid NUL-terminated C
/// string, and that `custom_deployment_path` is either null or one as well.
#[panic_to_error]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn start_lb_node_embedded(
    config_path: *const c_char,
    custom_deployment_path: *const c_char,
    options: EmbeddedStartOptions,
) -> FfiInitializedLogosBlockchainNodeResult {
    return_error_if_null_pointer!(config_path);
    unsafe { initialize_embedded(config_path, custom_deployment_path, options) }.map_or_else(
        FfiInitializedLogosBlockchainNodeResult::err,
        FfiInitializedLogosBlockchainNodeResult::from_value,
    )
}

/// The library's default for `cryptarchia.service.bootstrap.
/// prolonged_bootstrap_period`, in seconds: the period a node that leaves the
/// key out of its configuration uses.
///
/// Takes no node handle and is callable any time.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn lb_default_prolonged_bootstrap_period_secs() -> u64 {
    BootstrapConfig::default()
        .prolonged_bootstrap_period
        .as_secs()
}

/// Whether the embedded start starts `service`.
const fn is_started_embedded(service: &RuntimeServiceId) -> bool {
    !matches!(
        service,
        RuntimeServiceId::SystemSig | RuntimeServiceId::Http
    )
}

/// Builds the run configuration [`start_lb_node_embedded`] starts a node with.
///
/// Reads the YAML config, applies the default log filter, and takes the
/// deployment from `custom_deployment_path`, or the built-in one if it is
/// null. No environment variable is read.
///
/// # Safety
///
/// `config_path` must be a valid NUL-terminated C string, and
/// `custom_deployment_path` either null or one as well.
pub(crate) unsafe fn embedded_run_config(
    config_path: *const c_char,
    custom_deployment_path: *const c_char,
) -> StatusResult<RunConfig> {
    let mut user = unsafe { get_user_config(config_path) }?;
    apply_default_log_filter(&mut user.tracing);
    let deployment = unsafe { get_deployment_config(custom_deployment_path) }?;
    Ok(RunConfig { user, deployment })
}

/// # Safety
///
/// `config_path` must be a valid NUL-terminated C string, and
/// `custom_deployment_path` either null or one as well.
unsafe fn initialize_embedded(
    config_path: *const c_char,
    custom_deployment_path: *const c_char,
    options: EmbeddedStartOptions,
) -> StatusResult<LogosBlockchainNode> {
    let run_config = unsafe { embedded_run_config(config_path, custom_deployment_path) }?;

    // Captured before the run config is consumed, as `start_lb_node` does.
    let deployment = run_config.deployment.clone();

    let mut builder = Builder::new_multi_thread();
    builder.enable_all();
    if options.runtime_threads > 0 {
        builder.worker_threads(usize::from(options.runtime_threads));
    }
    let runtime = builder.build().map_err(|e| {
        OperationStatus::error(
            OperationStatusCode::InitializationError,
            format!("Could not build the tokio runtime: {e}"),
        )
    })?;

    let app = run_node_from_config(run_config, Some(runtime.handle().clone())).map_err(|e| {
        OperationStatus::error(
            OperationStatusCode::InitializationError,
            format!("Could not initialize Overwatch: {e}"),
        )
    })?;

    let app_handle = app.handle();

    runtime.block_on(async {
        let mut services_to_start = get_services_to_start(&app).await.map_err(|e| {
            OperationStatus::error(
                OperationStatusCode::InitializationError,
                format!("Could not get services to start: {e}"),
            )
        })?;
        services_to_start.retain(is_started_embedded);
        app_handle
            .start_service_sequence(services_to_start)
            .await
            .map_err(|e| {
                OperationStatus::error(
                    OperationStatusCode::InitializationError,
                    format!("Could not start services: {e}"),
                )
            })?;

        Ok::<(), OperationStatus>(())
    })?;

    Ok(LogosBlockchainNode::new(app, runtime, deployment))
}

#[cfg(test)]
pub(crate) mod test {
    //! Each test that reads or sets the environment, starts a node, or reads
    //! the signal dispositions runs its body in a child process: this test
    //! binary, started again with a controlled environment and a filter that
    //! selects one `#[ignore]`d `child_*` test. So no test here changes the
    //! environment of a process other tests run in, and the `SystemSig`
    //! handler that `start_lb_node` installs for the life of a process (the
    //! lifecycle tests start such nodes) cannot hide or fake a change.
    //!
    //! Every node started here asks `127.0.0.1:9` for the time, never a public
    //! NTP server (stepN-3 plan §6), listens on loopback only and has static
    //! NAT on loopback: the library's traversal (gateway lookup, autonat, PCP,
    //! NAT-PMP and UPnP mapping) stays off, so nothing goes to the LAN's router.

    use std::{
        ffi::{CString, c_char},
        net::{SocketAddr, TcpListener, TcpStream, UdpSocket},
        path::{Path, PathBuf},
        process::Command,
        ptr,
        sync::LazyLock,
        time::{Duration, Instant},
    };

    use lb_node::config::{RunConfig, cryptarchia::serde::service::BootstrapConfig};
    use serial_test::serial;
    use tempfile::TempDir;

    use super::{
        EmbeddedStartOptions, embedded_run_config, lb_default_prolonged_bootstrap_period_secs,
        start_lb_node_embedded,
    };
    use crate::{
        LogosBlockchainNode,
        api::lifecycle::{resolve_run_config, shutdown_node, start_lb_node},
        errors::free_operation_status,
    };

    /// Set in the environment of a child that is not run with an empty one.
    const CHILD_MARKER: &str = "LB_EMBEDDED_TEST_CHILD";
    /// Set by the platform in a process's own environment, so an empty one
    /// still holds it: macOS's CoreFoundation sets it at load time in every
    /// process that links it, this test binary included. The library reads
    /// none of them.
    const PLATFORM_VARIABLES: &[&str] = &["__CF_USER_TEXT_ENCODING"];
    /// Printed by a child once its body ran, so a filter that matched nothing
    /// cannot pass as a child that passed.
    const RAN: &str = "lb-embedded-test-child-ran: ";
    /// Prefix of the line on which `child_ignores_environment` prints the run
    /// configuration it built.
    const CONFIG_LINE: &str = "lb-embedded-test-run-config: ";

    /// How long a started node is left before it is shut down: Overwatch can
    /// deadlock when a node is shut down while its services are still
    /// starting (lifecycle's `STARTUP_SETTLE`, Overwatch issue 150).
    const STARTUP_SETTLE: Duration = Duration::from_secs(2);

    /// The time server every node started here uses: a loopback address
    /// nothing answers on.
    const OFFLINE_NTP_SERVER: &str = "127.0.0.1:9";

    /// Wrong values for the variables `start_lb_node` reads (`lb-node`'s CLI
    /// arguments), and for the ones a node might read some other way.
    const WRONG_ENVIRONMENT: &[(&str, &str)] = &[
        ("BLEND_ADDR", "/ip4/10.255.255.1/udp/2/quic-v1"),
        ("DEPLOYMENT", "/nonexistent/lb-deployment.yaml"),
        ("HOME", "/nonexistent/lb-home"),
        ("HTTP_HOST", "not-a-socket-address"),
        ("LOGOS_BLOCKCHAIN_CIRCUITS", "/nonexistent/lb-circuits"),
        ("LOG_DIR", "/nonexistent/lb-logs"),
        ("LOG_LEVEL", "TRACE"),
        ("NET_HOST", "10.255.255.1"),
        ("NET_PORT", "1"),
        ("RUST_LOG", "trace"),
        ("STATE_PATH", "/nonexistent/lb-state"),
    ];

    static NODE_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("The crate has a parent directory")
            .join("nodes/node")
    });

    fn standalone(file: &str) -> CString {
        let path = NODE_DIR.join(file);
        assert!(path.exists(), "{} is missing", path.display());
        cstring(&path)
    }

    fn cstring(path: &Path) -> CString {
        CString::new(path.to_string_lossy().as_bytes()).expect("A path holds no NUL")
    }

    /// The run configuration as a value, since `RunConfig` has no
    /// `PartialEq`. Compared as values, not as text: maps in it serialize in
    /// no fixed order.
    fn serialized(run_config: &RunConfig) -> serde_json::Value {
        serde_json::to_value((&run_config.user, &run_config.deployment))
            .expect("A run configuration serializes")
    }

    /// The name libtest knows a test of this module by.
    fn test_path(name: &str) -> String {
        let module = module_path!()
            .split_once("::")
            .map_or(module_path!(), |(_, rest)| rest);
        format!("{module}::{name}")
    }

    /// Runs the ignored test `name` in a child process whose whole
    /// environment is `env`, plus `TMPDIR` if `keep_tmpdir`, and returns its
    /// standard output once it passed.
    fn run_child(name: &str, env: &[(&str, &str)], keep_tmpdir: bool) -> String {
        let exe = std::env::current_exe().expect("The test binary has a path");
        let mut command = Command::new(exe);
        command
            .args([
                "--exact",
                &test_path(name),
                "--ignored",
                "--nocapture",
                "--test-threads=1",
            ])
            .env_clear()
            .envs(env.iter().copied());
        if keep_tmpdir && let Some(tmpdir) = std::env::var_os("TMPDIR") {
            command.env("TMPDIR", tmpdir);
        }
        let output = command.output().expect("The child process starts");
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success(),
            "Child {name} failed ({}):\n{stdout}\n{stderr}",
            output.status
        );
        assert!(
            stdout.lines().any(|line| line == format!("{RAN}{name}")),
            "Child {name} did not run its body:\n{stdout}\n{stderr}"
        );
        stdout
    }

    /// Whether this process was started by [`run_child`] with a marker; a
    /// child test run any other way (`cargo test -- --ignored`) does nothing.
    fn is_marked_child(name: &str) -> bool {
        let marked = std::env::var_os(CHILD_MARKER).is_some();
        if !marked {
            eprintln!("{name} runs only as a child of its parent test; skipped");
        }
        marked
    }

    /// libtest prints a test's name with no newline before running it, so
    /// each marker line starts with one.
    fn ran(name: &str) {
        println!("\n{RAN}{name}");
    }

    /// A loopback port free for both TCP and UDP, as far as can be told.
    fn free_loopback_port() -> u16 {
        for _ in 0..50 {
            let udp = UdpSocket::bind("127.0.0.1:0").expect("A UDP port can be bound");
            let port = udp
                .local_addr()
                .expect("A bound socket has an address")
                .port();
            if TcpListener::bind(("127.0.0.1", port)).is_ok() {
                return port;
            }
        }
        panic!("No loopback port free for both TCP and UDP");
    }

    /// Sets the value at `path` in a YAML mapping, which must already hold it.
    fn set(config: &mut serde_yaml::Value, path: &[&str], value: serde_yaml::Value) {
        let mut node = config;
        for key in path {
            node = node
                .get_mut(*key)
                .unwrap_or_else(|| panic!("The standalone config has no {}", path.join(".")));
        }
        *node = value;
    }

    /// The standalone config with its state, logs, ports and time server
    /// moved somewhere private to this test.
    pub(crate) struct TestNode {
        dir: TempDir,
        config: CString,
        deployment: CString,
        http: SocketAddr,
    }

    impl TestNode {
        pub(crate) fn new() -> Self {
            let dir = TempDir::new().expect("A temporary directory can be made");
            let state = dir.path().join("state");
            let logs = dir.path().join("logs");
            std::fs::create_dir_all(&state).expect("The state directory can be made");
            std::fs::create_dir_all(&logs).expect("The log directory can be made");

            let text = std::fs::read_to_string(NODE_DIR.join("standalone-node-config.yaml"))
                .expect("The standalone config can be read");
            let mut config: serde_yaml::Value =
                serde_yaml::from_str(&text).expect("The standalone config is YAML");

            let http = SocketAddr::from(([127, 0, 0, 1], free_loopback_port()));
            let swarm_port = free_loopback_port();
            let blend_port = free_loopback_port();
            let text_value = |text: String| serde_yaml::Value::String(text);
            set(
                &mut config,
                &["state", "base_folder"],
                text_value(state.to_string_lossy().into_owned()),
            );
            set(
                &mut config,
                &["tracing", "logger", "file", "directory"],
                text_value(logs.to_string_lossy().into_owned()),
            );
            set(
                &mut config,
                &["api", "backend", "listen_address"],
                text_value(http.to_string()),
            );
            set(
                &mut config,
                &["network", "backend", "swarm", "host"],
                text_value("127.0.0.1".to_owned()),
            );
            set(
                &mut config,
                &["network", "backend", "swarm", "port"],
                serde_yaml::Value::Number(u64::from(swarm_port).into()),
            );
            set(
                &mut config,
                &["blend", "core", "backend", "listening_address"],
                text_value(format!("/ip4/127.0.0.1/udp/{blend_port}/quic-v1")),
            );
            let mut nat = serde_yaml::Mapping::new();
            nat.insert(
                text_value("type".to_owned()),
                text_value("static".to_owned()),
            );
            nat.insert(
                text_value("external_address".to_owned()),
                text_value(format!("/ip4/127.0.0.1/udp/{swarm_port}/quic-v1")),
            );
            set(
                &mut config,
                &["network", "backend", "swarm", "nat"],
                serde_yaml::Value::Mapping(nat),
            );
            set(
                &mut config,
                &["time", "backend", "server"],
                text_value(OFFLINE_NTP_SERVER.to_owned()),
            );
            set(
                &mut config,
                &["time", "backend", "client", "listening_interface"],
                text_value("127.0.0.1".to_owned()),
            );
            set(
                &mut config,
                &["time", "backend", "update_interval"],
                text_value("3600s".to_owned()),
            );

            let text = serde_yaml::to_string(&config).expect("The config serializes");
            assert!(
                !text.contains("pool.ntp.org"),
                "A test node must not name a public NTP server"
            );
            assert!(
                !text.contains("traversal") && !text.contains("0.0.0.0"),
                "A test node must have static NAT and nothing off loopback"
            );
            let path = dir.path().join("node-config.yaml");
            std::fs::write(&path, text).expect("The config can be written");

            Self {
                config: cstring(&path),
                deployment: standalone("standalone-deployment-config.yaml"),
                dir,
                http,
            }
        }

        pub(crate) fn start_embedded(&self) -> *mut LogosBlockchainNode {
            let result = unsafe {
                start_lb_node_embedded(
                    self.config.as_ptr(),
                    self.deployment.as_ptr(),
                    EmbeddedStartOptions { runtime_threads: 2 },
                )
            };
            assert!(
                result.is_ok(),
                "The embedded start failed: {:?}",
                result.error
            );
            std::thread::sleep(STARTUP_SETTLE);
            result.value
        }

        fn start_standalone(&self) -> *mut LogosBlockchainNode {
            let result = unsafe { start_lb_node(self.config.as_ptr(), self.deployment.as_ptr()) };
            assert!(result.is_ok(), "start_lb_node failed: {:?}", result.error);
            std::thread::sleep(STARTUP_SETTLE);
            result.value
        }
    }

    fn shut_down(node: *mut LogosBlockchainNode) {
        let status = unsafe { shutdown_node(node) };
        assert!(status.is_ok(), "The shutdown failed: {status:?}");
    }

    fn http_listening(address: SocketAddr) -> bool {
        TcpStream::connect_timeout(&address, Duration::from_millis(500)).is_ok()
    }

    #[cfg(unix)]
    mod signals {
        use std::ffi::c_int;

        /// Room for a `struct sigaction` on every Unix this builds for. The
        /// handler, the disposition proper, is its first member on Linux
        /// (glibc and musl) and macOS; no other member's layout is assumed.
        #[repr(C, align(16))]
        pub struct Disposition([u8; 256]);

        impl Disposition {
            pub fn handler(&self) -> usize {
                let mut handler = [0; size_of::<usize>()];
                handler.copy_from_slice(&self.0[..size_of::<usize>()]);
                usize::from_ne_bytes(handler)
            }
        }

        unsafe extern "C" {
            fn sigaction(signum: c_int, act: *const Disposition, old: *mut Disposition) -> c_int;
        }

        /// The signals whose numbers are the same on Linux and macOS: SIGHUP,
        /// SIGINT, SIGQUIT, SIGSEGV, SIGPIPE, SIGTERM.
        pub const SIGNALS: [(&str, c_int); 6] = [
            ("SIGHUP", 1),
            ("SIGINT", 2),
            ("SIGQUIT", 3),
            ("SIGSEGV", 11),
            ("SIGPIPE", 13),
            ("SIGTERM", 15),
        ];

        pub fn dispositions() -> Vec<Disposition> {
            SIGNALS
                .iter()
                .map(|&(name, signum)| {
                    let mut old = Disposition([0; 256]);
                    let rc = unsafe { sigaction(signum, std::ptr::null(), &raw mut old) };
                    assert_eq!(rc, 0, "sigaction({name}) failed");
                    old
                })
                .collect()
        }

        /// The names of the signals whose handler differs. Other bytes of the
        /// structure that differ (its mask or flags) are printed, not
        /// counted.
        pub fn changed(before: &[Disposition], after: &[Disposition]) -> Vec<String> {
            let mut changed = Vec::new();
            for ((name, _), (b, a)) in SIGNALS.iter().zip(before.iter().zip(after)) {
                if b.handler() != a.handler() {
                    changed.push(format!(
                        "{name} (handler {:#x} -> {:#x})",
                        b.handler(),
                        a.handler()
                    ));
                } else if b.0 != a.0 {
                    let offsets: Vec<usize> =
                        (0..b.0.len()).filter(|&i| b.0[i] != a.0[i]).collect();
                    eprintln!("{name}: same handler; bytes at {offsets:?} differ");
                }
            }
            changed
        }
    }

    /// Planning's ruling on Q3: the embedded start changes where the
    /// configuration comes from, not what it means. Under an empty
    /// environment, the run configuration `start_lb_node` builds and the one
    /// the embedded start builds are the same, with a deployment file and
    /// with the built-in deployment. No node is started.
    #[test]
    #[serial]
    fn same_run_config_under_an_empty_environment() {
        run_child("child_same_run_config", &[], false);
    }

    #[test]
    #[ignore = "run by same_run_config_under_an_empty_environment in a child process"]
    fn child_same_run_config() {
        let name = "child_same_run_config";
        let set: Vec<_> = std::env::vars_os()
            .map(|(key, _)| key)
            .filter(|key| !PLATFORM_VARIABLES.iter().any(|v| key == v))
            .collect();
        if !set.is_empty() {
            eprintln!(
                "{name} runs only in a child with an empty environment ({set:?} set); skipped"
            );
            return;
        }
        let config = standalone("standalone-node-config.yaml");
        let deployment = standalone("standalone-deployment-config.yaml");
        for deployment in [deployment.as_ptr(), ptr::null::<c_char>()] {
            let standalone = unsafe { resolve_run_config(config.as_ptr(), deployment) }
                .expect("start_lb_node's configuration builds");
            let embedded = unsafe { embedded_run_config(config.as_ptr(), deployment) }
                .expect("The embedded configuration builds");
            assert_eq!(serialized(&standalone), serialized(&embedded));
        }
        ran(name);
    }

    /// The embedded start ignores a set environment: with wrong values for
    /// every variable `start_lb_node` reads, it builds the configuration this
    /// process builds, and a node starts from it and keeps its state where
    /// the file says.
    #[test]
    #[serial]
    fn embedded_start_ignores_the_environment() {
        let mut env = WRONG_ENVIRONMENT.to_vec();
        env.push((CHILD_MARKER, "1"));
        let stdout = run_child("child_ignores_environment", &env, true);

        let config = standalone("standalone-node-config.yaml");
        let deployment = standalone("standalone-deployment-config.yaml");
        let expected = unsafe { embedded_run_config(config.as_ptr(), deployment.as_ptr()) }
            .expect("The embedded configuration builds");
        let child = stdout
            .lines()
            .find_map(|line| line.strip_prefix(CONFIG_LINE))
            .expect("The child printed its run configuration");
        let child: serde_json::Value =
            serde_json::from_str(child).expect("The child's run configuration parses");
        assert_eq!(child, serialized(&expected));
    }

    #[test]
    #[ignore = "run by embedded_start_ignores_the_environment in a child process"]
    fn child_ignores_environment() {
        let name = "child_ignores_environment";
        if !is_marked_child(name) {
            return;
        }
        let config = standalone("standalone-node-config.yaml");
        let deployment = standalone("standalone-deployment-config.yaml");
        let embedded = unsafe { embedded_run_config(config.as_ptr(), deployment.as_ptr()) }
            .expect("The embedded configuration builds");
        println!("\n{CONFIG_LINE}{}", serialized(&embedded));

        // The variables are live: `start_lb_node`'s path refuses them or
        // builds something else.
        match unsafe { resolve_run_config(config.as_ptr(), deployment.as_ptr()) } {
            Err(error) => unsafe { free_operation_status(error) },
            Ok(standalone) => assert_ne!(serialized(&standalone), serialized(&embedded)),
        }

        let test_node = TestNode::new();
        let node = test_node.start_embedded();
        assert!(
            test_node
                .dir
                .path()
                .join("state")
                .read_dir()
                .is_ok_and(|mut entries| entries.next().is_some()),
            "The node keeps its state in the configured directory, which is empty"
        );
        assert!(!Path::new("/nonexistent/lb-state").exists());
        shut_down(node);
        ran(name);
    }

    /// The embedded start installs no signal disposition, and its shutdown
    /// leaves none behind. `start_lb_node`, started after it in the same
    /// process, shows the check sees the `SystemSig` service's SIGINT
    /// handler (spike F5).
    #[cfg(unix)]
    #[test]
    #[serial]
    fn embedded_start_installs_no_signal_disposition() {
        run_child("child_signals", &[(CHILD_MARKER, "1")], true);
    }

    #[cfg(unix)]
    #[test]
    #[ignore = "run by embedded_start_installs_no_signal_disposition in a child process"]
    fn child_signals() {
        let name = "child_signals";
        if !is_marked_child(name) {
            return;
        }
        let test_node = TestNode::new();
        let before = signals::dispositions();

        let node = test_node.start_embedded();
        let started = signals::dispositions();
        shut_down(node);
        let stopped = signals::dispositions();
        assert_eq!(
            signals::changed(&before, &started),
            Vec::<String>::new(),
            "The embedded start changed a disposition"
        );
        assert_eq!(
            signals::changed(&before, &stopped),
            Vec::<String>::new(),
            "The embedded node's shutdown changed a disposition"
        );

        let node = test_node.start_standalone();
        let standalone = signals::dispositions();
        shut_down(node);
        assert!(
            signals::changed(&before, &standalone)
                .iter()
                .any(|change| change.starts_with("SIGINT ")),
            "start_lb_node's SIGINT handler was not seen, so the check proves nothing"
        );
        ran(name);
    }

    /// Nothing listens on the configured HTTP address of an embedded node.
    /// `start_lb_node`, started after it from the same file, listens there,
    /// so the address is the right one.
    #[test]
    #[serial]
    fn embedded_start_serves_no_http() {
        run_child("child_no_http", &[(CHILD_MARKER, "1")], true);
    }

    #[test]
    #[ignore = "run by embedded_start_serves_no_http in a child process"]
    fn child_no_http() {
        let name = "child_no_http";
        if !is_marked_child(name) {
            return;
        }
        let test_node = TestNode::new();

        let node = test_node.start_embedded();
        let embedded_listening = http_listening(test_node.http);
        std::thread::sleep(Duration::from_secs(1));
        let embedded_listening = embedded_listening || http_listening(test_node.http);
        shut_down(node);
        assert!(
            !embedded_listening,
            "The embedded node listens on {}",
            test_node.http
        );

        let node = test_node.start_standalone();
        let deadline = Instant::now() + Duration::from_secs(15);
        let mut standalone_listening = http_listening(test_node.http);
        while !standalone_listening && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(200));
            standalone_listening = http_listening(test_node.http);
        }
        shut_down(node);
        assert!(
            standalone_listening,
            "start_lb_node does not listen on {}, so the check proves nothing",
            test_node.http
        );
        ran(name);
    }

    /// The entry reports the period a node uses when its configuration leaves
    /// the key out: the library's default.
    #[test]
    fn default_prolonged_bootstrap_period() {
        let secs = lb_default_prolonged_bootstrap_period_secs();
        assert_eq!(
            Duration::from_secs(secs),
            BootstrapConfig::default().prolonged_bootstrap_period
        );
        assert!(secs > 0);

        let omitted: BootstrapConfig =
            serde_yaml::from_str("force_bootstrap: false").expect("A partial section parses");
        assert_eq!(omitted.prolonged_bootstrap_period.as_secs(), secs);
    }
}
