from __future__ import annotations

import hmac
import http.server
import json
from panel_inputs import PanelError


class PanelHandler(http.server.BaseHTTPRequestHandler):
    server_version = "DocumentHostPanel/1"
    sys_version = ""

    def log_message(self, _format, *args):
        return

    @property
    def panel(self):
        return self.server.panel

    def _send(self, status, content_type, body):
        encoded = body.encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(encoded)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("Content-Security-Policy", "default-src 'none'; script-src 'unsafe-inline'; connect-src 'self'; style-src 'none'; img-src 'none'; base-uri 'none'; form-action 'none'")
        self.end_headers()
        self.wfile.write(encoded)

    def _valid_host(self):
        expected = f"127.0.0.1:{self.server.server_port}"
        values = self.headers.get_all("Host", [])
        return len(values) == 1 and values[0] == expected

    def _valid_origin(self):
        values = self.headers.get_all("Origin", [])
        return len(values) == 1 and values[0] == f"http://127.0.0.1:{self.server.server_port}"

    def do_GET(self):
        if not self._valid_host():
            return self._send(400, "application/json", '{"error":"invalid_host"}')
        if self.path == "/state":
            return self._send(200, "application/json", json.dumps(self.panel.view(), separators=(",", ":")))
        if self.path != "/":
            return self._send(404, "application/json", '{"error":"not_found"}')
        page = _page(self.server.port, self.panel.csrf)
        self._send(200, "text/html; charset=utf-8", page)

    def do_POST(self):
        if not self._valid_host() or not self._valid_origin():
            return self._send(403, "application/json", '{"error":"origin_rejected"}')
        if self.path != "/action":
            return self._send(404, "application/json", '{"error":"not_found"}')
        supplied = self.headers.get("X-Panel-CSRF", "")
        if not hmac.compare_digest(supplied, self.panel.csrf):
            return self._send(403, "application/json", '{"error":"csrf_rejected"}')
        if self.headers.get("Content-Type", "").split(";", 1)[0].strip().lower() != "application/json":
            return self._send(400, "application/json", '{"error":"invalid_request"}')
        try:
            size = int(self.headers.get("Content-Length", "-1"))
            if size < 0 or size > 256:
                raise PanelError("invalid_request")
            raw = self.rfile.read(size)
            pairs = json.loads(raw, object_pairs_hook=lambda items: _unique_pairs(items))
            if not isinstance(pairs, dict) or set(pairs) != {"action"} or not isinstance(pairs["action"], str):
                raise PanelError("invalid_request")
            result = self.panel.action(pairs["action"])
            return self._send(200, "application/json", json.dumps(result, separators=(",", ":")))
        except PanelError as error:
            if str(error) == "invalid_request":
                return self._send(400, "application/json", '{"error":"invalid_request"}')
            return self._send(409, "application/json", json.dumps({"error": str(error)}))
        except (ValueError, UnicodeError, json.JSONDecodeError):
            return self._send(400, "application/json", '{"error":"invalid_request"}')


def _unique_pairs(items):
    result = {}
    for key, value in items:
        if key in result:
            raise ValueError("duplicate JSON key")
        result[key] = value
    return result


def _page(port, csrf):
    actions = "cold open operation-before operation-after close quit-start status".split()
    buttons = "".join(f'<button type="button" data-action="{action}">{action}</button>' for action in actions)
    return ("<!doctype html><meta charset=utf-8><title>Document host QA</title>"
            "<main><h1>Document host QA</h1><output id=state role=status aria-live=polite>loading</output>"
            "<output id=error role=alert></output><nav>" + buttons +
            "</nav><script>const token=" + json.dumps(csrf) + ";"
            "const fields=['cycle','kind','state','operation','actual_watcher_ready','watcher_id'];"
            "const allowed={cold:['cold'],open:['open'],native_open:['operation-before','close','status'],"
            "operation_before:['operation-before'],operation_after:['operation-after'],close:['close'],"
            "native_close:['status'],finished:['open','quit-start'],quit_start:['quit-start'],done:[],failed:[]};"
            "async function refresh(){const r=await fetch('/state',{cache:'no-store'});const d=await r.json();"
            "const out=document.querySelector('#state');out.textContent=fields.map(k=>k+': '+d[k]).join(' | ');"
            "out.dataset.cycle=d.cycle;out.dataset.kind=d.kind;out.dataset.state=d.state;"
            "out.dataset.operation=d.operation||'';"
            "out.dataset.actualWatcherReady=d.actual_watcher_ready;out.dataset.watcherId=d.watcher_id||'';"
            "const phase=d.state.split('/')[0];for(const b of document.querySelectorAll('button'))"
            "b.disabled=!(allowed[phase]||[]).includes(b.dataset.action)||"
            "(phase==='native_open'&&b.dataset.action==='operation-before'&&"
            "!((d.kind==='html'&&(d.cycle===1||d.cycle===2))||(d.kind==='office'&&d.cycle===1)))||"
            "(phase==='finished'&&b.dataset.action==='quit-start'&&"
            "!(d.cycle===10&&d.kind==='office'))||"
            "(phase==='finished'&&b.dataset.action==='open'&&"
            "d.cycle===10&&d.kind==='office');}"
            "document.querySelectorAll('button').forEach(b=>b.onclick=async()=>{b.disabled=true;"
            "try{const response=await fetch('/action',{method:'POST',headers:{'Content-Type':'application/json','X-Panel-CSRF':token},"
            "body:JSON.stringify({action:b.dataset.action})});await refresh();"
            "document.querySelector('#error').textContent=response.ok?'':'request_failed';}"
            "catch{document.querySelector('#error').textContent='request_failed';}});"
            "refresh();</script></main>")
