"""親の出力領域を借りず、テスト用プロジェクト自身の target を使う。"""

from pathlib import Path

OUTPUT_KEYS = {
    "CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_BUILD_DIR",
    "CARGO_LLVM_COV_TARGET_DIR", "CARGO_LLVM_COV_BUILD_DIR", "LLVM_PROFILE_FILE",
}


def fixture_environment(root: Path, parent) -> dict[str, str]:
    environment = {
        key: value for key, value in parent.items()
        if key not in OUTPUT_KEYS and not key.startswith("GIT_")
    }
    environment["CARGO_TARGET_DIR"] = str(root / "target")
    return environment
