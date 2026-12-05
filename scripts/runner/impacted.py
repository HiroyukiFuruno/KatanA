#!/usr/bin/env python3
import subprocess
import json
import os
import platform
import sys
from pathlib import Path

def get_workspace_members():
    cmd = ["cargo", "metadata", "--format-version", "1", "--no-deps"]
    result = subprocess.run(cmd, capture_output=True, text=True, check=True)
    metadata = json.loads(result.stdout)
    return metadata['packages'], metadata.get('resolve', {'nodes': []})


def get_full_cargo_metadata():
    result = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--locked"],
        capture_output=True,
        text=True,
        check=True,
    )
    return json.loads(result.stdout)


def resolve_vendor_impacted_packages(diffs, metadata):
    workspace_root = Path(metadata["workspace_root"]).resolve()
    workspace_ids = set(metadata["workspace_members"])
    packages = {package["id"]: package for package in metadata["packages"]}
    vendor_packages = {
        package_id: package
        for package_id, package in packages.items()
        if "/vendor/" in Path(package["manifest_path"]).as_posix()
    }

    matched = set()
    for diff in diffs:
        changed = (workspace_root / diff).resolve()
        if changed.name in {"Cargo.toml", "Cargo.lock"}:
            return {packages[package_id]["name"] for package_id in workspace_ids}

        candidates = []
        for package_id, package in vendor_packages.items():
            package_dir = Path(package["manifest_path"]).resolve().parent
            try:
                changed.relative_to(package_dir)
            except ValueError:
                continue
            candidates.append(package_id)
        if not candidates:
            return {packages[package_id]["name"] for package_id in workspace_ids}
        matched.update(candidates)

    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    reverse = {package_id: set() for package_id in nodes}
    for package_id, node in nodes.items():
        for dependency_id in node["dependencies"]:
            reverse.setdefault(dependency_id, set()).add(package_id)

    reachable = set(matched)
    pending = list(matched)
    while pending:
        package_id = pending.pop()
        for dependent_id in reverse.get(package_id, set()):
            if dependent_id not in reachable:
                reachable.add(dependent_id)
                pending.append(dependent_id)

    impacted = reachable & workspace_ids
    if not impacted:
        return {packages[package_id]["name"] for package_id in workspace_ids}
    return {packages[package_id]["name"] for package_id in impacted}


def get_vendor_impacted_packages(diffs, workspace_packages):
    try:
        metadata = get_full_cargo_metadata()
        return resolve_vendor_impacted_packages(diffs, metadata)
    except (OSError, subprocess.CalledProcessError, KeyError, json.JSONDecodeError):
        return {package["name"] for package in workspace_packages}

def get_git_diff():
    paths = set()
    result = subprocess.run(
        ["git", "diff", "--name-only", "origin/master...HEAD"],
        capture_output=True,
        text=True,
        check=True,
    )
    paths.update(result.stdout.splitlines())

    result = subprocess.run(
        ["git", "diff", "--name-only", "HEAD"],
        capture_output=True,
        text=True,
        check=True,
    )
    paths.update(result.stdout.splitlines())

    result = subprocess.run(
        ["git", "ls-files", "--others", "--exclude-standard"],
        capture_output=True,
        text=True,
        check=True,
    )
    paths.update(result.stdout.splitlines())
    return sorted(path for path in paths if path)


def get_impacted_paths():
    return get_git_diff()


def has_screenshot_changes(diffs):
    return any(
        diff == "scripts/screenshot"
        or diff.startswith("scripts/screenshot/")
        or diff.startswith("vendor/")
        for diff in diffs
    )


def screenshot_target_dir():
    scratch = os.environ.get("KATANA_SCRATCH_DIR")
    if scratch:
        return f"{scratch}/cargo-target/screenshot-harness"
    return "target/screenshot-harness"

def determine_impacted_packages():
    packages, resolve = get_workspace_members()
    diffs = get_impacted_paths()

    impacted_packages = set()
    global_impact = False
    vendor_diffs = []

    for diff in diffs:
        if diff == "scripts/screenshot" or diff.startswith("scripts/screenshot/"):
            continue
        if (
            diff in ["Cargo.toml", "Cargo.lock", "Justfile", "rust-toolchain.toml"]
            or diff.startswith("just/")
            or diff.startswith("scripts/")
            or diff.startswith(".github/")
            or diff.startswith(".cargo/")
        ):
            global_impact = True
            break

        if diff.startswith("vendor/"):
            vendor_diffs.append(diff)
            continue

        if diff.startswith("assets/"):
            impacted_packages.add("katana-ui")
            continue

        if diff.startswith("crates/"):
            crate_name = diff.split("/")[1]
            impacted_packages.add(crate_name)

    if global_impact:
        return [m['name'] for m in packages]

    if vendor_diffs:
        impacted_packages.update(
            get_vendor_impacted_packages(vendor_diffs, packages)
        )

    dep_graph = {}
    for pkg in packages:
        dep_graph[pkg['name']] = [dep['name'] for dep in pkg['dependencies'] if dep['name'] in [p['name'] for p in packages]]

    final_impacted = set(impacted_packages)

    changed = True
    while changed:
        changed = False
        for pkg in packages:
            if pkg['name'] not in final_impacted:
                if any(dep in final_impacted for dep in dep_graph[pkg['name']]):
                    final_impacted.add(pkg['name'])
                    changed = True

    return list(final_impacted)


def run_screenshot_check():
    diffs = get_impacted_paths()
    if not has_screenshot_changes(diffs):
        print("No screenshot workspace changes. Skipping screenshot check.")
        return 0
    manifest = "scripts/screenshot/Cargo.toml"
    environment = os.environ.copy()
    if platform.system() == "Darwin":
        existing_flags = environment.get("RUSTFLAGS", "").strip()
        environment["RUSTFLAGS"] = f"{existing_flags} -D warnings".strip()
    target_dir = screenshot_target_dir()
    commands = [
        ["python3", "-B", "scripts/ci/isolated-test-config.py", "--", "env",
         f"CARGO_TARGET_DIR={target_dir}", "cargo", "check", "--locked",
         "--release", "--manifest-path", manifest, "--all-targets"],
        ["python3", "-B", "scripts/ci/isolated-test-config.py", "--", "env",
         f"CARGO_TARGET_DIR={target_dir}", "cargo", "test", "--locked",
         "--release", "--manifest-path", manifest, "--all-targets"],
    ]
    for command in commands:
        status = subprocess.run(command, env=environment).returncode
        if status:
            return status
    return 0

if __name__ == "__main__":
    action = sys.argv[1] if len(sys.argv) > 1 else "list"
    if action == "screenshot-test":
        sys.exit(run_screenshot_check())
    packages = determine_impacted_packages()

    if action == "clippy":
        if not packages:
            print("No packages impacted. Skipping clippy.")
            sys.exit(0)
        cmd = ["cargo", "clippy"]
        for p in packages:
            cmd.extend(["-p", p])
        cmd.extend(["--", "-D", "warnings"])
        print(f"Running clippy for: {', '.join(packages)}")
        sys.exit(subprocess.run(cmd).returncode)
    elif action == "test":
        if not packages:
            print("No packages impacted. Skipping tests.")
            sys.exit(0)
        cmd = ["cargo", "test"]
        for p in packages:
            cmd.extend(["-p", p])
        if len(sys.argv) > 2:
            cmd.extend(sys.argv[2:])
        print(f"Running tests for: {', '.join(packages)}")
        sys.exit(subprocess.run(cmd).returncode)
    else:
        print(",".join(packages))
