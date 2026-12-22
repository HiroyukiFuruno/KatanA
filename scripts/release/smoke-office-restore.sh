#!/usr/bin/env bash
set -euo pipefail

MAIN_EXECUTABLE="${1:-}"
WORKER_EXECUTABLE="${2:-}"
SOURCE_FILE="${3:-}"
EXPECTED_FORMAT="${4:-}"

ROOT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)

source "${ROOT_DIR}/scripts/release/smoke-office-restore-helpers.sh"
cleanup() {
    local status=$? candidate cleanup_failed=0
    trap - EXIT
    if [[ -z "$WORKER_PID" && -n "$APP_PID" ]]; then
        WORKER_PID=$(packaged_find_matching_pid "$APP_PID" "$EXPECTED_WORKER" || true)
    fi
    if [[ -n "$WORKER_PID" && -n "$APP_PID" ]] \
        && [[ "$(packaged_find_matching_pid "$APP_PID" "$EXPECTED_WORKER" || true)" == "$WORKER_PID" ]] \
        && packaged_verify_process_identity "$WORKER_PID" "$EXPECTED_WORKER" "$EXPECTED_WORKER_SHA256"; then
        kill "$WORKER_PID" 2>/dev/null || true
    fi
    terminate_verified_main
    if [[ -n "$APP_PID" ]] && launcher_is_owned_child "$APP_PID"; then
        kill "$APP_PID" 2>/dev/null || true
    fi
    for candidate in "$WORKER_PID" "$MAIN_PID" "$APP_PID"; do
        [[ -z "$candidate" ]] || wait "$candidate" 2>/dev/null || true
    done
    for _ in {1..20}; do
        local alive=0
        for candidate in "$WORKER_PID" "$MAIN_PID" "$APP_PID"; do
            if [[ -n "$candidate" ]] && kill -0 "$candidate" 2>/dev/null; then alive=1; fi
        done
        if (( alive == 0 )); then break; fi
        sleep 0.1
    done
    for candidate in "$WORKER_PID" "$MAIN_PID" "$APP_PID"; do
        if [[ -n "$candidate" ]] && kill -0 "$candidate" 2>/dev/null; then cleanup_failed=1; fi
    done
    [[ -f "$HEARTBEAT" ]] && cp "$HEARTBEAT" "$EVIDENCE_DIR/heartbeat.txt"
    [[ -f "$LOG_PATH" ]] && cp "$LOG_PATH" "$EVIDENCE_DIR/startup.log"
    cp "$CONFIG_DIR/settings.json" "$EVIDENCE_DIR/settings.json" 2>/dev/null || true
    cp "$CONFIG_DIR/workspace.json" "$EVIDENCE_DIR/workspace.json" 2>/dev/null || true
    cp "$SAMPLES_PATH" "$EVIDENCE_DIR/samples.tsv" 2>/dev/null || true
    if (( cleanup_failed )); then
        echo "FAIL: owned process remained after cleanup; evidence=$RUN_DIR" >&2
        status=1
    fi
    echo "Office restore evidence retained: $RUN_DIR" >&2
    exit "$status"
}
trap cleanup EXIT

KATANA_CONFIG_DIR="$CONFIG_DIR" \
KATANA_STARTUP_HEARTBEAT="$HEARTBEAT" \
KATANA_KDV_OFFICE_WORKER="$EXPECTED_WORKER" \
DEBUG=true \
    "$EXPECTED_EXECUTABLE" >"$LOG_PATH" 2>&1 &
APP_PID=$!

deadline=$((SECONDS + 30))
first_frame=""
last_frame=""
frame_advances=0
post_document_advances=0
document_frame=""
source_read_seen=false
handoff_seen=false
sample_id=0
while (( SECONDS < deadline )); do
    if [[ -z "$MAIN_PID" ]]; then
        MAIN_PID=$(packaged_find_matching_pid "$APP_PID" "$EXPECTED_EXECUTABLE" || true)
    fi
    if [[ -z "$MAIN_PID" && ! -d "/proc/$APP_PID" ]] && ! kill -0 "$APP_PID" 2>/dev/null; then
        echo "FAIL: main exited before document frame; evidence=$RUN_DIR" >&2
        exit 1
    fi
    if [[ -z "$first_frame" ]] && grep -qxF "first-frame" "$HEARTBEAT" 2>/dev/null; then
        first_frame=$(heartbeat_frame "$HEARTBEAT" || true)
        last_frame="$first_frame"
    elif [[ -n "$first_frame" ]]; then
        current_frame=$(require_heartbeat_advance "$HEARTBEAT" "$last_frame" || true)
        [[ "$current_frame" =~ ^[0-9]+$ ]] || { echo "FAIL: heartbeat stalled; evidence=$RUN_DIR" >&2; exit 1; }
        frame_advances=$((frame_advances + 1))
        last_frame="$current_frame"
        [[ -n "$document_frame" ]] && post_document_advances=$((post_document_advances + 1))
    fi
    if [[ -z "$WORKER_PID" && -n "$MAIN_PID" ]]; then
        WORKER_PID=$(packaged_find_matching_pid "$MAIN_PID" "$EXPECTED_WORKER" || true)
    fi
    parse_office_logs "$LOG_PATH" "$SOURCE_CANONICAL" "$EXPECTED_FORMAT" "$LOG_STATE_PATH"
    if grep -q '"source_read": true' "$LOG_STATE_PATH"; then source_read_seen=true; fi
    if grep -q '"handoff": true' "$LOG_STATE_PATH"; then handoff_seen=true; fi
    if [[ -z "$document_frame" ]]; then
        document_frame=$(sed -n 's/.*"frame_elapsed_ms": \([0-9][0-9]*\).*/\1/p' "$LOG_STATE_PATH")
    fi
    sample_frame=$(heartbeat_frame "$HEARTBEAT" 2>/dev/null || true)
    sample_id=$((sample_id + 1))
    if [[ -n "$APP_PID" ]]; then
        process_tree_pids "$APP_PID" | while IFS= read -r pid; do
            image=$(packaged_process_image "$pid" || true)
            rss=$(ps -o rss= -p "$pid" 2>/dev/null | tr -d '[:space:]' || true)
            cpu=$(ps -o %cpu= -p "$pid" 2>/dev/null | tr -d '[:space:]' || true)
            printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$sample_id" "$SECONDS" "$sample_frame" "$pid" "$image" "${rss:-0}" "${cpu:-0}" >>"$SAMPLES_PATH"
        done
    fi
    if [[ -n "$first_frame" && "$post_document_advances" -ge 2 && -n "$document_frame" \
        && "$source_read_seen" == true && "$handoff_seen" == true && -n "$WORKER_PID" ]]; then
        break
    fi
    sleep 0.2
