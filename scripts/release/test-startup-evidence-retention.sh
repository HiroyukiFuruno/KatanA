#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
SMOKE="$ROOT_DIR/scripts/release/smoke-launch-packaged-app.sh"
IDENTITY_HELPER="$ROOT_DIR/scripts/release/packaged-process-identity.sh"
CLEANUP_HELPER="$ROOT_DIR/scripts/release/startup-process-cleanup.sh"
EXPECTED_FAILURE='FAIL: unsupported startup smoke mode: invalid-mode'

bash -n "$SMOKE"
if OUTPUT=$(bash "$SMOKE" invalid-mode /usr/bin/false 2>&1); then
    echo 'FAIL: invalid startup mode was accepted' >&2
    exit 1
fi
[[ "$OUTPUT" == *"$EXPECTED_FAILURE"* ]] || {
    echo "FAIL: unexpected startup rejection: $OUTPUT" >&2
    exit 1
}
EVIDENCE_DIR=$(printf '%s\n' "$OUTPUT" | sed -n 's/^Startup evidence retained: //p')
[[ "$EVIDENCE_DIR" == "$ROOT_DIR/tmp/trash/"* ]] || {
    echo 'FAIL: startup evidence is outside the recoverable trash root' >&2
    exit 1
}
[[ -f "$EVIDENCE_DIR/heartbeat.txt" && -f "$EVIDENCE_DIR/startup.log" && -d "$EVIDENCE_DIR/config" ]] || {
    echo 'FAIL: startup evidence or isolated configuration was lost' >&2
    exit 1
}
if grep -Eq '^[[:space:]]*rm[[:space:]]' "$SMOKE"; then
    echo 'FAIL: startup smoke contains destructive cleanup' >&2
    exit 1
fi

grep -Fq 'startup-process-cleanup.sh' "$SMOKE" || {
    echo 'FAIL: startup smoke does not verify the main process before cleanup' >&2
    exit 1
}
grep -Fq 'terminate_verified_main' "$CLEANUP_HELPER" || {
    echo 'FAIL: cleanup helper does not verify the main process before cleanup' >&2
    exit 1
}
grep -Fq 'MAIN_PID=""' "$CLEANUP_HELPER" || {
    echo 'FAIL: startup smoke does not clear the verified main PID' >&2
    exit 1
}
grep -Fq 'APP_PID=""' "$CLEANUP_HELPER" || {
    echo 'FAIL: startup smoke does not clear the owned launcher PID' >&2
    exit 1
}

# shellcheck source=scripts/release/packaged-process-identity.sh
source "$IDENTITY_HELPER"
# shellcheck source=scripts/release/startup-process-cleanup.sh
source "$CLEANUP_HELPER"
launcher_pid=""
unrelated_pid=""
grace_pid=""
cleanup_process_regression() {
    [[ -z "$launcher_pid" ]] || kill "$launcher_pid" 2>/dev/null || true
    [[ -z "$launcher_pid" ]] || wait "$launcher_pid" 2>/dev/null || true
    [[ -z "$grace_pid" ]] || kill -KILL "$grace_pid" 2>/dev/null || true
    [[ -z "$grace_pid" ]] || wait "$grace_pid" 2>/dev/null || true
    [[ -z "$unrelated_pid" ]] || kill "$unrelated_pid" 2>/dev/null || true
    [[ -z "$unrelated_pid" ]] || wait "$unrelated_pid" 2>/dev/null || true
}
trap cleanup_process_regression EXIT

expected_path=$(packaged_canonical_path "$(command -v sleep)")
expected_sha=$(packaged_sha256 "$expected_path")
sleep 30 &
unrelated_pid=$!
EXPECTED_EXECUTABLE="$expected_path"
EXPECTED_SHA256="$expected_sha"

wait_for_owned_child() {
    local root_pid="$1"
    local candidate=""
    for _ in {1..40}; do
        if candidate=$(packaged_find_matching_pid "$root_pid" "$expected_path"); then
            printf '%s\n' "$candidate"
            return 0
        fi
        sleep 0.05
    done
    return 1
}

wait_for_exit() {
    local pid="$1"
    for _ in {1..40}; do
        kill -0 "$pid" 2>/dev/null || return 0
        sleep 0.05
    done
    return 1
}

sleep() {
    command sleep "$@"
    if [[ "${STARTUP_COARSE_POLL_SLEEP:-0}" == 1 ]]; then
        command sleep 0.2
    fi
}

run_cleanup_with_identity_trace() {
    local trace_path="$1"
    local saved_ps4="$PS4" was_xtrace=0
    [[ $- == *x* ]] && was_xtrace=1
    {
        PS4='+STARTUP_CLEANUP_TIME=${SECONDS}
+STARTUP_CLEANUP_TRACE: '
        set -x
        startup_process_cleanup >/dev/null
        if (( was_xtrace == 0 )); then
            set +x
        fi
        PS4="$saved_ps4"
    } 2>"$trace_path"
}

verify_wait_grace_uses_elapsed_time() {
    local pid wait_started STARTUP_COARSE_POLL_SLEEP=1
    bash -c 'trap "" TERM; exec sleep 30' &
    pid=$!
    grace_pid="$pid"
    wait_started=$SECONDS
    if startup_wait_for_exit "$pid"; then
        echo 'FAIL: startup wait accepted a live TERM-ignoring process' >&2
        exit 1
    fi
    (( SECONDS - wait_started <= 3 )) || {
        echo 'FAIL: startup wait counted polling attempts instead of elapsed termination grace' >&2
        exit 1
    }
    kill -KILL "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
    grace_pid=""
}

source "$ROOT_DIR/scripts/release/startup-cleanup-cases.sh"

verify_wait_grace_uses_elapsed_time
run_cleanup_case verified
run_cleanup_case discover
run_cleanup_case direct_ignoring
run_cleanup_case launcher_ignoring
run_cleanup_case launcher_and_main_ignoring

if [[ "$(uname -m)" == arm64 ]]; then
    if early_output=$(bash "$SMOKE" macos-arm64 /usr/bin/false 2>&1); then
        echo 'FAIL: early-exit packaged smoke was accepted' >&2
        exit 1
    fi
    [[ "$early_output" == *'FAIL: packaged app exited before first frame (macos-arm64)'* ]] || {
        echo "FAIL: unexpected early-exit smoke output: $early_output" >&2
        exit 1
    }
fi
echo 'PASS: startup smoke retains failure evidence and isolated configuration'
