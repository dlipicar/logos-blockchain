//! Test-only entries for logos-core-nim's blockchain module
//! (`tier5-plans/stepN-3-plan.md` §6, T8). Compiled only with the
//! `lcn-test-hooks` feature, which the module's test builds enable and no
//! release artifact does.

use std::{
    thread::sleep,
    time::{Duration, Instant},
};

use lb_c_macros::panic_to_error;

use crate::{
    LogosBlockchainNode, OperationStatus, errors::OperationStatusCode,
    return_error_if_null_pointer, unwrap_or_return_error,
};

const MARKER: &[u8] = concat!("LCN_TEST_", "HOOKS_BUILD", "\0").as_bytes();

/// Marks a build that holds these entries, as logos-core-nim's test-hook rule
/// asks: a deployment output must not hold `LCN_TEST_HOOKS_BUILD`. Spelled in
/// two halves so this source never holds it whole.
#[allow(
    non_upper_case_globals,
    reason = "The C name the test-hook rule fixes."
)]
#[unsafe(no_mangle)]
#[used]
pub static lcn_test_hooks_blockchain_c: [u8; MARKER.len()] = {
    let mut marker = [0; MARKER.len()];
    let mut i = 0;
    while i < MARKER.len() {
        marker[i] = MARKER[i];
        i += 1;
    }
    marker
};

/// How long [`lb_test_stop_services`] waits for the node to report it stopped.
const STOP_TIMEOUT: Duration = Duration::from_secs(30);

/// Stops the node's services behind its handle's back, as a panicking service
/// makes Overwatch do, and returns once the node reports it: from then on it
/// answers [`NodeStopped`](OperationStatusCode::NodeStopped), and only
/// `shutdown_node` frees it.
///
/// # Safety
///
/// `node` must be null or a node this library started and has not shut down,
/// with no `shutdown_node` call on it in progress.
#[panic_to_error]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lb_test_stop_services(
    node: *const LogosBlockchainNode,
) -> OperationStatus {
    return_error_if_null_pointer!(node);
    let node = unsafe { &*node };
    let runtime = unwrap_or_return_error!(node.get_runtime_handle());
    if let Err(error) = runtime.block_on(node.get_overwatch_handle().shutdown()) {
        return OperationStatus::error(
            OperationStatusCode::RuntimeError,
            format!("Overwatch did not take the shutdown: {error}"),
        );
    }
    // The request returns once Overwatch has it; the node reports the stop a
    // little later.
    let deadline = Instant::now() + STOP_TIMEOUT;
    loop {
        match node.get_runtime_handle() {
            Err(status) if status.code == OperationStatusCode::NodeStopped => {
                return OperationStatus::OK;
            }
            Err(status) => return status,
            Ok(_) if Instant::now() >= deadline => {
                return OperationStatus::error(
                    OperationStatusCode::RuntimeError,
                    format!("The node still runs {STOP_TIMEOUT:?} after the shutdown request."),
                );
            }
            Ok(_) => sleep(Duration::from_millis(20)),
        }
    }
}

#[cfg(test)]
mod test {
    use std::ffi::CStr;

    use super::{MARKER, lb_test_stop_services, lcn_test_hooks_blockchain_c};
    use crate::{
        api::{
            cryptarchia::get_cryptarchia_info, embedded::test::TestNode, lifecycle::shutdown_node,
        },
        errors::OperationStatusCode,
    };
    use serial_test::serial;

    #[test]
    fn marker_names_a_test_hook_build() {
        let marker = CStr::from_bytes_with_nul(&lcn_test_hooks_blockchain_c).unwrap();
        assert_eq!(
            marker.to_str().unwrap(),
            concat!("LCN_TEST_", "HOOKS_BUILD")
        );
        assert_eq!(MARKER.len(), lcn_test_hooks_blockchain_c.len());
    }

    #[test]
    #[serial]
    fn stopped_services_answer_node_stopped() {
        let test_node = TestNode::new();
        let node = test_node.start_embedded();
        let status = unsafe { lb_test_stop_services(node) };
        assert!(status.is_ok(), "{status:?}");
        let info = unsafe { get_cryptarchia_info(node) };
        assert_eq!(
            info.error.code,
            OperationStatusCode::NodeStopped,
            "{:?}",
            info.error
        );
        let status = unsafe { shutdown_node(node) };
        assert!(status.is_ok(), "a clean stop reports no panic: {status:?}");
    }
}
