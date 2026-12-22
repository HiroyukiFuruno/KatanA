#!/usr/bin/env python3
"""型/metadataの合成UT専用。実配布受入データや実Release成功には使用しない。"""

from __future__ import annotations

from provenance_fixtures import unittest
from provenance_approval import PublishedApprovalBindingTests
from provenance_checkout import CheckoutSourceBytesTests
from provenance_source_commit import ActualSourceCommitBoundaryTests
from provenance_publication_metadata import PublicationMetadataBoundaryTests


if __name__ == "__main__":
    unittest.main()
