

from __future__ import annotations

from impacted_fixtures import unittest
from impacted_packages import PackagesCases
from impacted_screenshot import ScreenshotCases

class ImpactedPackageTests(
    PackagesCases,
    ScreenshotCases,
    unittest.TestCase,
):
    pass



if __name__ == "__main__":
    unittest.main()
