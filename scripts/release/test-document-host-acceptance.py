#!/usr/bin/env python3
"""合成UT fixture専用。ここで生成した値を実host受入へ使用しない。"""

from __future__ import annotations

from host_acceptance_fixtures import unittest
from host_acceptance_heartbeat import HeartbeatReaderBoundaryTests
from host_acceptance_sampling import SamplingCases
from host_acceptance_operation import OperationCases

class HostTranscriptBoundaryTests(
    SamplingCases,
    OperationCases,
    unittest.TestCase,
):
    pass

from host_acceptance_producer_reload import HostProducerReloadBoundaryTests


if __name__ == "__main__":
    unittest.main()
