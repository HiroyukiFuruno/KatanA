use super::*;

#[test]
fn preparation_retains_storage_error_through_context() {
    let error = anyhow::Error::new(std::io::Error::from(std::io::ErrorKind::StorageFull))
        .context("extracting downloaded update");
    assert_eq!(
        CheckUpdateError::from_preparation_error(error),
        CheckUpdateError::StorageFull
    );
}

#[test]
fn preparation_retains_permission_error_through_context() {
    let error = anyhow::Error::new(std::io::Error::from(std::io::ErrorKind::PermissionDenied))
        .context("creating update directory");
    assert_eq!(
        CheckUpdateError::from_preparation_error(error),
        CheckUpdateError::PermissionDenied
    );
}

#[test]
fn preparation_retains_http_status_instead_of_unknown_error() {
    let error = anyhow::Error::new(ureq::Error::StatusCode(503));
    assert_eq!(
        CheckUpdateError::from_preparation_error(error),
        CheckUpdateError::ServerStatus(503)
    );
}

#[test]
fn preparation_unknown_error_keeps_technical_chain() {
    let error = anyhow::anyhow!("invalid application bundle").context("preparing update");
    let mapped = CheckUpdateError::from_preparation_error(error);
    assert_eq!(
        mapped.technical_detail(),
        Some("preparing update: invalid application bundle")
    );
}

#[test]
fn preparation_local_truncated_archive_is_not_a_network_failure() {
    let error = anyhow::Error::new(std::io::Error::new(
        std::io::ErrorKind::UnexpectedEof,
        "truncated local archive",
    ))
    .context("extracting downloaded update");
    let mapped = CheckUpdateError::from_preparation_error(error);
    assert_eq!(
        mapped.technical_detail(),
        Some("extracting downloaded update: truncated local archive")
    );
}

#[test]
fn preparation_retains_required_and_available_storage_bytes() {
    let expected = CheckUpdateError::InsufficientStorage {
        required_bytes: 1700,
        available_bytes: 1300,
    };
    let error = anyhow::Error::new(expected.clone()).context("checking archive storage");
    assert_eq!(CheckUpdateError::from_preparation_error(error), expected);
}

#[test]
fn maps_ureq_status_to_server_status() {
    assert_eq!(
        CheckUpdateError::from(ureq::Error::StatusCode(429)),
        CheckUpdateError::ServerStatus(429)
    );
}

#[test]
fn maps_ureq_network_errors_to_network_variants() {
    assert_eq!(
        CheckUpdateError::from(ureq::Error::HostNotFound),
        CheckUpdateError::NetworkUnreachable
    );
    assert_eq!(
        CheckUpdateError::from(ureq::Error::Io(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "timeout"
        ))),
        CheckUpdateError::NetworkTimedOut
    );
}

#[test]
fn exposes_i18n_keys_for_all_variants() {
    assert_eq!(
        CheckUpdateError::NetworkUnreachable.i18n_key(),
        "update_check_error_network_unreachable"
    );
    assert_eq!(
        CheckUpdateError::NetworkTimedOut.i18n_key(),
        "update_check_error_network_timed_out"
    );
    assert_eq!(
        CheckUpdateError::ServerStatus(500).i18n_key(),
        "update_check_error_server_status"
    );
    assert_eq!(
        CheckUpdateError::ProxyFailed.i18n_key(),
        "update_check_error_proxy_failed"
    );
    assert_eq!(
        CheckUpdateError::InvalidPayload.i18n_key(),
        "update_check_error_invalid_payload"
    );
    assert_eq!(
        CheckUpdateError::Other("detail".to_string()).i18n_key(),
        "update_check_error_unknown"
    );
}
