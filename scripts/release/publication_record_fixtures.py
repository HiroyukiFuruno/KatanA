"""v45記録経路の実Git・公開API契約回帰。fixtureは実公開の証跡ではない。"""

import copy
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

from document_host_io import HostEvidenceError
import future_publication_records as records
from generated_asset_identity import file_digest
from generated_identity_fixtures import bundle, git, repository
from published_git_source import git_source_identity

ROOT = Path(__file__).resolve().parents[2]
