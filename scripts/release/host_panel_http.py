from __future__ import annotations

from host_panel_fixtures import FakePanel, http, json, panel_module, threading, unittest


class ControlPanelHttpTests(unittest.TestCase):
    def setUp(self):
        self.panel = FakePanel()
        self.server = panel_module.create_server(self.panel)
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()

    def tearDown(self):
        self.server.shutdown()
        self.server.server_close()
        self.thread.join(timeout=2)

    def request(self, method, path, body=None, headers=None):
        connection = http.client.HTTPConnection("127.0.0.1", self.server.server_port, timeout=3)
        connection.request(method, path, body=body, headers=headers or {})
        response = connection.getresponse()
        result = response.status, response.getheader("Content-Type"), response.read().decode()
        connection.close()
        return result

    def post_headers(self, origin=None, csrf=None):
        return {"Origin": origin or f"http://127.0.0.1:{self.server.server_port}",
                "Host": f"127.0.0.1:{self.server.server_port}",
                "Content-Type": "application/json", "X-Panel-CSRF": csrf or self.panel.csrf}

    def test_state_response_contains_only_allowed_fields(self):
        status, content_type, body = self.request("GET", "/state")
        self.assertEqual(status, 200)
        self.assertEqual(content_type, "application/json")
        self.assertEqual(set(json.loads(body)), {"id", "cycle", "kind", "state",
                                                 "operation", "actual_watcher_ready", "watcher_id"})
        self.assertNotIn("path", body)
        self.assertNotIn("filename", body)

    def test_html_is_fixed_and_has_no_private_input_controls_or_external_urls(self):
        status, _, body = self.request("GET", "/")
        self.assertEqual(status, 200)
        self.assertIn('data-action="cold"', body)
        self.assertIn('data-action="operation-before"', body)
        self.assertIn("role=status", body)
        self.assertIn("out.dataset.actualWatcherReady", body)
        self.assertIn("out.dataset.watcherId", body)
        self.assertIn("out.dataset.operation", body)
        self.assertNotIn("type=\"file\"", body)
        self.assertNotIn("http://", body.replace(f"http://127.0.0.1:{self.server.server_port}", ""))
        self.assertNotIn("/Users/", body)
        self.assertIn("role=alert", body)
        self.assertIn("response.ok?'':'request_failed'", body)
        self.assertIn("catch{document.querySelector('#error').textContent='request_failed';}", body)
        self.assertNotIn("response.text()", body)

    def test_foreign_host_is_rejected(self):
        status, _, _ = self.request("GET", "/state", headers={"Host": "foreign.example"})
        self.assertEqual(status, 400)

    def test_foreign_origin_is_rejected(self):
        status, _, _ = self.request("POST", "/action", body='{"action":"cold"}',
                                    headers=self.post_headers(origin="http://foreign.example"))
        self.assertEqual(status, 403)
        self.assertEqual(self.panel.actions, [])

    def test_invalid_csrf_is_rejected(self):
        status, _, _ = self.request("POST", "/action", body='{"action":"cold"}',
                                    headers=self.post_headers(csrf="wrong"))
        self.assertEqual(status, 403)
        self.assertEqual(self.panel.actions, [])

    def test_action_body_rejects_arbitrary_fields_and_duplicate_keys(self):
        extra, _, _ = self.request("POST", "/action", body='{"action":"cold","path":"/private"}',
                                   headers=self.post_headers())
        duplicate, _, _ = self.request("POST", "/action", body='{"action":"cold","action":"open"}',
                                       headers=self.post_headers())
        self.assertEqual(extra, 400)
        self.assertEqual(duplicate, 400)
        self.assertEqual(self.panel.actions, [])

    def test_arbitrary_action_name_is_rejected(self):
        status, _, body = self.request("POST", "/action", body='{"action":"run-code"}',
                                       headers=self.post_headers())
        self.assertEqual(status, 409)
        self.assertEqual(json.loads(body), {"error": "invalid_action"})

    def test_query_and_non_action_routes_are_rejected(self):
        status, _, _ = self.request("POST", "/action?path=/tmp", body='{"action":"cold"}',
                                    headers=self.post_headers())
        self.assertEqual(status, 404)
