from __future__ import annotations

import contextlib
import io
import importlib.util
import json
import os
import re
import subprocess
import tempfile
import unittest
from unittest import mock
from pathlib import Path

SCRIPT = Path(__file__).with_name("check-document-fidelity-release-gate.py")
HELPER_SPEC = importlib.util.spec_from_file_location("document_fidelity_test_artifacts", SCRIPT.with_name("document_fidelity_test_artifacts.py"))
assert HELPER_SPEC is not None and HELPER_SPEC.loader is not None
HELPER = importlib.util.module_from_spec(HELPER_SPEC)
HELPER_SPEC.loader.exec_module(HELPER)
bind_render_artifacts = HELPER.bind_render_artifacts
SPEC = importlib.util.spec_from_file_location("document_fidelity_gate", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)
EVIDENCE_SCRIPT = SCRIPT.with_name("check-document-fidelity-acceptance-evidence.py")
EVIDENCE_SPEC = importlib.util.spec_from_file_location("document_acceptance_evidence", EVIDENCE_SCRIPT)
assert EVIDENCE_SPEC is not None and EVIDENCE_SPEC.loader is not None
EVIDENCE = importlib.util.module_from_spec(EVIDENCE_SPEC)
EVIDENCE_SPEC.loader.exec_module(EVIDENCE)
