

from __future__ import annotations

from publication_47_fixtures import unittest
from publication_47_changes import ChangesCases
from publication_47_routing import RoutingCases

class Publication47Tests(
    ChangesCases,
    RoutingCases,
    unittest.TestCase,
):
    pass

from publication_47_receipt import Publication47ReceiptTests


if __name__ == "__main__":
    unittest.main()
