from __future__ import annotations

from host_acceptance_fixtures import operation_fixture, HOST, HostEvidenceError, KDV, copy, fixture, source_state, test_sha, validate, warm_sample


class SamplingCases:
    operation_fixture = staticmethod(operation_fixture)

    def reject(self, mutation, fmt="docx"):
        value = fixture(fmt)
        mutation(value)
        with self.assertRaises((HostEvidenceError, ValueError, KeyError, IndexError)):
            validate(value, fmt)

    def test_complete_synthetic_fixture_is_a_unit_test_only(self):
        validate(fixture())

    def test_every_required_top_field_missing_is_rejected(self):
        for key in fixture():
            with self.subTest(key=key):
                self.reject(lambda item: item.pop(key))

    def test_every_case_field_missing_is_rejected(self):
        for key in fixture()["cases"][0]:
            with self.subTest(key=key):
                self.reject(lambda item: item["cases"][0].pop(key))

    def test_unknown_public_fields_reject_private_text(self):
        self.reject(lambda item: item.update(private_original_name="PRIVATE-NAME"))
        self.reject(lambda item: item["cases"][0].update(uri="file:///private/original.html"))

    def test_source_registry_lock_main_worker_and_input_each_bound(self):
        for field in ("provenance", "main_sha256", "sidecar_sha256", "input_sha256", "html_sha256", "producer_sha256"):
            with self.subTest(field=field):
                self.reject(lambda item: item.__setitem__(field, test_sha("other")))

    def test_mac_measurement_cannot_be_reused_for_linux(self):
        self.reject(lambda item: item.update(target="linux-x86_64"))

    def test_pid_start_identity_and_run_reuse_do_not_hide(self):
        self.reject(lambda item: item["samples"][3].update(pid=124))
        self.reject(lambda item: item["samples"][3].update(start_identity="457"))
        self.reject(lambda item: item.update(run_id="../private"))

    def test_nine_cycles_and_pair_aliasing_are_rejected(self):
        self.reject(lambda item: item["cases"].__delitem__(slice(-2, None)))
        self.reject(lambda item: item["cases"][2].update(adapter_instance_id=1))
        self.reject(lambda item: item["cases"][1].update(kind="html"))

    def test_nonzero_resources_independently_rejected(self):
        for group, counters in (("host", HOST), ("kdv", KDV)):
            for counter in counters:
                with self.subTest(group=group, counter=counter):
                    self.reject(lambda item: warm_sample(item)[group].__setitem__(counter, 1))
        self.reject(lambda item: warm_sample(item).update(workers=1))

    def test_all_four_memory_boundaries_accept_exact_limit(self):
        for field in ("rss_bytes", "physical_footprint_bytes"):
            item = fixture()
            baseline = item["samples"][0][field]
            warm_sample(item)[field] = baseline+196608*1024
            item["samples"][-1][field] = warm_sample(item)[field]+65536*1024
            validate(item)

    def test_cold_rss_or_physical_plus_one_byte_rejected(self):
        for field in ("rss_bytes", "physical_footprint_bytes"):
            with self.subTest(field=field):
                self.reject(lambda item: warm_sample(item).__setitem__(field, item["samples"][0][field]+196608*1024+1))

    def test_steady_rss_or_physical_plus_one_byte_rejected(self):
        for field in ("rss_bytes", "physical_footprint_bytes"):
            with self.subTest(field=field):
                self.reject(lambda item: item["samples"][-1].__setitem__(field, warm_sample(item)[field]+65536*1024+1))

    def test_missing_memory_does_not_become_zero(self):
        self.reject(lambda item: item["samples"][0].update(rss_bytes=None))
        self.reject(lambda item: item["samples"][0].update(physical_footprint_bytes=0))
        self.reject(lambda item: item["samples"][0].update(rss_bytes=True))

    def test_minimum_sample_selection_and_time_alias_rejected(self):
        self.reject(lambda item: item["cases"][0].update(selected_sample=2))
        self.reject(lambda item: item["samples"][1].update(finished_at=item["cases"][1]["open_started_at"]))
        self.reject(lambda item: item["samples"][2].update(observed_at=item["samples"][1]["observed_at"]))

    def test_raw_close_receipt_must_match_sample(self):
        self.reject(lambda item: warm_sample(item).update(receipt_sha256=test_sha("different")))

    def test_missing_worker_observation_is_not_nonuse_or_zero(self):
        self.reject(lambda item: item["samples"][2].update(children=[]))
        self.reject(lambda item: item["samples"][2]["children"][0].update(pid=item["pid"]))
        self.reject(lambda item: item["samples"][2]["children"][0].update(executable_sha256=test_sha("foreign-worker")))
        self.reject(lambda item: warm_sample(item).update(children=item["samples"][2]["children"]))
        self.reject(lambda item: item["post_exit_processes"].update(children=item["samples"][2]["children"]))
