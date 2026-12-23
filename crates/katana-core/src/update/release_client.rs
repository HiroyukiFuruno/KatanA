use super::CheckUpdateError;
use serde::Deserialize;
use ureq::ResponseExt;

pub(super) const LATEST_RELEASE_API_URL: &str =
    "https://api.github.com/repos/HiroyukiFuruno/KatanA/releases/latest";
const LATEST_RELEASE_PAGE_URL: &str = "https://github.com/HiroyukiFuruno/KatanA/releases/latest";

#[derive(Debug)]
pub(super) struct LatestRelease {
    pub(super) tag_name: String,
    pub(super) html_url: String,
    pub(super) body: String,
}

pub(super) struct ReleaseClient;

impl ReleaseClient {
    pub(super) fn fetch_latest_release(
        url: &str,
    ) -> Result<Option<LatestRelease>, CheckUpdateError> {
        let page_url = (url == LATEST_RELEASE_API_URL).then_some(LATEST_RELEASE_PAGE_URL);
        Self::fetch_latest_release_from_sources(url, page_url)
    }

    fn fetch_latest_release_from_sources(
        api_url: &str,
        page_url: Option<&str>,
    ) -> Result<Option<LatestRelease>, CheckUpdateError> {
        let api_error = match Self::fetch_with_agents(api_url, Self::fetch_api_with_agent) {
            Ok(release) => return Ok(Some(release)),
            Err(error) => error,
        };
        let Some(page_url) = page_url.filter(|_| Self::is_api_rate_limited(&api_error)) else {
            return Err(api_error);
        };
        Self::fetch_with_agents(page_url, Self::fetch_page_with_agent).map(Some)
    }

    fn is_api_rate_limited(error: &CheckUpdateError) -> bool {
        matches!(error, CheckUpdateError::ServerStatus(403 | 429))
    }

    fn fetch_with_agents(
        url: &str,
        fetch: fn(&str, &ureq::Agent) -> Result<LatestRelease, CheckUpdateError>,
    ) -> Result<LatestRelease, CheckUpdateError> {
        let direct_error = match fetch(url, &Self::direct_agent()) {
            Ok(release) => return Ok(release),
            Err(error) => error,
        };

        if !Self::should_retry_via_proxy(&direct_error) || ureq::Proxy::try_from_env().is_none() {
            return Err(direct_error);
        }
        fetch(url, &ureq::Agent::new_with_defaults())
    }

    fn should_retry_via_proxy(error: &CheckUpdateError) -> bool {
        matches!(
            error,
            CheckUpdateError::NetworkUnreachable
                | CheckUpdateError::NetworkTimedOut
                | CheckUpdateError::ProxyFailed
        )
    }

    fn direct_agent() -> ureq::Agent {
        let config = ureq::Agent::config_builder().proxy(None).build();
        ureq::Agent::new_with_config(config)
    }

    fn fetch_api_with_agent(
        url: &str,
        agent: &ureq::Agent,
    ) -> Result<LatestRelease, CheckUpdateError> {
        let payload = agent
            .get(url)
            .header("User-Agent", "KatanA-Update-Manager")
            .header("Accept", "application/vnd.github+json")
            .call()?
            .body_mut()
            .read_json::<GitHubReleasePayload>()?;
        Ok(payload.into())
    }

    fn fetch_page_with_agent(
        url: &str,
        agent: &ureq::Agent,
    ) -> Result<LatestRelease, CheckUpdateError> {
        let response = agent
            .get(url)
            .header("User-Agent", "KatanA-Update-Manager")
            .call()?;
        let html_url = response.get_uri().to_string();
        let tag_name =
            Self::release_tag_from_url(&html_url).ok_or(CheckUpdateError::InvalidPayload)?;
        Ok(LatestRelease {
            tag_name,
            html_url,
            body: String::new(),
        })
    }

    fn release_tag_from_url(url: &str) -> Option<String> {
        let (_, suffix) = url.split_once("/releases/tag/")?;
        let tag = suffix.split(['?', '#']).next()?;
        if tag.is_empty() || tag.contains('/') {
            return None;
        }
        semver::Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()?;
        Some(tag.to_owned())
    }
}

#[derive(Deserialize)]
struct GitHubReleasePayload {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: String,
}

impl From<GitHubReleasePayload> for LatestRelease {
    fn from(value: GitHubReleasePayload) -> Self {
        Self {
            tag_name: value.tag_name,
            html_url: value.html_url,
            body: value.body,
        }
    }
}

#[cfg(test)]
#[cfg(test)]
#[path = "release_client_tests.rs"]
mod tests;
