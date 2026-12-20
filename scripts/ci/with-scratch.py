#!/usr/bin/env python3
"""Run a command with a disposable directory in KATANA_SCRATCH_DIR."""

import os
import platform
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from cargo_target_lease import run_process_group
import scratch_registry


def remove_scratch(directory: Path, device: int, inode: int) -> None:
    entry = directory.lstat()
    if directory.resolve() != directory or (entry.st_dev, entry.st_ino) != (device, inode):
        raise RuntimeError("scratch directory identity changed")
    # WHY: 同じグループに属さないプロセスからの利用も確認してから削除する。
    lsof = "/usr/sbin/lsof" if sys.platform == "darwin" else shutil.which("lsof")
    if lsof is None:
        raise RuntimeError("lsof is required to verify scratch usage")
    check = subprocess.run([lsof, "-t", "+D", str(directory)], capture_output=True, text=True)
    if check.returncode not in {0, 1} or check.stderr or check.stdout:
        raise RuntimeError("scratch directory may still be in use")
    shutil.rmtree(directory)


EXPLICIT = {"RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_RUSTC_WRAPPER",
            "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_TARGET"}


def has_config(cwd, home):
    if sys.version_info < (3, 11):
        return True
    import tomllib

    for directory in [home, *(path / ".cargo" for path in (cwd, *cwd.parents))]:
        for name in ("config", "config.toml"):
            file = directory / name
            if file.is_file():
                config = tomllib.loads(file.read_text(encoding="utf-8"))
                if "include" in config or {"rustc-wrapper", "rustc-workspace-wrapper",
                                          "build-dir", "target-dir"} & config.get("build", {}).keys():
                    return True
    return False


def cache_settings(cwd, env, directory):
    if (env.get("WORKSPACE_RUST_CACHE", "1") != "1" or EXPLICIT.intersection(env)
            or any(key.startswith("SCCACHE_") for key in env)):
        return {}
    cargo_home = Path(env.get("CARGO_HOME", Path.home() / ".cargo")).expanduser().resolve()
    if has_config(cwd, cargo_home):
        return {}
    binary = shutil.which("sccache")
    if not binary:
        print("sccache unavailable; running Cargo directly", file=sys.stderr)
        return {}
    cache = Path.home() / ".cache" / "katana" / f"sccache-{sys.platform}-{platform.machine()}"
    cache.mkdir(parents=True, exist_ok=True, mode=0o700)
    wrapper = directory / "registry-wrapper.sh"
    wrapper.write_text(REGISTRY_WRAPPER, encoding="utf-8")
    wrapper.chmod(0o700)
    return {
        "RUSTC_WRAPPER": str(wrapper),
        "WORKSPACE_REGISTRY_SRC": str(cargo_home / "registry/src"),
        "WORKSPACE_SCCACHE": binary,
        "SCCACHE_SERVER_UDS": str(cache / "server.sock"),
        "SCCACHE_CONF": os.devnull,
        "SCCACHE_DIR": str(cache / "objects"),
        "SCCACHE_CACHE_SIZE": "4G",
    }


REGISTRY_WRAPPER = r"""#!/bin/sh
# Cargo はローカルの crate にも同じ wrapper を呼ぶ。共有するのは registry 由来のライブラリだけ。
case "${CARGO_MANIFEST_DIR-}" in
    "$WORKSPACE_REGISTRY_SRC"/*/*) ;;
    *) exec "$@" ;;
esac
if [ -n "${CARGO_PRIMARY_PACKAGE-}" ]; then
    exec "$@"
fi
previous=
library=no
for arg do
    case "$arg" in
        incremental=*|-Cincremental=*|*instrument-coverage*) exec "$@" ;;
    esac
    case "$previous:$arg" in
        --crate-type:lib|--crate-type:rlib) library=yes ;;
    esac
    previous=$arg
done
if [ "$library" = yes ]; then
    # 通常ビルドでは、検証ごとに異なる coverage 専用パスを依存のキーに含めない。
    unset CARGO_LLVM_COV_TARGET_DIR CARGO_LLVM_COV_BUILD_DIR
    # 常駐サーバーが最初の検証終了時に消える TMPDIR を引き継がないようにする。
    export TMPDIR="${SCCACHE_DIR%/*}"
    exec "$WORKSPACE_SCCACHE" "$@"
fi
exec "$@"
"""


