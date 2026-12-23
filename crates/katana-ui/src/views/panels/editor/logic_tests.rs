#[cfg(test)]
mod tests {
    use crate::app_state::ScrollSource;

    use super::*;

    include!("editor_index_contract_tests.rs");
    include!("editor_scroll_contract_tests.rs");
    include!("editor_clipboard_input_tests.rs");
    include!("editor_paste_shortcuts_tests.rs");
}
