submit_winget() {
    local decision update_output
    if ! komac list "$PACKAGE_ID" --token "$WINGET_GH_TOKEN" >/dev/null 2>&1; then
        record_target winget failed package_lookup_failed
        return
    fi
    if ! decision=$(python3 -B "$(dirname "${BASH_SOURCE[0]}")/winget_submission.py" "$VERSION" 2>/dev/null); then
        record_target winget failed submission_state_unknown
        return
    fi
    case "$decision" in
        "already_published not_checked") record_target winget skipped already_published; return ;;
        "submission_pending not_checked") record_target winget skipped submission_pending; return ;;
        "submit synchronized"|"submit ahead"|"submit behind"|"submit diverged"|"submit unknown")
            WINGET_FORK=${decision#submit } ;;
        *) record_target winget failed submission_state_unknown; return ;;
    esac
    if update_output=$(komac update "$PACKAGE_ID" \
        --version "$VERSION" \
        --urls "$MSI_URL" \
        --release-notes-url "https://github.com/yukiyukiyukihiro/KatanA/releases/tag/${TAG}" \
        --submit \
        --token "$WINGET_GH_TOKEN" 2>&1); then
        record_target winget success submission_completed
    elif [[ "$update_output" == *'does not have the correct permissions to execute `CreateRef`'* ]]; then
        record_target winget failed create_ref_permission_denied
    else
        record_target winget failed update_failed
    fi
    unset update_output
}
