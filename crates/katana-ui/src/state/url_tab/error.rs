#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UrlValidationError {
    Empty,
    UnsupportedScheme,
    UnsupportedFileHost,
    MissingHost,
    Malformed,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HtmlSourceError {
    #[error("Invalid URL: {0:?}")]
    InvalidUrl(UrlValidationError),
    #[error("Invalid final redirect URL: {0:?}")]
    InvalidRedirectUrl(UrlValidationError),
    #[error("Local file error: {url}: {reason}")]
    LocalFile { url: String, reason: String },
    #[error("Network error: {0}")]
    Network(String),
    #[error("URL request timed out after {seconds} seconds: {url}")]
    Timeout { url: String, seconds: u64 },
    #[error(
        "Main document request failed: HTTP {status}: {status_text}. URL: {url}. Server: {}.{}",
        .server.as_deref().unwrap_or("server not disclosed"),
        challenge_hint(*.cloudflare_challenge)
    )]
    HttpStatus {
        status: u16,
        status_text: String,
        url: String,
        server: Option<String>,
        cloudflare_challenge: bool,
    },
    #[error("URL response is neither HTML nor a supported document: {content_type:?}")]
    NonHtmlContentType { content_type: Option<String> },
    #[error(
        "Document source intake failed. URL: {url}. Content-Type: {content_type:?}. Cause: {reason}"
    )]
    DocumentSource {
        url: String,
        content_type: Option<String>,
        reason: String,
    },
    #[error("Response body is {actual} bytes; limit is {limit} bytes")]
    BodyTooLarge { limit: usize, actual: usize },
    #[error("Response body is not valid UTF-8")]
    InvalidUtf8,
}

fn challenge_hint(challenge: bool) -> &'static str {
    if challenge {
        " Cause: browser verification challenge (cf-mitigated=challenge); CSS and JavaScript were not started."
    } else {
        ""
    }
}
