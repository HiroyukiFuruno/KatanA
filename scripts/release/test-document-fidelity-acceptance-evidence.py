#!/usr/bin/env python3
"""Regression tests for the v0.22.42 acceptance evidence checker."""

from __future__ import annotations

from acceptance_fixtures import unittest
from acceptance_source_tree import SourceTreeCases
from acceptance_evidence_builder import EvidenceBuilderCases
from acceptance_artifact_bindings import ArtifactBindingsCases
from acceptance_identity import IdentityCases
from acceptance_comparison_contracts import ComparisonContractsCases
from acceptance_rendered_bytes import RenderedBytesCases
from acceptance_office_formats import OfficeFormatsCases
from acceptance_packaged_office import PackagedOfficeCases
from acceptance_resource_cycles import ResourceCyclesCases
from acceptance_metric_isolation import MetricIsolationCases
from acceptance_host_policy import HostPolicyCases

class AcceptanceEvidenceTests(
    SourceTreeCases,
    EvidenceBuilderCases,
    ArtifactBindingsCases,
    IdentityCases,
    ComparisonContractsCases,
    RenderedBytesCases,
    OfficeFormatsCases,
    PackagedOfficeCases,
    ResourceCyclesCases,
    MetricIsolationCases,
    HostPolicyCases,
    unittest.TestCase,
):
    pass



if __name__ == "__main__":
    unittest.main()
