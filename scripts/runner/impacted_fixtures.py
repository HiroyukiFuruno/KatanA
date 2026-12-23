import unittest
import subprocess
from unittest import mock

import impacted


WORKSPACE_PACKAGES = [
    {"name": "katana-core", "dependencies": []},
    {"name": "katana-platform", "dependencies": [{"name": "katana-core"}]},
    {
        "name": "katana-ui",
        "dependencies": [{"name": "katana-core"}, {"name": "katana-platform"}],
    },
    {"name": "katana-linter", "dependencies": []},
]
ALL_PACKAGES = {package["name"] for package in WORKSPACE_PACKAGES}
