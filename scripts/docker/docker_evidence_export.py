from __future__ import annotations

from pathlib import Path
import subprocess
import tempfile
from typing import BinaryIO


ERROR_TAIL_BYTES = 16 * 1024

def export_evidence(observer_id: str, evidence_dir: Path) -> None:
    evidence_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryFile() as producer_error, tempfile.TemporaryFile() as extractor_error:
        producer = start_archive_producer(observer_id, producer_error)
        try:
            extractor = start_host_extractor(evidence_dir, producer.stdout, extractor_error)
        except OSError:
            producer.stdout.close()
            producer.terminate()
            producer.wait()
            raise
        producer.stdout.close()
        extractor_status = extractor.wait()
        producer_status = producer.wait()
        errors = collect_export_errors(producer_status, producer_error, extractor_status, extractor_error)
        if errors:
            raise RuntimeError("; ".join(errors))


def start_archive_producer(observer_id: str, error_log: BinaryIO) -> subprocess.Popen[bytes]:
    return subprocess.Popen([
        "docker", "exec", observer_id, "tar", "--exclude=./package", "-C", "/evidence", "-cf", "-", "."
    ], stdout=subprocess.PIPE, stderr=error_log)


def start_host_extractor(evidence_dir: Path, archive: BinaryIO,
                         error_log: BinaryIO) -> subprocess.Popen[bytes]:
    return subprocess.Popen(["tar", "-xf", "-", "-C", str(evidence_dir)], stdin=archive,
                            stdout=subprocess.DEVNULL, stderr=error_log)


def read_error_tail(error_log: BinaryIO) -> str:
    error_log.seek(0, 2)
    size = error_log.tell()
    error_log.seek(max(0, size - ERROR_TAIL_BYTES))
    excerpt = error_log.read(ERROR_TAIL_BYTES).decode(errors="replace").strip()
    if size > ERROR_TAIL_BYTES:
        return f"[earlier error output omitted] {excerpt}"
    return excerpt


def collect_export_errors(producer_status: int, producer_error: BinaryIO,
                          extractor_status: int, extractor_error: BinaryIO) -> list[str]:
    errors = []
    producer_message = read_error_tail(producer_error)
    extractor_message = read_error_tail(extractor_error)
    if producer_status:
        message = producer_message or "no diagnostic output"
        errors.append(f"Docker archive producer exited with status {producer_status}: {message}")
    if extractor_status:
        message = extractor_message or "no diagnostic output"
        errors.append(f"host tar extraction exited with status {extractor_status}: {message}")
    return errors
