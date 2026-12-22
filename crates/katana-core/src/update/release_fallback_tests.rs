use super::super::*;
use super::*;

#[test]
fn fetch_latest_release_maps_non_2xx_status() {
    let proxy_env = ProxyEnvGuard::capture();
    proxy_env.clear_proxy_env();
    let url = spawn_release_server_with_status("HTTP/1.1 403 Forbidden", "{}");

    let error = ReleaseClient::fetch_latest_release(&url).unwrap_err();

    assert_eq!(error, CheckUpdateError::ServerStatus(403));
}

#[test]
fn fetch_latest_release_recovers_from_rate_limit_via_public_release_redirect() {
    let proxy_env = ProxyEnvGuard::capture();
    proxy_env.set_refusing_proxy();
    for status in ["403 Forbidden", "429 Too Many Requests"] {
        let (api_url, page_url) = spawn_rate_limited_release_server(status);

        let release =
            ReleaseClient::fetch_latest_release_from_sources(&api_url, Some(page_url.as_str()))
                .unwrap()
                .expect("release redirect returned");

        assert_eq!(release.tag_name, "v9.9.9");
        assert_eq!(
            release.html_url,
            format!("{}/releases/tag/v9.9.9", server_origin(&api_url))
        );
        assert!(release.body.is_empty());
    }
}

#[test]
fn recognizes_only_rate_limit_statuses_for_release_page_fallback() {
    assert!(ReleaseClient::is_api_rate_limited(
        &CheckUpdateError::ServerStatus(403)
    ));
    assert!(ReleaseClient::is_api_rate_limited(
        &CheckUpdateError::ServerStatus(429)
    ));
    assert!(!ReleaseClient::is_api_rate_limited(
        &CheckUpdateError::ServerStatus(500)
    ));
}

#[test]
fn release_redirect_requires_a_semver_tag_without_nested_path() {
    assert_eq!(
        ReleaseClient::release_tag_from_url(
            "https://github.com/HiroyukiFuruno/KatanA/releases/tag/v0.22.35"
        ),
        Some("v0.22.35".to_owned())
    );
    assert_eq!(
        ReleaseClient::release_tag_from_url("https://example.test/releases/tag/not-semver"),
        None
    );
    assert_eq!(
        ReleaseClient::release_tag_from_url("https://example.test/releases/tag/v1.2.3/file"),
        None
    );
    assert_eq!(
        ReleaseClient::release_tag_from_url("https://example.test/releases/latest"),
        None
    );
}
