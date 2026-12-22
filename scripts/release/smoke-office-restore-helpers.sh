parse_office_logs() {
    local log_path="$1" source_path="$2" expected_format="$3" output="$4"
    python3 - "$log_path" "$source_path" "$expected_format" "$output" <<'PY'
import json
import pathlib
import re
import sys

log_path = pathlib.Path(sys.argv[1])
source_path = pathlib.Path(sys.argv[2])
expected_format = sys.argv[3]
output = pathlib.Path(sys.argv[4])
lines = log_path.read_text(errors="replace").splitlines() if log_path.is_file() else []
source_token = str(source_path.resolve())
uri_token = source_path.resolve().as_uri()
def field_equals(line, name, value):
    return re.search(r"(?:^|\s)" + re.escape(name) + r"=" + re.escape(value) + r"(?:\s|$)", line) is not None
source_seen = any(field_equals(line, "event", "document_file_read") and
                  field_equals(line, "path", source_token) for line in lines)
handoff_seen = any(field_equals(line, "event", "document_worker_handoff") and
                   field_equals(line, "format", expected_format) and
                   field_equals(line, "uri", uri_token) for line in lines)
frame_elapsed = None
for line in lines:
    if field_equals(line, "event", "document_frame_received") and field_equals(line, "format", expected_format):
        match = re.search(r"elapsed_ms=(\d+)", line)
        if match:
            frame_elapsed = int(match.group(1))
            break
output.write_text(json.dumps({"source_read": source_seen, "handoff": handoff_seen,
                              "frame_elapsed_ms": frame_elapsed}, indent=2) + "\n")
PY
}

parse_samples() {
    local samples_path="$1" output="$2"
    python3 - "$samples_path" "$output" <<'PY'
import json
import pathlib
import sys

samples_path, output = map(pathlib.Path, sys.argv[1:])
samples = []
poll_totals = {}
for line in samples_path.read_text().splitlines()[1:]:
    sample_id, elapsed, frame, pid, path, rss, cpu = line.split("\t", 6)
    sample = {"sample_id": int(sample_id), "elapsed_s": int(elapsed),
              "frame": int(frame) if frame.isdigit() else None, "pid": int(pid),
              "path": path, "rss_kib": int(rss or 0), "cpu_percent": float(cpu or 0)}
    samples.append(sample)
    total = poll_totals.setdefault(int(sample_id), {"rss_kib": 0, "cpu_percent": 0.0})
    total["rss_kib"] += sample["rss_kib"]
    total["cpu_percent"] += sample["cpu_percent"]
output.write_text(json.dumps({
    "samplings": samples,
    "peak_subtree_rss_kib": max((value["rss_kib"] for value in poll_totals.values()), default=0),
    "peak_subtree_cpu_percent": max((value["cpu_percent"] for value in poll_totals.values()), default=0),
}, indent=2) + "\n")
PY
}

if [[ "${1:-}" == "--contract-parse" ]]; then
    parse_office_logs "$2" "$3" "$4" "$5"
    parse_samples "$6" "$7"
    exit 0
fi

IDENTITY_HELPER="${ROOT_DIR}/scripts/release/packaged-process-identity.sh"
[[ -r "$IDENTITY_HELPER" ]] || { echo "FAIL: identity helper is missing" >&2; exit 1; }
source "$IDENTITY_HELPER"
source "${ROOT_DIR}/scripts/release/startup-process-cleanup.sh"

process_tree_pids() {
    local parent="$1" child
    echo "$parent"
    for child in $(pgrep -P "$parent" 2>/dev/null || true); do
        process_tree_pids "$child"
    done
}

case "$EXPECTED_FORMAT" in
    xlsx|pptx) ;;
    *) echo "FAIL: expected format must be xlsx or pptx: $EXPECTED_FORMAT" >&2; exit 2 ;;
esac
[[ -x "$MAIN_EXECUTABLE" ]] || { echo "FAIL: main executable is not executable: $MAIN_EXECUTABLE" >&2; exit 1; }
[[ -x "$WORKER_EXECUTABLE" ]] || { echo "FAIL: worker executable is not executable: $WORKER_EXECUTABLE" >&2; exit 1; }
[[ -f "$SOURCE_FILE" && -r "$SOURCE_FILE" ]] || { echo "FAIL: source file is not readable: $SOURCE_FILE" >&2; exit 1; }
case "${SOURCE_FILE##*.}" in
    "$EXPECTED_FORMAT") ;;
    *) echo "FAIL: source extension does not match expected format: $SOURCE_FILE" >&2; exit 2 ;;
esac

RUN_DIR=$(mktemp -d "${ROOT_DIR}/tmp/smoke-office-restore.XXXXXX")
CONFIG_DIR="${RUN_DIR}/config"
EVIDENCE_DIR="${RUN_DIR}/evidence"
HEARTBEAT="${RUN_DIR}/heartbeat.txt"
LOG_PATH="${RUN_DIR}/startup.log"
SAMPLES_PATH="${RUN_DIR}/samples.tsv"
LOG_STATE_PATH="${RUN_DIR}/log-state.json"
mkdir -p "$CONFIG_DIR" "$EVIDENCE_DIR"
APP_PID=""
MAIN_PID=""
WORKER_PID=""

EXPECTED_EXECUTABLE=$(packaged_canonical_path "$MAIN_EXECUTABLE")
EXPECTED_SHA256=$(packaged_sha256 "$EXPECTED_EXECUTABLE")
EXPECTED_WORKER=$(packaged_canonical_path "$WORKER_EXECUTABLE")
EXPECTED_WORKER_SHA256=$(packaged_sha256 "$EXPECTED_WORKER")
SOURCE_CANONICAL=$(packaged_canonical_path "$SOURCE_FILE")
SOURCE_SHA256=$(packaged_sha256 "$SOURCE_CANONICAL")
printf 'sample_id\telapsed_s\tframe\tpid\tpath\trss_kib\tcpu_percent\n' >"$SAMPLES_PATH"

python3 - "$CONFIG_DIR/settings.json" "$CONFIG_DIR/workspace.json" "$SOURCE_CANONICAL" <<'PY'
import json
import pathlib
import sys

settings_path, workspace_path, source = map(pathlib.Path, sys.argv[1:])
workspace = source.parent
settings = {
    "version": "0.2.3",
    "theme": {"theme": "dark", "icon_pack": "katana", "ui_contrast_offset": 0.0,
              "preset": "KatanaDark", "custom_color_overrides": None, "custom_themes": [],
              "active_custom_theme": None},
    "font": {"size": 14.0, "family": "monospace"},
    "workspace": {"last_workspace": str(workspace), "open_tabs": [str(source)],
                   "active_tab_idx": 0, "restore_session": True,
                   "open_workspace_in_tabs": True},
}
workspace_state = {"persisted": [str(workspace)], "histories": [str(workspace)],
                   "open_workspace_tabs": [str(workspace)], "active_workspace": str(workspace)}
settings_path.write_text(json.dumps(settings, indent=2) + "\n")
workspace_path.write_text(json.dumps(workspace_state, indent=2) + "\n")
PY

source "${ROOT_DIR}/scripts/release/startup-heartbeat.sh"
