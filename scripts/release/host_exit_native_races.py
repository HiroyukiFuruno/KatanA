from __future__ import annotations



class NativeRacesCases:
    def test_real_worker_exits_between_ps_and_identity_then_fresh_child_is_observed(self):
        self.actual_worker_exit("identity")

    def test_real_worker_exits_before_memory_read_then_fresh_memory_is_observed(self):
        self.actual_worker_exit("memory_before")

    def test_real_worker_exits_after_memory_read_then_fresh_memory_is_observed(self):
        self.actual_worker_exit("memory_after")

    def test_first_seen_real_child_exit_is_unknown_retired_not_worker_observation(self):
        self.actual_worker_exit("first_seen")

    def test_actual_unreaped_known_worker_stays_pending_until_global_absence(self):
        self.actual_worker_exit("zombie_known")

    def test_actual_same_pending_worker_final_absence_uses_four_existing_tables(self):
        self.actual_worker_exit("zombie_final")

    def test_actual_three_distinct_children_final_absence_uses_four_existing_tables(self):
        self.actual_worker_exit("distinct_final")

    def test_actual_unreaped_first_seen_child_is_not_claimed_absent_while_present(self):
        self.actual_worker_exit("zombie_unknown")

    def test_actual_unreaped_first_sample_non_esrch_memory_failure_stays_rejected(self):
        self.actual_worker_exit("zombie_identified")

    def test_actual_unreaped_first_sample_after_read_is_identified_without_prior_rss(self):
        self.actual_worker_exit("zombie_identified_after")

    def test_actual_first_sample_worker_exit_keeps_identified_evidence_without_prior_rss(self):
        self.actual_worker_exit("memory_first")
