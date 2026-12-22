

from __future__ import annotations

from volume_lifecycle_fixtures import unittest
from volume_lifecycle_environment import EnvironmentCases
from volume_lifecycle_cache import CacheCases
from volume_lifecycle_ui import UiCases

class RealDockerVolumeLifecycleTests(
    EnvironmentCases,
    CacheCases,
    UiCases,
    unittest.TestCase,
):
    pass



if __name__ == "__main__":
    unittest.main()
