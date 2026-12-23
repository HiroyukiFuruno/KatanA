from __future__ import annotations

import json
import re
import subprocess


OWNER_LABEL = "io.katana.owner"
PURPOSE_LABEL = "io.katana.purpose"
RUN_LABEL = "io.katana.run-id"
OWNER = "HiroyukiFuruno/KatanA"
RETENTION_DAYS = 30
RUN_ID_RE = re.compile(r"docker-ui-functional\.[A-Za-z0-9][A-Za-z0-9._-]{0,107}\Z")


def docker(*args: str, check: bool = True) -> str:
    result = subprocess.run(["docker", *args], capture_output=True, text=True, check=False)
    if check and result.returncode:
        raise RuntimeError(result.stderr.strip() or f"docker {' '.join(args)} failed")
    return result.stdout


def inspect_volume(name: str) -> dict:
    raw = json.loads(docker("volume", "inspect", name))
    if len(raw) != 1:
        raise RuntimeError(f"expected one volume inspection for {name}")
    return raw[0]


def volume_refs(name: str) -> list[str]:
    # WHY: 作成済み・停止中のコンテナも参照として保護する。
    return [line for line in docker("ps", "-aq", "--filter", f"volume={name}").splitlines() if line]


def list_owned_volumes() -> list[str]:
    return [line for line in docker("volume", "ls", "-q", "--filter", f"label={OWNER_LABEL}={OWNER}").splitlines() if line]
