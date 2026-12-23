

from __future__ import annotations

from cargo_target_fixtures import unittest
from cargo_target_ownership import OwnershipCases
from cargo_target_launch import LaunchCases
from cargo_target_processes import ProcessesCases
from cargo_target_locking import LockingCases

class CargoTargetInitTest(
    OwnershipCases,
    LaunchCases,
    ProcessesCases,
    LockingCases,
    unittest.TestCase,
):
    pass



if __name__ == "__main__":
    unittest.main()
