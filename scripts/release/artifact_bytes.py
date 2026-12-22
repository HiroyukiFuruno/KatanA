from __future__ import annotations

import hashlib
import stat
import tarfile
import zipfile


class ArtifactIdentityError(ValueError):
    pass


def digest(stream):
    value = hashlib.sha256()
    total = 0
    while block := stream.read(1024 * 1024):
        total += len(block)
        if total > 2 * 1024**3:
            raise ArtifactIdentityError("executable exceeds 2 GiB safety limit")
        value.update(block)
    if total == 0:
        raise ArtifactIdentityError("empty executable")
    return value.hexdigest()


def regular(path):
    if path.is_symlink() or not path.is_file():
        raise ArtifactIdentityError(f"not a regular artifact: {path}")
    return path


def zip_digest(path, member):
    with zipfile.ZipFile(regular(path)) as archive:
        entries = [entry for entry in archive.infolist() if entry.filename == member]
        if len(entries) != 1:
            raise ArtifactIdentityError(f"missing or duplicate ZIP executable: {member}")
        entry = entries[0]
        if entry.is_dir() or stat.S_ISLNK(entry.external_attr >> 16):
            raise ArtifactIdentityError(f"nonregular ZIP executable: {member}")
        with archive.open(entry) as stream:
            return digest(stream)


def tar_digest(path, member):
    with tarfile.open(regular(path), "r:gz") as archive:
        entries = [entry for entry in archive.getmembers() if entry.name == member]
        if len(entries) != 1 or not entries[0].isfile():
            raise ArtifactIdentityError(f"missing, duplicate or nonregular TAR executable: {member}")
        with archive.extractfile(entries[0]) as stream:
            return digest(stream)


def compare(actual, record, field, label):
    expected = record.get(field)
    if not isinstance(expected, str) or actual != expected.lower():
        raise ArtifactIdentityError(f"published {label} does not match accepted {field}")
