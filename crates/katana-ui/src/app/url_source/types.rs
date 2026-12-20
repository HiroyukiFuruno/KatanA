//! URL validation and HTML response boundary types.

mod response;

use crate::state::url_tab::UrlValidationError;

pub(super) use response::response_body_limit;

pub const MAX_HTML_SOURCE_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_DOCUMENT_SOURCE_BYTES: usize =
    katana_core::document_source::MAX_BINARY_DOCUMENT_BYTES;
const HTTP_SUCCESS_MIN: u16 = 200;
const HTTP_SUCCESS_MAX_EXCLUSIVE: u16 = 300;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedHttpUrl {
    url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedLocalHtmlUrl {
    url: String,
    path: std::path::PathBuf,
}

impl ValidatedLocalHtmlUrl {
    pub fn parse(input: &str) -> Result<Self, UrlValidationError> {
        let input = input.trim();
        if input.is_empty() {
            return Err(UrlValidationError::Empty);
        }
        let parsed = url::Url::parse(input).map_err(|_| UrlValidationError::Malformed)?;
        if parsed.scheme() != "file" {
            return Err(UrlValidationError::UnsupportedScheme);
        }
        if parsed
            .host_str()
            .is_some_and(|host| !host.is_empty() && host != "localhost")
        {
            return Err(UrlValidationError::UnsupportedFileHost);
        }
        let path = parsed
            .to_file_path()
            .map_err(|_| UrlValidationError::Malformed)?;
        Ok(Self {
            url: parsed.to_string(),
            path,
        })
    }

    pub fn as_str(&self) -> &str {
        &self.url
    }

    pub fn path(&self) -> &std::path::Path {
        &self.path
    }

    pub fn canonical_url_for(&self, path: &std::path::Path) -> Result<String, UrlValidationError> {
        let original = url::Url::parse(&self.url).map_err(|_| UrlValidationError::Malformed)?;
        let mut canonical =
            url::Url::from_file_path(path).map_err(|_| UrlValidationError::Malformed)?;
        canonical.set_query(original.query());
        canonical.set_fragment(original.fragment());
        Ok(canonical.to_string())
    }
}

impl ValidatedHttpUrl {
    pub fn parse(input: &str) -> Result<Self, UrlValidationError> {
        let url = input.trim();
        if url.is_empty() {
            return Err(UrlValidationError::Empty);
        }
        if url
            .chars()
            .any(|character| character.is_whitespace() || character.is_control())
        {
            return Err(UrlValidationError::Malformed);
        }

        let parsed = url::Url::parse(url).map_err(|_| UrlValidationError::Malformed)?;
        if !matches!(parsed.scheme(), "http" | "https") {
            return Err(UrlValidationError::UnsupportedScheme);
        }
        if parsed.host().is_none() {
            return Err(UrlValidationError::MissingHost);
        }

        Ok(Self {
            url: parsed.to_string(),
        })
    }

    pub fn as_str(&self) -> &str {
        &self.url
    }
}

#[cfg(test)]
#[path = "types/tests.rs"]
mod tests;
