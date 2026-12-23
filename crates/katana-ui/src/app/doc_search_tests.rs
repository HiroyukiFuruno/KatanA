/* WHY: Unit tests for document search (Find) match calculation and navigation. */

#[cfg(test)]
mod tests {
    use super::*;
    include!("doc_search_matching_tests.rs");
    include!("doc_search_navigation_tests.rs");
    include!("doc_search_markdown_tests.rs");
}