def dev_cargo(args):
    """just with-scratch dev-cargo test --lib. Set WORKSPACE_RUST_CACHE=0 to disable sccache.

    同じ OS・CPU の共有上限は 4 GiB。macOS arm64 で初期 1,876.45 MiB の同じ内容から
    Chat UI のライブラリテストを2回実行すると 2 GiB でも初期ファイルは全件残った。
    KDV の V8 契約検査を2回実行すると 2 GiB では86ファイルが失われ、4 GiB で全件残った。
    ヒット数は同じ。両方で初期内容を保持できた最小の検証済み設定を採用した。
    作業内容やツールチェーンが変わったら追い出しと再コンパイルを再確認する。
    """
    if os.name != "posix":
        raise SystemExit("dev-cargo requires POSIX scratch cleanup")
    if not args or args[0] not in ("check", "test", "clippy", "build"):
        raise SystemExit("usage: just with-scratch dev-cargo {check,test,clippy,build} [options]")
    flags = args[:args.index("--")] if "--" in args else args
    excluded = {"--release", "-r", "--profile", "--target", "--config", "--manifest-path",
                "--target-dir", "--no-run", "--artifact-dir", "--out-dir", "-C"}
    if any(arg.split("=", 1)[0] in excluded for arg in flags):
        raise SystemExit("Use the regular Cargo command for custom outputs or release builds")
    env = os.environ.copy()
    if "CI" in env or any(key in env for key in ("CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR",
                                                 "CARGO_BUILD_BUILD_DIR")):
        raise SystemExit("Use the regular Cargo command for CI or a preconfigured build directory")
    return ["cargo", args[0], "--locked", *args[1:]]


def run(command: list[str]) -> int:
    disposable = command[:1] == ["dev-cargo"]
    if disposable:
        command = dev_cargo(command[1:])
    if os.name == "posix":
        scratch_registry.retry(remove_scratch)
    directory = Path(tempfile.mkdtemp(prefix="katana-scratch-")).resolve()
    entry = directory.stat()
    environment = os.environ.copy() | {"KATANA_SCRATCH_DIR": str(directory)}
    if disposable:
        try:
            target = str(directory / "target")
            environment.update(cache_settings(Path.cwd(), environment, directory))
            environment.update(CARGO_TARGET_DIR=target, CARGO_BUILD_TARGET_DIR=target, CARGO_BUILD_BUILD_DIR=target)
        except (OSError, ValueError):
            remove_scratch(directory, entry.st_dev, entry.st_ino)
            raise
    lease = None
    descriptors = ()
    if os.name == "posix":
        lease, token = scratch_registry.register(directory, entry)
        descriptors = (lease.fileno(),)
        command = [sys.executable, "-B", scratch_registry.__file__, str(lease.fileno()), *command]
    try:
        status = run_process_group(command, Path.cwd(), environment, descriptors)
    except SystemExit as error:
        status = int(error.code)
    except FileNotFoundError as error:
        print(f"Could not start scratch command: {error}", file=sys.stderr)
        status = 127
    except OSError as error:
        print(f"Could not verify scratch command exit, retained {directory}: {error}", file=sys.stderr)
        if lease:
            lease.close()
        return 1

    status = 128 - status if status < 0 else status
    if os.name != "posix":
        print(f"Scratch retained because descendant exit is unverified: {directory}", file=sys.stderr)
        return status
    try:
        scratch_registry.check_identity(directory, token)
        remove_scratch(directory, entry.st_dev, entry.st_ino)
        Path(lease.name).unlink()
    except (OSError, RuntimeError) as error:
        print(f"Scratch cleanup refused for {directory}: {error}", file=sys.stderr)
        return status or 1
    finally:
        lease.close()
    return status


if __name__ == "__main__":
    arguments = sys.argv[1:]
    if arguments[:1] == ["--"]:
        arguments = arguments[1:]
    if not arguments:
        raise SystemExit("usage: with-scratch.py -- command [args ...]")
    raise SystemExit(run(arguments))
