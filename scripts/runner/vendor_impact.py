from __future__ import annotations

from pathlib import Path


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
