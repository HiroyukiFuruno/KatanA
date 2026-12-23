pub(crate) struct UpdateErrorMessageOps;

impl UpdateErrorMessageOps {
    pub(crate) fn for_phase<'a>(
        error: &katana_core::update::CheckUpdateError,
        messages: &'a crate::i18n::UpdateMessages,
        installing: bool,
    ) -> (String, &'a str) {
        if installing {
            (
                Self::localize_install(error, messages),
                &messages.failed_to_install,
            )
        } else {
            (Self::localize(error, messages), &messages.failed_to_check)
        }
    }

    pub(crate) fn localize_install(
        error: &katana_core::update::CheckUpdateError,
        messages: &crate::i18n::UpdateMessages,
    ) -> String {
        match error {
            katana_core::update::CheckUpdateError::InsufficientStorage {
                required_bytes,
                available_bytes,
            } => {
                const BYTES_PER_MEGABYTE: u64 = 1_000_000;
                messages
                    .update_install_error_insufficient_storage
                    .replace(
                        "{required_mb}",
                        &required_bytes.div_ceil(BYTES_PER_MEGABYTE).to_string(),
                    )
                    .replace(
                        "{available_mb}",
                        &(available_bytes / BYTES_PER_MEGABYTE).to_string(),
                    )
            }
            katana_core::update::CheckUpdateError::Other(_) => {
                messages.update_install_error_unknown.clone()
            }
            _ => Self::localize(error, messages),
        }
    }

    pub(crate) fn localize(
        error: &katana_core::update::CheckUpdateError,
        messages: &crate::i18n::UpdateMessages,
    ) -> String {
        let template = Self::template_for(error.i18n_key(), messages);
        match error {
            katana_core::update::CheckUpdateError::ServerStatus(status) => {
                template.replace("{status}", &status.to_string())
            }
            _ => template.to_string(),
        }
    }

    fn template_for<'a>(key: &str, messages: &'a crate::i18n::UpdateMessages) -> &'a str {
        match key {
            "update_check_error_network_unreachable" => {
                &messages.update_check_error_network_unreachable
            }
            "update_check_error_network_timed_out" => {
                &messages.update_check_error_network_timed_out
            }
            "update_check_error_server_status" => &messages.update_check_error_server_status,
            "update_check_error_proxy_failed" => &messages.update_check_error_proxy_failed,
            "update_check_error_invalid_payload" => &messages.update_check_error_invalid_payload,
            "update_check_error_unknown" => &messages.update_check_error_unknown,
            "update_install_error_storage_full" => &messages.update_install_error_storage_full,
            "update_install_error_permission_denied" => {
                &messages.update_install_error_permission_denied
            }
            _ => &messages.update_check_error_unknown,
        }
    }
}

#[cfg(test)]
#[path = "error_message_tests.rs"]
mod tests;
