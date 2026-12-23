from __future__ import annotations

from pathlib import Path
from document_host_io import fields
from document_host_io import reference
from document_host_io import require
from document_host_io import sha


ASSESSMENT = {"owner", "issue", "status", "score", "observation", "measurement"}
ISSUES = {
    "chrome_html": ("KRR", "https://github.com/HiroyukiFuruno/katana-render-runtime/issues/106"),
    # Officeの包括免除は作らない。採点未完は未完として残す。
    "office_independent_95": ("KDV", "https://github.com/HiroyukiFuruno/katana-document-viewer/issues/58"),
}


def assessments(root: Path, value: object) -> None:
    records = fields(value, set(ISSUES), "upstream assessments")
    for kind, (owner, issue) in ISSUES.items():
        record = fields(records[kind], ASSESSMENT, kind)
        require(record["owner"] == owner and record["issue"] == issue, "unknown owner/Issue cannot defer a host bug")
        status = record["status"]
        require(status in {"not_evaluated", "failed", "diverged"}, "host admission cannot manufacture a fidelity pass")
        require(record["observation"] in {"reference_unavailable", "comparison_failed", "measured_difference", "independent_95_incomplete"},
                "unknown upstream assessment")
        if status == "not_evaluated":
            require(record["measurement"] is None and record["score"] is None,
                    "unmeasured comparison must not synthesize a score/artifact")
            require(record["observation"] in {"reference_unavailable", "independent_95_incomplete"},
                    "unmeasured comparison cannot claim a measured difference")
        else:
            _, measured = reference(root, record["measurement"], "upstream measured artifact")
            fields(measured, {"schema", "assessment", "status", "score", "input_sha256", "reference_sha256", "measured_sha256"}, "upstream artifact")
            require(measured["schema"] == "katana-upstream-assessment-v1" and measured["assessment"] == kind
                    and measured["status"] == status and measured["score"] == record["score"],
                    "upstream measured artifact does not support the stated result")
            for field in ("input_sha256", "reference_sha256", "measured_sha256"):
                sha(measured[field], f"upstream {field}")
            require(record["observation"] == ("comparison_failed" if status == "failed" else "measured_difference"),
                    "comparison failed and measured divergence are different states")
            if record["score"] is not None:
                from document_host_io import number
                require(number(record["score"], "upstream score") < 95, "independent 95 claim needs strict evidence")
