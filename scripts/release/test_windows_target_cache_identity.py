from __future__ import annotations

from target_cache_fixtures import unittest
from target_cache_keys import KeysCases
from target_cache_probes import ProbesCases

class WindowsTargetCacheIdentityTests(
    KeysCases,
    ProbesCases,
    unittest.TestCase,
):
    pass


if __name__ == "__main__":
    unittest.main()
