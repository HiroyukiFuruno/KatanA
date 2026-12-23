"""実検査の入力を固定し、利用の終わった Cargo 出力を工程単位で回収する。"""
from contextlib import contextmanager, nullcontext
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time

from plan import steps
from receipt import SETTINGS, canonical, digest, require

sys.path.insert(1, str(Path(__file__).resolve().parents[1]))
from cargo_target_lease import target_lease

ROOT = Path.cwd()
GROUPS = ("workspace", "harness", "coverage")
# WHY: 同じ stable の検査では Release 版ワーカーを共有し、別の LLVM 計測環境へは持ち込まない。
BATCHES = (("workspace", "harness"), ("coverage",))


def group(phase):
    if phase in ("harness", "acceptance"):
        return "harness"
    if phase in ("coverage", "inventory"):
        return "coverage"
    return "workspace"


@contextmanager
def batch_steps(work, batch):
    # WHY: 単独の検査が終わった時の掃除から次の検査も使う出力を守る。計測用の出力は別途管理する。
    lifetime = target_lease(work / "target", exclusive=False) if "workspace" in batch else nullcontext()
    with lifetime:
        yield [(phase, argv) for phase, argv in steps() if group(phase) in batch]


def environment(work):
    # WHY: 認証情報や呼出元のテスト絞り込み、ツール上書きは検査に渡さない。
    safe = {k: os.environ[k] for k in ("PATH", "HOME", "USER", "LANG", "LOGNAME", "SHELL",
            "TMPDIR", "LC_ALL", "KATANA_SCRATCH_DIR", "CARGO_HOME", "RUSTUP_HOME") if k in os.environ}
    return dict(safe, **SETTINGS, CARGO_TARGET_DIR=str(work / "target"),
                RUSTUP_TOOLCHAIN="stable", PYTHONDONTWRITEBYTECODE="1")


def prepare(phase, argv, dest, env, work):
    args = [arg.replace("target/test-inventory/local", str(dest / "inventory")) for arg in argv]
    cwd = ROOT
    if phase == "coverage":
        env["CARGO_LLVM_COV_TARGET_DIR"] = str(work / "target/llvm-cov-target")
    if phase in ("type-check", "harness"):
        nested = work / "target/screenshot-harness"
        targets = (work / "target", nested) if phase == "harness" else (work / "target",)
        for path in targets:
            subprocess.run(["rtk", "proxy", "python3", "-B", "scripts/ci/cargo_target_init.py",
                            "--allow-external-target", path], env=env, check=True)
        if phase == "harness":
            args[1] = "CARGO_TARGET_DIR=" + str(nested)
    if phase == "acceptance":
        # WHY: 生成する PPTX の参照先は実行ディレクトリ直下の target に固定される。
        fixture = Path("scripts/screenshot/fixtures/v0-22-38-multi-format")
        shutil.copytree(ROOT / fixture, work / fixture)
        shutil.copytree(ROOT / ".cargo", work / ".cargo")
        args[0], args[2], args[4] = ROOT / args[0], ROOT / args[2], dest / "frames"
        cwd = work
    return args, cwd


def run(phase, argv, dest, work):
    env = environment(work)
    args, cwd = prepare(phase, argv, dest, env, work)
    path = dest / (phase + ".log")
    print(time.strftime("%FT%T%z"), phase, "start", flush=True)
    start = time.monotonic_ns()
    with path.open("xb") as stream:
        status = subprocess.run(["rtk", "proxy", *args], cwd=cwd, env=env,
                                stdout=stream, stderr=subprocess.STDOUT).returncode
    ms = max(1, (time.monotonic_ns() - start) // 10**6)
    result = dict(phase=phase, elapsed_ms=ms, exit=status, sha256=digest(path.read_bytes()))
    (dest / (phase + ".json")).write_text(canonical(result))
    print(time.strftime("%FT%T%z"), phase, "exit", status, ms, "ms", flush=True)
    if status:
        raise SystemExit(f"Failed {phase}, see {path}")


def execute(directory):
    directory = directory.resolve()
    for batch in BATCHES:
        subprocess.run(["rtk", "proxy", "just", "with-scratch", "python3", "-B",
                        Path(__file__).resolve(), directory, *batch], check=True)
    return [json.loads((directory / (label + ".json")).read_bytes()) for label, _ in steps()]


if __name__ == "__main__":
    dest = Path(sys.argv[1])
    work = Path(os.environ["KATANA_SCRATCH_DIR"]).resolve()
    batch = tuple(sys.argv[2:])
    require(batch in BATCHES and dest.is_dir() and dest.is_absolute())
    with batch_steps(work, batch) as commands:
        for phase, argv in commands:
            run(phase, argv, dest, work)
