#!/usr/bin/env python3
"""Unit tests for the fixed localhost document-host control panel."""

from __future__ import annotations

from host_panel_fixtures import unittest
from host_panel_http import ControlPanelHttpTests
from host_panel_unit_status import ReadyRaceUnitStatus
from host_panel_readiness import WatcherReadyRaceTests
from host_panel_input import InputCases
from host_panel_watcher import WatcherCases
from host_panel_sequence import SequenceCases

class FixedInputAndFailureTests(
    InputCases,
    WatcherCases,
    SequenceCases,
    unittest.TestCase,
):
    pass



if __name__ == "__main__":
    unittest.main()
