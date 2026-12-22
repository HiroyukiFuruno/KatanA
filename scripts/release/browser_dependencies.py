import re
import sys
import tomllib
from pathlib import Path

cargo_path = Path(sys.argv[1])
lock_path = Path(sys.argv[2])
config_path = Path(sys.argv[3])
acceptance_cargo_path = Path(sys.argv[4])
acceptance_lock_path = Path(sys.argv[5])

with cargo_path.open("rb") as handle:
    cargo = tomllib.load(handle)
with lock_path.open("rb") as handle:
    lock = tomllib.load(handle)
with acceptance_cargo_path.open("rb") as handle:
    acceptance_cargo = tomllib.load(handle)
with acceptance_lock_path.open("rb") as handle:
    acceptance_lock = tomllib.load(handle)

dependencies = cargo.get("workspace", {}).get("dependencies", {})
manifest_release_lines = {
    "katana-document-viewer": (0, 5),
    "katana-render-runtime": (0, 4),
}
minimum_manifest_versions = {
    "katana-document-viewer": (0, 5, 2),
    "katana-render-runtime": (0, 4, 15),
}
minimum_lock_versions = {
    "katana-document-viewer": (0, 5, 2),
    "katana-render-runtime": (0, 4, 15),
}
exact_versions = {
    "katana-document-viewer": (0, 5, 2),
}


def dependency_version(
    name: str, expected_line: tuple[int, int], minimum: tuple[int, int, int]
) -> None:
    value = dependencies.get(name)
    if value is None:
        raise SystemExit(f"missing workspace dependency: {name}")
    if isinstance(value, dict):
        forbidden = [key for key in ("path", "git") if key in value]
        if forbidden:
            raise SystemExit(f"{name} uses forbidden dependency source: {forbidden[0]}")
        version = value.get("version")
    else:
        version = value
    if not isinstance(version, str):
        raise SystemExit(f"{name} must declare a crates.io version")
    match = re.fullmatch(r"\^?(\d+)\.(\d+)\.(\d+)", version)
    if match is None:
        raise SystemExit(f"{name} must use a single caret-compatible x.y.z requirement: {version}")
    actual = tuple(int(part) for part in match.groups())
    if name in exact_versions and actual != exact_versions[name]:
        required = exact_versions[name]
        raise SystemExit(
            f"{name} must declare exactly {required[0]}.{required[1]}.{required[2]}; "
            f"found {version}"
        )
    if actual[:2] != expected_line or actual < minimum:
        raise SystemExit(
            f"{name} must declare at least {minimum[0]}.{minimum[1]}.{minimum[2]} "
            f"on the {expected_line[0]}.{expected_line[1]}.x release line; found {version}"
        )


for dependency, expected_line in manifest_release_lines.items():
    dependency_version(
        dependency, expected_line, minimum_manifest_versions[dependency]
    )

patch_sources = [
    ("Cargo.toml", cargo.get("patch", {})),
    ("scripts/screenshot/Cargo.toml", acceptance_cargo.get("patch", {})),
]
if config_path.exists():
    with config_path.open("rb") as handle:
        config = tomllib.load(handle)
    patch_sources.append((str(config_path), config.get("patch", {})))

for source_label, patches in patch_sources:
    if not isinstance(patches, dict):
        continue
    for registry, overrides in patches.items():
        if not isinstance(overrides, dict):
            continue
        for dependency in manifest_release_lines:
            if dependency in overrides:
                raise SystemExit(
                    f"{dependency} must not be overridden in {source_label} [patch.{registry}]"
                )

for replacement in cargo.get("replace", {}):
    for dependency in manifest_release_lines:
        if replacement == dependency or replacement.startswith(f"{dependency}:"):
            raise SystemExit(f"{dependency} must not be overridden in [replace]")

registry_source = "registry+https://github.com/rust-lang/crates.io-index"


def validate_lock(label: str, lock_document: dict) -> None:
    packages = lock_document.get("package", [])
    for dependency, expected_line in manifest_release_lines.items():
        matches = [package for package in packages if package.get("name") == dependency]
        if len(matches) != 1:
            raise SystemExit(f"{label} must resolve exactly one {dependency} package")
        package = matches[0]
        version = package.get("version", "")
        version_match = re.fullmatch(r"(\d+)\.(\d+)\.(\d+)", version)
        if version_match is None:
            raise SystemExit(f"{label} has invalid {dependency} version: {version}")
        actual = tuple(int(part) for part in version_match.groups())
        minimum = minimum_lock_versions[dependency]
        if dependency in exact_versions and actual != exact_versions[dependency]:
            required = exact_versions[dependency]
            raise SystemExit(
                f"{label} must resolve {dependency} exactly "
                f"{required[0]}.{required[1]}.{required[2]}; found {version}"
            )
        if actual[:2] != expected_line or actual < minimum:
            raise SystemExit(
                f"{label} must resolve {dependency} at least "
                f"{minimum[0]}.{minimum[1]}.{minimum[2]} on the "
                f"{expected_line[0]}.{expected_line[1]}.x line; found {version}"
            )
        if package.get("source") != registry_source:
            raise SystemExit(f"{label} must resolve {dependency} from crates.io")
        checksum = package.get("checksum", "")
        if re.fullmatch(r"[0-9a-f]{64}", checksum) is None:
            raise SystemExit(f"{label} must checksum the crates.io {dependency} package")


validate_lock("Cargo.lock", lock)
validate_lock("scripts/screenshot/Cargo.lock", acceptance_lock)
