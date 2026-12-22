"""保護された master から、版に従属するファイルの正確な内容を復元する。"""
from datetime import datetime, timedelta, timezone
from pathlib import Path
import re
import sys
import tomllib

from manual_bump_transition import blob, expected_files, git, workspace_names

SCREEN = "scripts/screenshot/Cargo.lock"


def screen_lock(root, base, version, cargo):
    names = workspace_names(root, base, cargo)
    previous = cargo["workspace"]["package"]["version"]
    lock = blob(root, base, SCREEN)
    found = set()
    for package in tomllib.loads(lock)["package"]:
        name = package["name"]
        if name not in names or "source" in package:
            continue
        if name in found or package["version"] != previous:
            raise ValueError("unexpected workspace version in screen lock")
        found.add(name)
        key = f'[[package]]\nname = "{name}"\nversion = "{previous}"'
        if lock.count(key) != 1:
            raise ValueError("ambiguous workspace entry in screen lock")
        lock = lock.replace(key, key.removesuffix(previous + '"') + version[1:] + '"')
    if not found:
        raise ValueError("missing workspace entries in screen lock")
    return lock


def notes(root, base, version, previous):
    instant = int(git(root, "show", "-s", "--format=%ct", base))
    result = {}
    for lang, path, offset, tz in (("en", "CHANGELOG.md", 0, "UTC"), ("ja", "CHANGELOG.ja.md", 9, "JST")):
        old = blob(root, base, path)
        prefix, marker, rest = old.partition("## [")
        if not marker or not rest.startswith(previous + "] - ") or f"## [{version[1:]}]" in old:
            raise ValueError("unexpected changelog version")
        fragment = blob(root, base, f"scripts/release/notes/{version}.{lang}.md")
        if not fragment.startswith("### ") or not re.search(r"(?m)^- \S", fragment) or re.search(r"(?m)^#{1,2} ", fragment):
            raise ValueError("invalid reviewed changelog section")
        date = datetime.fromtimestamp(instant, timezone(timedelta(hours=offset)))
        header = f"## [{version[1:]}] - {date:%Y-%m-%d %H:%M:%S} ({tz})"
        result[path] = prefix + header + "\n\n" + fragment.rstrip() + "\n\n" + marker + rest
    return result


def reviewed_files(root, base, version):
    result = expected_files(root, base, version)
    if git(root, "ls-tree", base, "--", SCREEN):
        cargo = tomllib.loads(blob(root, base, "Cargo.toml"))
        result[SCREEN] = screen_lock(root, base, version, cargo)
        result.update(notes(root, base, version, cargo["workspace"]["package"]["version"]))
    return result


if __name__ == "__main__":
    base, version = sys.argv[1:]
    for name, data in reviewed_files(Path.cwd(), base, version).items():
        if name in {"CHANGELOG.md", "CHANGELOG.ja.md"}:
            Path(name).write_text(data, encoding="utf-8")
