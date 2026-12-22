import copy
from contextlib import contextmanager
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import document_host_acceptance as acceptance
from document_host_acceptance import provenance
from document_host_io import HostEvidenceError, digest, legacy, write_new
from document_host_publication import ASSETS, TARGETS, manifest_metadata, module, verify_download_receipt


def unit_sha(label):
    return digest(("SYNTHETIC-UNIT-TEST-ONLY:"+label).encode())
