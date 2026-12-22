"""P/C境界を隔離した実Git repositoryで検査する。公開native証跡ではない。"""

import ast
import copy
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import document_host_controller as controller
from postpublication_controller_scope import verify_controller_scope
from document_host_acceptance import provenance
from document_host_io import HostEvidenceError
from generated_asset_identity import module
from generated_identity_fixtures import repository
from published_git_source import git_source_identity

HERE = Path(__file__).parent
