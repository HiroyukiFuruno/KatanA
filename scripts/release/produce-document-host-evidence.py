#!/usr/bin/env python3
"""実pair rawを検査して公開可能な型付きtranscriptへ落とす。UI入力や測定値は生成しない。"""

from __future__ import annotations

import argparse
from pathlib import Path
import sys
from document_host_acceptance import APPROVAL
from document_host_acceptance import EVIDENCE_RELATIVE
from document_host_acceptance import PUBLISHED_EVIDENCE_RELATIVE
from document_host_acceptance import POLICY
from document_host_acceptance import provenance
from document_host_io import decode
from document_host_io import digest
from document_host_io import fields
from document_host_io import legacy
from document_host_io import read
from document_host_io import require
from document_host_io import write_new
from host_operation_evidence import (
    PrivateRun, input_digest, input_fnv, opened_identity, operation, receipt,
)
from host_pair_evidence import pair


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--run-map", type=Path, required=True, help="private map of actual run directories, inputs and operation packets")
    parser.add_argument("--output-directory", type=Path, required=True)
    parser.add_argument("--phase", choices=("prepublish", "postpublication"), default="prepublish")
    parser.add_argument("--publication-receipt", type=Path)
    args = parser.parse_args()
    try:
        root = args.root.resolve()
        mapping = fields(decode(read(args.run_map)), {"schema", "provenance", "bundle", "runs", "upstream_assessments"}, "private run map")
        require(mapping["schema"] == "katana-host-private-run-map-v1", "wrong private run-map schema")
        source = provenance(root, mapping["provenance"])
        bundle = fields(mapping["bundle"], {"target", "main_path", "worker_path", "main_sha256", "sidecar_sha256", "archive_sha256", "provenance"}, "actual bundle")
        require(bundle["provenance"] == source, "actual bundle source differs")
        require(input_digest(Path(bundle["main_path"])) == bundle["main_sha256"]
                and input_digest(Path(bundle["worker_path"])) == bundle["sidecar_sha256"], "actual executable bytes changed")
        output = args.output_directory.resolve()
        require(output.is_relative_to(root) and "evidence" in output.relative_to(root).parts and "tmp" not in output.relative_to(root).parts,
                "sanitized output must be public repository evidence")
        require(not output.exists(), "refusing to overwrite earlier evidence")
        require(isinstance(mapping["runs"], list) and len(mapping["runs"]) == 7, "seven actual pair runs required")
        require((args.phase == "postpublication") == (args.publication_receipt is not None),
                "postpublication requires the actual Release download receipt")
        producer_sha = digest(read(Path(__file__)))
        transcripts = [pair(root, item, source, bundle, producer_sha) for item in mapping["runs"]]
        # WHY: 全raw検査を終えてからpublicへ書く。部分検査の結果を本受入データとして残さない。
        refs = []
        for index, transcript in enumerate(transcripts, 1):
            ref = write_new(output / f"run-{index:02}.json", transcript)
            ref["path"] = (output / f"run-{index:02}.json").relative_to(root).as_posix()
            refs.append(ref)
        public_bundle = {key: bundle[key] for key in ("target", "main_sha256", "sidecar_sha256", "archive_sha256", "provenance")}
        public_bundle["schema"] = "katana-host-bundle-v1"
        bundle_ref = write_new(output / "bundle.json", public_bundle)
        bundle_ref["path"] = (output / "bundle.json").relative_to(root).as_posix()
        evidence = {"schema": "katana-host-acceptance-v1", "version": "v0.22.42", "scope": "katana-host", "policy": POLICY,
                    "approval_sha256": digest(read(root / APPROVAL)), "phase": args.phase,
                    "claim": "candidate_host_accepted_postpublication_pending" if args.phase == "prepublish" else "published_macos_host_accepted", "provenance": source,
                    "candidate": {"target": bundle["target"], "main_sha256": bundle["main_sha256"],
                                  "sidecar_sha256": bundle["sidecar_sha256"], "archive_sha256": bundle["archive_sha256"], "bundle_manifest": bundle_ref},
                    "transcripts": refs, "upstream_assessments": mapping["upstream_assessments"],
                    "other_targets": {target: "document_qa_not_run" for target in legacy().SUPPORTED_TARGETS - {bundle["target"]}},
                    "producer_sha256": producer_sha, "publication": {"status": "postpublication_pending"}}
        if args.publication_receipt is not None:
            receipt_path = args.publication_receipt.resolve()
            require(receipt_path.is_relative_to(root), "public Release receipt must be inside the repository")
            evidence["publication"] = {"status": "published_macos_host_accepted",
                                       "receipt": {"path": receipt_path.relative_to(root).as_posix(), "sha256": digest(read(receipt_path))}}
        provenance(root, source)
        require(input_digest(Path(bundle["main_path"])) == bundle["main_sha256"]
                and input_digest(Path(bundle["worker_path"])) == bundle["sidecar_sha256"], "actual executable bytes changed during producer")
        from document_host_acceptance import verify
        canonical = root / (EVIDENCE_RELATIVE if args.phase == "prepublish" else PUBLISHED_EVIDENCE_RELATIVE)
        write_new(canonical, evidence)
        verify(root, canonical, phase=args.phase)
    except (ValueError, RuntimeError, OSError, KeyError, TypeError) as error:
        print(f"ERROR: host evidence producer: {error}", file=sys.stderr)
        return 1
    print("OK: actual private raw inspected; public sanitized transcripts validated; "
          + ("postpublication pending" if args.phase == "prepublish" else "actual published Mac host acceptance recorded"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
