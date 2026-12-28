package superapi

import (
	"encoding/json"
	"errors"
	"net/http"
	"net/http/httptest"
	"testing"
)

func TestGoCGoClientControlPlaneDataPlaneAndMCP(t *testing.T) {
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Header.Get("Authorization") != "Bearer sapi_go_test" {
			w.WriteHeader(http.StatusUnauthorized)
			_, _ = w.Write([]byte(`{"title":"Unauthorized","status":401}`))
			return
		}
		w.Header().Set("Content-Type", "application/json")
		switch {
		case r.Method == http.MethodGet && r.URL.Path == "/api/projects":
			_, _ = w.Write([]byte(`{"tier":"premium","projects":[{"id":"proj-go-1","owner_id":"u-go","name":"Go Project","created_at":1000,"seq":1,"status":"active"}]}`))
		case r.Method == http.MethodPost && r.URL.Path == "/api/projects":
			w.WriteHeader(http.StatusForbidden)
			_, _ = w.Write([]byte(`{"title":"Forbidden","status":403,"reason":"project_limit_reached","detail":"limit reached"}`))
		case r.Method == http.MethodGet && r.URL.Path == "/status":
			_, _ = w.Write([]byte(`{"ok":true,"region":"edge"}`))
		case r.Method == http.MethodPost && r.URL.Path == "/mcp":
			_, _ = w.Write([]byte(`{"jsonrpc":"2.0","id":2,"result":{"tools":[{"name":"list_routes","inputSchema":{}}]}}`))
		default:
			w.WriteHeader(http.StatusNotFound)
		}
	}))
	defer srv.Close()

	client, err := NewClient(Config{
		BaseURL: srv.URL,
		Token:   "sapi_go_test",
	})
	if err != nil {
		t.Fatalf("NewClient failed: %v", err)
	}
	defer client.Close()

	listed, err := client.ListProjects()
	if err != nil {
		t.Fatalf("ListProjects failed: %v", err)
	}
	if listed.Tier != "premium" || len(listed.Projects) != 1 || listed.Projects[0].ID != "proj-go-1" {
		t.Fatalf("unexpected projects list: %+v", listed)
	}

	flow, err := client.InvokeFlow(FlowRequest{Method: "GET", Path: "/status"})
	if err != nil {
		t.Fatalf("InvokeFlow failed: %v", err)
	}
	var payload map[string]any
	if err := json.Unmarshal(flow.BodyJSON, &payload); err != nil || payload["ok"] != true {
		t.Fatalf("unexpected flow body: %s (%v)", flow.BodyText, err)
	}

	tools, err := client.McpListTools()
	if err != nil || len(tools) != 1 || tools[0].Name != "list_routes" {
		t.Fatalf("unexpected MCP tools: %+v (%v)", tools, err)
	}

	_, err = client.CreateProject("OverLimit", "")
	var sdkErr *SDKError
	if !errors.As(err, &sdkErr) || sdkErr.Reason != "project_limit_reached" {
		t.Fatalf("expected project_limit_reached SDKError, got %v", err)
	}
}
