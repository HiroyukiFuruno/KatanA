#!/usr/bin/env python3
"""Regression tests for the v0.22.42 document-fidelity release binding."""

from __future__ import annotations

from fidelity_gate_fixtures import unittest
from fidelity_gate_automatic_checks import AutomaticChecksCases
from fidelity_gate_repository import RepositoryCases
from fidelity_gate_evidence_writer import EvidenceWriterCases
from fidelity_gate_tasks import TasksCases
from fidelity_gate_postrelease import PostreleaseCases
from fidelity_gate_packaged_sources import PackagedSourcesCases
from fidelity_gate_change_ownership import ChangeOwnershipCases
from fidelity_gate_preflight import PreflightCases

class DocumentFidelityReleaseGateTests(
    AutomaticChecksCases,
    RepositoryCases,
    EvidenceWriterCases,
    TasksCases,
    PostreleaseCases,
    PackagedSourcesCases,
    ChangeOwnershipCases,
    PreflightCases,
    unittest.TestCase,
):
    pass



if __name__ == "__main__":
    unittest.main()
