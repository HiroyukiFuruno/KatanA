from __future__ import annotations

import importlib.util
import json
import math
import os
import subprocess
import tempfile
import unittest
import zlib
from unittest import mock
from pathlib import Path


SCRIPT = Path(__file__).with_name("check-document-fidelity-acceptance-evidence.py")
HELPER_SPEC = importlib.util.spec_from_file_location("document_fidelity_test_artifacts", SCRIPT.with_name("document_fidelity_test_artifacts.py"))
assert HELPER_SPEC is not None and HELPER_SPEC.loader is not None
HELPER = importlib.util.module_from_spec(HELPER_SPEC)
HELPER_SPEC.loader.exec_module(HELPER)
bind_render_artifacts = HELPER.bind_render_artifacts
png_bytes = HELPER.png_bytes
SPEC = importlib.util.spec_from_file_location("document_acceptance_evidence", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)
