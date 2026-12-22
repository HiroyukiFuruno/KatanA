include!("http_fixture_parts/server.rs");
include!("http_fixture_parts/request_response.rs");
#[cfg(test)]
#[path = "http_fixture_tests.rs"]
mod tests;
