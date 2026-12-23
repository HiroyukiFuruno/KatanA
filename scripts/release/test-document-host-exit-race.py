

from __future__ import annotations

from host_exit_fixtures import platform, unittest
from host_exit_collector import ActualCollectorExitTests
from host_exit_sampler import SamplerAndIdentityBoundaryTests
from host_exit_memory_probe import MemoryProbeCases
from host_exit_history import HistoryCases
from host_exit_first_seen import FirstSeenCases
from host_exit_retirement import RetirementCases
from host_exit_pending import PendingCases
from host_exit_refresh import RefreshCases
from host_exit_ownership import OwnershipCases

class WorkerSnapshotBoundaryTests(
    MemoryProbeCases,
    HistoryCases,
    FirstSeenCases,
    RetirementCases,
    PendingCases,
    RefreshCases,
    OwnershipCases,
    unittest.TestCase,
):
    """OS読み取り境界を制御するunit。actual OS lifecycle回帰とは区別する。"""

    pass

from host_exit_native_races import NativeRacesCases
from host_exit_native_worker import NativeWorkerCases

@unittest.skipUnless(platform.system() == "Darwin", "actual Darwin worker identity/libproc lifecycle")
class ActualWorkerSnapshotTests(
    NativeRacesCases,
    NativeWorkerCases,
    unittest.TestCase,
):
    pass



if __name__ == "__main__":
    unittest.main()
