use super::types::{ValidatedHttpUrl, response_body_limit};
use crate::state::{FetchedUrlSource, HtmlSourceError};

pub(in crate::app) struct UrlResponseCollector {
    request: ValidatedHttpUrl,
    response: Option<ehttp::PartialResponse>,
    bytes: Vec<u8>,
    body_limit: usize,
}

impl UrlResponseCollector {
    pub(in crate::app) fn new(request: ValidatedHttpUrl) -> Self {
        Self {
            request,
            response: None,
            bytes: Vec::new(),
            body_limit: 0,
        }
    }

    pub(in crate::app) fn accept(
        &mut self,
        part: ehttp::Result<ehttp::streaming::Part>,
    ) -> Option<Result<FetchedUrlSource, HtmlSourceError>> {
        match part {
            Ok(ehttp::streaming::Part::Response(response)) => self.accept_response(response),
            Ok(ehttp::streaming::Part::Chunk(chunk)) => self.accept_chunk(chunk),
            Err(error) => Some(Err(HtmlSourceError::Network(error))),
        }
    }

    fn accept_response(
        &mut self,
        response: ehttp::PartialResponse,
    ) -> Option<Result<FetchedUrlSource, HtmlSourceError>> {
        if self.response.is_some() {
            return Some(Err(Self::protocol_error("response headers received twice")));
        }
        if !response.ok {
            return Some(
                self.request
                    .process_response(Ok(response.complete(Vec::new()))),
            );
        }
        self.body_limit = response_body_limit(response.headers.get("content-type"));
        if let Some(actual) = Self::declared_body_size(&response)
            && actual > self.body_limit
        {
            return Some(Err(HtmlSourceError::BodyTooLarge {
                limit: self.body_limit,
                actual,
            }));
        }
        self.response = Some(response);
        None
    }

    fn accept_chunk(
        &mut self,
        chunk: Vec<u8>,
    ) -> Option<Result<FetchedUrlSource, HtmlSourceError>> {
        if self.response.is_none() {
            return Some(Err(Self::protocol_error(
                "body received before response headers",
            )));
        }
        if chunk.is_empty() {
            return Some(self.finish());
        }
        let actual = self.bytes.len().saturating_add(chunk.len());
        if actual > self.body_limit {
            return Some(Err(HtmlSourceError::BodyTooLarge {
                limit: self.body_limit,
                actual,
            }));
        }
        self.bytes.extend_from_slice(&chunk);
        None
    }

    fn finish(&mut self) -> Result<FetchedUrlSource, HtmlSourceError> {
        let response = self
            .response
            .take()
            .ok_or_else(|| Self::protocol_error("response headers are unavailable"))?;
        let bytes = std::mem::take(&mut self.bytes);
        self.request.process_response(Ok(response.complete(bytes)))
    }

    fn declared_body_size(response: &ehttp::PartialResponse) -> Option<usize> {
        response
            .headers
            .get("content-length")
            .and_then(|value| value.trim().parse().ok())
    }

    fn protocol_error(message: &str) -> HtmlSourceError {
        HtmlSourceError::Network(format!("invalid streaming response: {message}"))
    }
}

#[cfg(test)]
#[path = "stream_tests.rs"]
mod tests;
