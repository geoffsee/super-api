import assert from "node:assert/strict";
import http from "node:http";
import test from "node:test";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const { SuperApiWasmClient } = require("../wasm-pkg/super_api_sdk_wasm.js");

test("Wasm Rust core executes control-plane, data-plane, MCP, and typed DenyReason errors", async () => {
  const server = http.createServer((req, res) => {
    const chunks = [];
    req.on("data", (c) => chunks.push(c));
    req.on("end", () => {
      const body = Buffer.concat(chunks).toString("utf8");
      assert.equal(req.headers.authorization, "Bearer sapi_ts_test");

      if (req.method === "GET" && req.url === "/api/projects") {
        res.writeHead(200, { "content-type": "application/json" });
        res.end(
          JSON.stringify({
            tier: "premium",
            projects: [
              {
                id: "proj-ts-1",
                owner_id: "u-1",
                name: "TS Project",
                created_at: 1000,
                seq: 1,
                status: "active",
              },
            ],
          }),
        );
        return;
      }

      if (req.method === "POST" && req.url === "/api/projects") {
        res.writeHead(403, { "content-type": "application/problem+json" });
        res.end(
          JSON.stringify({
            title: "Forbidden",
            status: 403,
            reason: "project_limit_reached",
            detail: "limit reached",
          }),
        );
        return;
      }

      if (req.method === "GET" && req.url === "/status?check=1") {
        res.writeHead(200, { "content-type": "application/json" });
        res.end(JSON.stringify({ ok: true }));
        return;
      }

      if (req.method === "POST" && req.url === "/mcp") {
        const rpc = JSON.parse(body);
        res.writeHead(200, { "content-type": "application/json" });
        if (rpc.method === "tools/list") {
          res.end(
            JSON.stringify({
              jsonrpc: "2.0",
              id: rpc.id,
              result: { tools: [{ name: "whoami", inputSchema: { type: "object" } }] },
            }),
          );
          return;
        }
      }

      res.writeHead(404, { "content-type": "application/json" });
      res.end(JSON.stringify({ detail: "not found" }));
    });
  });

  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  const address = server.address();
  const baseUrl = `http://127.0.0.1:${address.port}`;

  try {
    const client = new SuperApiWasmClient(
      JSON.stringify({
        base_url: baseUrl,
        token: "sapi_ts_test",
        default_headers: {},
      }),
    );

    const listed = JSON.parse(await client.listProjects());
    assert.equal(listed.tier, "premium");
    assert.equal(listed.projects[0].id, "proj-ts-1");

    const flow = JSON.parse(
      await client.invokeFlow(
        JSON.stringify({
          method: "GET",
          path: "/status",
          query: { check: "1" },
          headers: {},
          body: null,
        }),
      ),
    );
    assert.equal(flow.status, 200);
    assert.deepEqual(flow.body_json, { ok: true });

    const tools = JSON.parse(await client.mcpListTools());
    assert.equal(tools[0].name, "whoami");

    await assert.rejects(
      () => client.createProject("OverLimit"),
      (err) => {
        const parsed = JSON.parse(String(err));
        assert.equal(parsed.kind, "forbidden");
        assert.equal(parsed.reason, "project_limit_reached");
        return true;
      },
    );
  } finally {
    server.close();
  }
});