done

[[ -n "$MAIN_PID" ]] || { echo "FAIL: launched main identity was not observed; evidence=$RUN_DIR" >&2; exit 1; }
packaged_verify_process_identity "$MAIN_PID" "$EXPECTED_EXECUTABLE" "$EXPECTED_SHA256" || {
    echo "FAIL: main identity mismatch; evidence=$RUN_DIR" >&2; exit 1;
}
[[ -n "$WORKER_PID" ]] || { echo "FAIL: office worker identity was not observed; evidence=$RUN_DIR" >&2; exit 1; }
packaged_verify_process_identity "$WORKER_PID" "$EXPECTED_WORKER" "$EXPECTED_WORKER_SHA256" || {
    echo "FAIL: worker identity mismatch; evidence=$RUN_DIR" >&2; exit 1;
}
[[ -n "$first_frame" && "$post_document_advances" -ge 2 && -n "$document_frame" \
    && "$source_read_seen" == true && "$handoff_seen" == true ]] || {
    echo "FAIL: office restore did not prove bounded frame progress and document frame; evidence=$RUN_DIR" >&2
    exit 1
}

parse_samples "$SAMPLES_PATH" "$EVIDENCE_DIR/samples-summary.json"
python3 - "$EVIDENCE_DIR/office-restore.json" "$SAMPLES_PATH" "$EXPECTED_FORMAT" "$SOURCE_CANONICAL" "$SOURCE_SHA256" "$EXPECTED_EXECUTABLE" "$EXPECTED_SHA256" "$MAIN_PID" "$EXPECTED_WORKER" "$EXPECTED_WORKER_SHA256" "$WORKER_PID" "$first_frame" "$last_frame" "$document_frame" "$frame_advances" <<'PY'
import json
import pathlib
import sys

(_, output, samples_path, fmt, source, source_sha, main, main_sha, main_pid, worker,
 worker_sha, worker_pid, first, last, document_elapsed, advances) = sys.argv
samples = []
poll_totals = {}
for line in pathlib.Path(samples_path).read_text().splitlines()[1:]:
    sample_id, elapsed, frame, pid, path, rss, cpu = line.split("\t", 6)
    sample = {"sample_id": int(sample_id), "elapsed_s": int(elapsed),
                    "frame": int(frame) if frame.isdigit() else None,
                    "pid": int(pid), "path": path, "rss_kib": int(rss or 0),
                    "cpu_percent": float(cpu or 0)}
    samples.append(sample)
    totals = poll_totals.setdefault(int(sample_id), {"rss_kib": 0, "cpu_percent": 0.0})
    totals["rss_kib"] += sample["rss_kib"]
    totals["cpu_percent"] += sample["cpu_percent"]
payload = {
    "mode": "office_restore_native_diagnostic",
    "expected_format": fmt,
    "source_path": source,
    "source_sha256": source_sha,
    "main_path": main,
    "main_sha256": main_sha,
    "main_pid": int(main_pid),
    "worker_path": worker,
    "worker_sha256": worker_sha,
    "worker_pid": int(worker_pid),
    "first_frame": int(first),
    "last_frame": int(last),
    "heartbeat_advances": int(advances),
    "document_frame_elapsed_ms": int(document_elapsed),
    "samplings": samples,
    "peak_subtree_rss_kib": max((total["rss_kib"] for total in poll_totals.values()), default=0),
    "peak_subtree_cpu_percent": max((total["cpu_percent"] for total in poll_totals.values()), default=0),
    "clean_machine": False,
    "normal_close": False,
    "acceptance_scope": "native diagnostic only; no UI quality or distribution acceptance",
}
pathlib.Path(output).write_text(json.dumps(payload, indent=2) + "\n")
PY
echo "PASS: native Office restore diagnostic format=$EXPECTED_FORMAT source=$SOURCE_CANONICAL main_pid=$MAIN_PID worker_pid=$WORKER_PID first_frame=$first_frame document_frame_elapsed_ms=$document_frame frame_advances=$frame_advances evidence=$RUN_DIR"
