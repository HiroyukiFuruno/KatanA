

from __future__ import annotations

from host_controller_fixtures import unittest
from host_controller_git_sources import GitSourcesCases
from host_controller_heartbeat import HeartbeatCases

class HostControllerTests(
    GitSourcesCases,
    HeartbeatCases,
    unittest.TestCase,
):
    pass



if __name__ == "__main__":
    unittest.main()
