#!/usr/bin/env bash
set -euo pipefail

# WHY: 公開記録と既存受入検査を同じ固定依存環境で実行する。
environment="tmp/release-evidence-python"
python_bin="$environment/bin/python"

valid_venv() {
    [[ -x "$python_bin" && -f "$environment/pyvenv.cfg" ]] || return 1
    "$python_bin" -c 'import sys; raise SystemExit(0 if sys.prefix != sys.base_prefix else 1)'
}

if ! valid_venv; then
    python3 -m venv "$environment"
fi
valid_venv || {
    echo "evidence Python environment is not an isolated venv: $environment" >&2
    exit 1
}
"$environment/bin/python" -m pip install --disable-pip-version-check --only-binary=:all: -r scripts/release/evidence-requirements.txt
