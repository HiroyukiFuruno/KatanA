use super::super::*;
use super::*;

#[test]
fn fetch_latest_release_succeeds_via_direct_even_when_env_proxy_is_refusing() {
    /* WHY: Regression guard for the v0.22.22+ Windows hang where ureq 3.x's default
     * agent picked up an env / system proxy that pointed at an unreachable address,
     * surfacing "io: Connection refused" to the user. Direct-first must succeed
     * for the common case (proxy env present but unreachable, GitHub reachable
     * directly) so the launch dialog stays clean. */
    let proxy_env = ProxyEnvGuard::capture();
    proxy_env.set_refusing_proxy();
    let url = spawn_release_server(
        r#"{"tag_name":"v9.9.9","html_url":"https://example.test/release","body":"notes"}"#,
    );

    let release = ReleaseClient::fetch_latest_release(&url)
        .unwrap()
        .expect("release payload returned");

    assert_eq!(release.tag_name, "v9.9.9");
    assert_eq!(release.html_url, "https://example.test/release");
    assert_eq!(release.body, "notes");
}

#[test]
fn fetch_latest_release_maps_direct_connection_refusal() {
    let proxy_env = ProxyEnvGuard::capture();
    proxy_env.clear_proxy_env();
    let unreachable_url = format!("http://{}/latest", reserved_loopback_address());

    let error = ReleaseClient::fetch_latest_release(&unreachable_url).unwrap_err();

    assert_eq!(error, CheckUpdateError::NetworkUnreachable);
}

#[test]
fn fetch_latest_release_maps_direct_and_env_proxy_failures() {
    let proxy_env = ProxyEnvGuard::capture();
    proxy_env.set_refusing_proxy();
    let unreachable_url = format!("http://{}/latest", reserved_loopback_address());

    let error = ReleaseClient::fetch_latest_release(&unreachable_url).unwrap_err();

    assert!(matches!(
        error,
        CheckUpdateError::NetworkUnreachable | CheckUpdateError::ProxyFailed
    ));
}
