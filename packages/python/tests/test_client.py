import json
import threading
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

from super_api_sdk import FfiSdkError, SuperApiClient


class _StubHandler(BaseHTTPRequestHandler):
    def log_message(self, format, *args):  # noqa: A002
        return

    def do_GET(self):  # noqa: N802
        if self.headers.get("Authorization") != "Bearer sapi_py_test":
            self._send_json(401, {"title": "Unauthorized", "status": 401})
            return
        if self.path == "/api/projects":
            self._send_json(
                200,
                {
                    "tier": "ultra",
                    "projects": [
                        {
                            "id": "proj-py-1",
                            "owner_id": "u-py",
                            "name": "Python Project",
                            "created_at": 1000,
                            "seq": 1,
                            "status": "active",
                        }
                    ],
                },
            )
            return
        if self.path == "/status?env=prod":
            self._send_json(200, {"healthy": True})
            return
        self._send_json(404, {"detail": "not found"})

    def do_POST(self):  # noqa: N802
        length = int(self.headers.get("Content-Length", "0"))
        body = self.rfile.read(length).decode("utf-8")
        if self.path == "/api/projects":
            self._send_json(
                403,
                {
                    "title": "Forbidden",
                    "status": 403,
                    "reason": "project_limit_reached",
                    "detail": "project limit reached",
                },
            )
            return
        if self.path == "/mcp":
            rpc = json.loads(body)
            if rpc["method"] == "tools/list":
                self._send_json(
                    200,
                    {
                        "jsonrpc": "2.0",
                        "id": rpc["id"],
                        "result": {"tools": [{"name": "get_status", "inputSchema": {}}]},
                    },
                )
                return
        self._send_json(404, {"detail": "not found"})

    def _send_json(self, status: int, payload: dict):
        encoded = json.dumps(payload).encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(encoded)))
        self.end_headers()
        self.wfile.write(encoded)


class TestPythonUniFfiSdk(unittest.TestCase):
    def test_control_plane_data_plane_mcp_and_forbidden_error(self):
        server = ThreadingHTTPServer(("127.0.0.1", 0), _StubHandler)
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            base_url = f"http://127.0.0.1:{server.server_port}"
            client = SuperApiClient(base_url, token="sapi_py_test")

            listed = client.list_projects()
            self.assertEqual(listed.tier, "ultra")
            self.assertEqual(listed.projects[0].id, "proj-py-1")

            flow = client.invoke_flow("GET", "/status", query={"env": "prod"})
            self.assertEqual(flow.status, 200)
            self.assertEqual(json.loads(flow.body_json), {"healthy": True})

            tools = client.mcp_list_tools()
            self.assertEqual(tools[0].name, "get_status")

            with self.assertRaises(FfiSdkError.Forbidden) as ctx:
                client.create_project("OverLimit")
            self.assertEqual(ctx.exception.reason, "project_limit_reached")
        finally:
            server.shutdown()
            server.server_close()


if __name__ == "__main__":
    unittest.main()
