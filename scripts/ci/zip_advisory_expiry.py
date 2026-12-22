from __future__ import annotations

from zip_advisory_fixtures import MODULE, direct_workspace_zip_metadata, dt, metadata, tomllib, zip_policy


class ExpiryCases:
    def test_expiry_boundary_is_closed(self):
        self.assertFalse(MODULE.policy_expired(dt.date(2026, 11, 6)))
        self.assertTrue(MODULE.policy_expired(dt.date(2026, 11, 7)))

    def test_overlay_contains_exact_four_ids(self):
        result = MODULE.overlay_config("[advisories]\nignore = [\n]\n")
        entries = tomllib.loads(result)["advisories"]["ignore"]
        self.assertEqual([entry["id"] for entry in entries], [
            "RUSTSEC-2026-0367", "RUSTSEC-2026-0368", "RUSTSEC-2026-0369",
            "RUSTSEC-2026-0429",
        ])
        self.assertNotIn("allow =", result)

    def test_0429_has_its_own_evidence_and_preserves_legacy_reasons(self):
        result = MODULE.overlay_config("[advisories]\nignore = [\n]\n")
        reasons = {entry["id"]: entry["reason"]
                   for entry in tomllib.loads(result)["advisories"]["ignore"]}
        for advisory in ("RUSTSEC-2026-0367", "RUSTSEC-2026-0368", "RUSTSEC-2026-0369"):
            self.assertEqual(reasons[advisory], zip_policy.REASON)
        reason = reasons["RUSTSEC-2026-0429"]
        self.assertNotEqual(reason, zip_policy.REASON)
        self.assertIn("zip-0429-risk-assessment-2026-11-03.ja.md", reason)
        self.assertIn("not proof of whole-program safety", reason)
        self.assertIn("0.6.6 RustSec/GHSA range discrepancy", reason)
        self.assertIn("2.6.1 / 8.6.0 remain", reason)
        self.assertIn("expires 2026-11-07 UTC", reason)
        self.assertEqual(zip_policy.EXPIRES_ON, dt.date(2026, 11, 7))

    def test_wrong_advisory_id_is_rejected(self):
        approved = ("RUSTSEC-2026-0367", "RUSTSEC-2026-0368", "RUSTSEC-2026-0369",
                    "RUSTSEC-2026-0429")
        MODULE.validate_policy_ids(approved)
        for ids in (("RUSTSEC-2026-0001",), approved + ("RUSTSEC-2026-0430",),
                    approved[:-1], approved[:-1] + ("RUSTSEC-2026-0430",)):
            with self.subTest(ids=ids):
                with self.assertRaises(ValueError):
                    MODULE.validate_policy_ids(ids)

    def test_new_zip_version_is_rejected(self):
        for version, parent, parent_version in (
            ("0.6.7", "ironcalc", "0.8.3"),
            ("2.6.2", "umya-spreadsheet", "2.3.3"),
            ("8.6.1", "docx-rs", "0.4.22"),
        ):
            with self.subTest(version=version):
                with self.assertRaises(ValueError):
                    MODULE.validate_metadata(metadata(version, parent, parent_version))

    def test_exact_current_direct_zip_edge_is_accepted(self):
        for fixture in (
            direct_workspace_zip_metadata(zip_version="9.0.5", parent_version="0.22.42"),
            direct_workspace_zip_metadata(zip_version="9.1.2", parent_version="0.22.42"),
            direct_workspace_zip_metadata(zip_version="9.1.3", parent_version="0.22.43"),
            direct_workspace_zip_metadata(zip_version="9.1.3", parent_version="0.22.44"),
            direct_workspace_zip_metadata(zip_version="9.1.3", parent_version="0.22.45"),
            direct_workspace_zip_metadata(zip_version="9.2.0", parent_version="0.22.45"),
            direct_workspace_zip_metadata(zip_version="9.2.0", parent_version="0.22.46"),
            direct_workspace_zip_metadata(zip_version="9.2.1", parent_version="0.22.47"),
            direct_workspace_zip_metadata(zip_version="9.2.2", parent_version="0.22.47"),
        ):
            with self.subTest(packages=fixture["packages"]):
                MODULE.validate_metadata(fixture)

    def test_unapproved_direct_zip_version_or_parent_is_rejected(self):
        for fixture in (
            direct_workspace_zip_metadata(zip_version="9.1.3", parent_version="0.22.42"),
            direct_workspace_zip_metadata(zip_version="9.1.4", parent_version="0.22.43"),
            direct_workspace_zip_metadata(zip_version="9.1.4", parent_version="0.22.44"),
            direct_workspace_zip_metadata(zip_version="9.1.3", parent_version="0.22.46"),
            direct_workspace_zip_metadata(zip_version="9.2.0", parent_version="0.22.44"),
            direct_workspace_zip_metadata(zip_version="9.2.0", parent_version="0.22.47"),
            direct_workspace_zip_metadata(zip_version="9.2.1", parent_version="0.22.46"),
            direct_workspace_zip_metadata(zip_version="9.2.3", parent_version="0.22.47"),
            direct_workspace_zip_metadata(zip_version="9.2.2", parent_version="0.22.46"),
            direct_workspace_zip_metadata(zip_version="9.2.2", parent="other-root", parent_version="0.22.47"),
            direct_workspace_zip_metadata(zip_version="9.2.1", parent_version="0.22.48"),
            direct_workspace_zip_metadata(
                zip_version="9.1.3", parent="other-root", parent_version="0.22.43"
            ),
            direct_workspace_zip_metadata(
                zip_version="9.2.0", parent="other-root", parent_version="0.22.45"
            ),
        ):
            with self.subTest(packages=fixture["packages"]):
                with self.assertRaises(ValueError):
                    MODULE.validate_metadata(fixture)
