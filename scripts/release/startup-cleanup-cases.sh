run_cleanup_case() {
    local main_mode="$1"
    local launched_pid owned_pid cleanup_started cleanup_finished cleanup_delta
    local trace_path expected_identity_calls actual_identity_calls caller_ps4="$PS4"
    local actual_term_calls actual_kill_calls
    local caller_xtrace_enabled=0 restored_xtrace_enabled=0
    [[ $- == *x* ]] && caller_xtrace_enabled=1
    EVIDENCE_DIR=$(mktemp -d -t katana-cleanup-evidence.XXXXXX)
    HEARTBEAT=$(mktemp -t katana-cleanup-heartbeat.XXXXXX)
    LOG_PATH=$(mktemp -t katana-cleanup-log.XXXXXX)
    CONFIG_DIR=$(mktemp -d -t katana-cleanup-config.XXXXXX)
    printf 'first-frame\nframe=1\n' >"$HEARTBEAT"
    printf 'real cleanup regression\n' >"$LOG_PATH"
    if [[ "$main_mode" == direct_ignoring ]]; then
        bash -c 'trap "" TERM; exec sleep 30' &
    elif [[ "$main_mode" == launcher_ignoring ]]; then
        python3 -c 'import signal, subprocess; signal.signal(signal.SIGTERM, signal.SIG_IGN); subprocess.Popen(["sleep", "30"]).wait(); signal.pause()' &
    elif [[ "$main_mode" == launcher_and_main_ignoring ]]; then
        STARTUP_CLEANUP_TERM_EVENT="$EVIDENCE_DIR/launcher-term-event" python3 -c '
import os
import signal
import subprocess

event_path = os.environ["STARTUP_CLEANUP_TERM_EVENT"]
child = None

def on_term(_signum, _frame):
    try:
        waited_pid, _status = os.waitpid(child.pid, os.WNOHANG)
    except ChildProcessError:
        waited_pid = child.pid
    with open(event_path, "w", encoding="utf-8") as event:
        event.write("dead-main" if waited_pid == child.pid else "live-main")

signal.signal(signal.SIGTERM, on_term)
child = subprocess.Popen(
    ["bash", "-c", "trap \"\" TERM; IFS= read -r _; exec sleep 30"],
    stdin=subprocess.PIPE,
)
child.stdin.write(b"go\n")
child.stdin.close()
child.wait()
while True:
    signal.pause()
' &
    else
        bash -c 'sleep 30 & wait' &
    fi
    APP_PID=$!
    launched_pid="$APP_PID"
    launcher_pid="$launched_pid"
    owned_pid=$(wait_for_owned_child "$launched_pid") || {
        echo 'FAIL: real launcher child was not observed before cleanup' >&2
        exit 1
    }
    if [[ "$main_mode" != discover ]]; then
        MAIN_PID="$owned_pid"
    else
        MAIN_PID=""
    fi
    cleanup_started=$SECONDS
    trace_path="$EVIDENCE_DIR/cleanup-identity-${main_mode}.trace"
    run_cleanup_with_identity_trace "$trace_path"
    cleanup_finished=$SECONDS
    cleanup_delta=$((cleanup_finished - cleanup_started))
    [[ $- == *x* ]] && restored_xtrace_enabled=1
    if [[ "$PS4" != "$caller_ps4" ]] || (( restored_xtrace_enabled != caller_xtrace_enabled )); then
        printf 'FAIL: cleanup tracing did not restore caller state: mode=%s start=%s end=%s actual_delta=%s tracepath=%s\n' \
            "$main_mode" "$cleanup_started" "$cleanup_finished" "$cleanup_delta" "$trace_path" >&2
        exit 1
    fi
    if (( cleanup_delta > 6 )); then
        if ! cat "$trace_path" >&2; then
            printf 'WARN: startup cleanup trace could not be read: %s\n' "$trace_path" >&2
        fi
        printf 'FAIL: startup cleanup exceeded its bounded termination grace: mode=%s start=%s end=%s actual_delta=%s tracepath=%s\n' \
            "$main_mode" "$cleanup_started" "$cleanup_finished" "$cleanup_delta" "$trace_path" >&2
        exit 1
    fi
    if ! grep -Eq '^\+STARTUP_CLEANUP_TIME=[0-9]+$' "$trace_path"; then
        if ! cat "$trace_path" >&2; then
            printf 'WARN: startup cleanup trace could not be read: %s\n' "$trace_path" >&2
        fi
        printf 'FAIL: startup cleanup trace has no Bash SECONDS marker: mode=%s tracepath=%s\n' \
            "$main_mode" "$trace_path" >&2
        exit 1
    fi
    if [[ "$main_mode" == direct_ignoring || "$main_mode" == launcher_ignoring || \
        "$main_mode" == launcher_and_main_ignoring ]]; then
        expected_identity_calls=2
    else
        expected_identity_calls=1
    fi
    actual_identity_calls=$(grep -Ec \
        "^\\+STARTUP_CLEANUP_TRACE: packaged_verify_process_identity ${owned_pid} " \
        "$trace_path" || true)
    if (( actual_identity_calls != expected_identity_calls )); then
        printf 'FAIL: startup cleanup identity protocol mismatch: mode=%s start=%s end=%s actual_delta=%s identity_calls=%s expected_calls=%s tracepath=%s\n' \
            "$main_mode" "$cleanup_started" "$cleanup_finished" "$cleanup_delta" \
            "$actual_identity_calls" "$expected_identity_calls" "$trace_path" >&2
        exit 1
    fi
    if [[ "$main_mode" == direct_ignoring ]]; then
        actual_term_calls=$(grep -Ec \
            "^\\+STARTUP_CLEANUP_TRACE: kill -TERM ${owned_pid}$" "$trace_path" || true)
        actual_kill_calls=$(grep -Ec \
            "^\\+STARTUP_CLEANUP_TRACE: kill -KILL ${owned_pid}$" "$trace_path" || true)
        if (( actual_term_calls != 1 || actual_kill_calls != 1 )); then
            printf 'FAIL: shared main/launcher PID received duplicate signals: TERM=%s KILL=%s\n' \
                "$actual_term_calls" "$actual_kill_calls" >&2
            exit 1
        fi
    fi
    printf 'PASS: startup cleanup identity protocol: mode=%s start=%s end=%s actual_delta=%s identity_calls=%s tracepath=%s\n' \
        "$main_mode" "$cleanup_started" "$cleanup_finished" "$cleanup_delta" \
        "$actual_identity_calls" "$trace_path"
    [[ -z "$APP_PID" && -z "$MAIN_PID" ]] || {
        echo 'FAIL: shared cleanup helper did not clear owned PIDs' >&2
        exit 1
    }
    wait_for_exit "$owned_pid" || {
        echo 'FAIL: shared cleanup helper did not terminate the owned child' >&2
        exit 1
    }
    wait_for_exit "$launched_pid" || {
        echo 'FAIL: shared cleanup helper did not terminate the owned wrapper' >&2
        exit 1
    }
    launcher_pid=""
    [[ -f "$EVIDENCE_DIR/heartbeat.txt" && -f "$EVIDENCE_DIR/startup.log" && -d "$EVIDENCE_DIR/config" ]] || {
        echo 'FAIL: shared cleanup helper did not retain evidence' >&2
        exit 1
    }
    if [[ "$main_mode" == launcher_and_main_ignoring ]]; then
        [[ -f "$EVIDENCE_DIR/launcher-term-event" ]] || {
            echo 'FAIL: owned launcher did not record when it received TERM' >&2
            exit 1
        }
        [[ "$(<"$EVIDENCE_DIR/launcher-term-event")" == live-main ]] || {
            printf 'FAIL: launcher received TERM only after main exited: event=%s\n' \
                "$(<"$EVIDENCE_DIR/launcher-term-event")" >&2
            exit 1
        }
    fi
    kill -0 "$unrelated_pid" 2>/dev/null || {
        echo 'FAIL: shared cleanup helper killed an unrelated process' >&2
        exit 1
    }
}
