create_owned_volume() {
    local name=$1 purpose=$2 labels
    docker volume create \
        --label "io.katana.owner=HiroyukiFuruno/KatanA" \
        --label "io.katana.purpose=$purpose" \
        --label "io.katana.run-id=$RUN_ID" \
        "$name" >/dev/null
    labels=$(docker volume inspect -f '{{json .Labels}}' "$name")
    python3 - "$labels" "$purpose" "$RUN_ID" <<'PY'
import json
import sys
labels = json.loads(sys.argv[1] or "{}")
expected = {
    "io.katana.owner": "HiroyukiFuruno/KatanA",
    "io.katana.purpose": sys.argv[2],
    "io.katana.run-id": sys.argv[3],
}
if any(labels.get(key) != value for key, value in expected.items()):
    raise SystemExit("Docker volume name already exists without the expected owner/purpose labels")
PY
}

cleanup() {
    local status=$?
    trap - EXIT
    set +e
    python3 "$ROOT_DIR/scripts/docker/ui-functional-cleanup.py" \
        --root "$ROOT_DIR" --run-dir "$RUN_DIR" --run-id "$RUN_ID" \
        --app-name "$APP" --observer-name "$OBSERVER" \
        --app-id-file "$RUN_DIR/app.id" --observer-id-file "$RUN_DIR/observer.id" \
        --x11-volume "$X11_VOLUME" --evidence-volume "$EVIDENCE_VOLUME" \
        --initial-status "$status"
    exit $?
}
