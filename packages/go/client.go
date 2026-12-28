package superapi

/*
#cgo CFLAGS: -I${SRCDIR}/include
#cgo LDFLAGS: -lsuper_api_sdk_ffi
#include <stdlib.h>
#include "super_api_sdk.h"
*/
import "C"

import (
	"encoding/json"
	"fmt"
	"runtime"
	"sync"
	"unsafe"
)

// Config configures a super-api SDK client backed by the shared Rust core.
type Config struct {
	BaseURL        string            `json:"base_url"`
	Token          string            `json:"token,omitempty"`
	McpPath        string            `json:"mcp_path,omitempty"`
	TimeoutMs      uint64            `json:"timeout_ms,omitempty"`
	DefaultHeaders map[string]string `json:"default_headers,omitempty"`
}

// SDKError represents a typed error returned by the Rust core.
type SDKError struct {
	Kind    string `json:"kind"`
	Message string `json:"message"`
	Reason  string `json:"reason,omitempty"`
	Status  uint16 `json:"status,omitempty"`
	Code    int64  `json:"code,omitempty"`
}

func (e *SDKError) Error() string {
	if e.Reason != "" {
		return fmt.Sprintf("%s (%s): %s", e.Kind, e.Reason, e.Message)
	}
	return fmt.Sprintf("%s: %s", e.Kind, e.Message)
}

type Project struct {
	ID        string `json:"id"`
	OwnerID   string `json:"owner_id"`
	Name      string `json:"name"`
	CreatedAt int64  `json:"created_at"`
	Seq       uint64 `json:"seq"`
	Status    string `json:"status"`
}

type ProjectsList struct {
	Tier     string    `json:"tier"`
	Projects []Project `json:"projects"`
}

type ProjectAPI struct {
	ID          string `json:"id"`
	ProjectID   string `json:"project_id"`
	Name        string `json:"name"`
	Method      string `json:"method"`
	Path        string `json:"path"`
	UpstreamURL string `json:"upstream_url"`
	CreatedAt   int64  `json:"created_at"`
	Seq         uint64 `json:"seq"`
}

type Membership struct {
	ProjectID string `json:"project_id"`
	UserID    string `json:"user_id"`
	Role      string `json:"role"`
	CreatedAt int64  `json:"created_at"`
	Seq       uint64 `json:"seq"`
	Status    string `json:"status"`
}

type InviteSummary struct {
	ID        string `json:"id"`
	ProjectID string `json:"project_id"`
	Email     string `json:"email"`
	InvitedBy string `json:"invited_by"`
	Status    string `json:"status"`
	CreatedAt int64  `json:"created_at"`
	ExpiresAt int64  `json:"expires_at"`
}

type CreatedInvite struct {
	Invite InviteSummary `json:"invite"`
	Token  string        `json:"token"`
}

type FlowRequest struct {
	Method  string            `json:"method"`
	Path    string            `json:"path"`
	Query   map[string]string `json:"query,omitempty"`
	Headers map[string]string `json:"headers,omitempty"`
	Body    any               `json:"body,omitempty"`
}

type FlowResponse struct {
	Status   uint16            `json:"status"`
	Headers  map[string]string `json:"headers"`
	BodyText string            `json:"body_text"`
	BodyJSON json.RawMessage   `json:"body_json,omitempty"`
}

type McpTool struct {
	Name        string          `json:"name"`
	Description string          `json:"description,omitempty"`
	InputSchema json.RawMessage `json:"inputSchema,omitempty"`
}

type McpToolCallResult struct {
	Content           []json.RawMessage `json:"content"`
	IsError           bool              `json:"isError"`
	StructuredContent json.RawMessage   `json:"structuredContent,omitempty"`
}

// Client wraps a compiled Rust super-api-sdk client handle over CGo.
type Client struct {
	mu     sync.Mutex
	handle *C.SuperApiCClient
}

type ffiEnvelope struct {
	Ok    bool            `json:"ok"`
	Data  json.RawMessage `json:"data,omitempty"`
	Error *SDKError       `json:"error,omitempty"`
}

// NewClient constructs a Client backed by libsuper_api_sdk_ffi.
func NewClient(cfg Config) (*Client, error) {
	encoded, err := json.Marshal(cfg)
	if err != nil {
		return nil, err
	}
	cCfg := C.CString(string(encoded))
	defer C.free(unsafe.Pointer(cCfg))

	var cErr *C.char
	handle := C.super_api_client_new(cCfg, &cErr)
	if handle == nil {
		if cErr != nil {
			defer C.super_api_string_free(cErr)
			var env ffiEnvelope
			if jsonErr := json.Unmarshal([]byte(C.GoString(cErr)), &env); jsonErr == nil && env.Error != nil {
				return nil, env.Error
			}
		}
		return nil, &SDKError{Kind: "invalid_config", Message: "failed to construct super-api client"}
	}

	c := &Client{handle: handle}
	runtime.SetFinalizer(c, (*Client).Close)
	return c, nil
}

// Close releases the underlying Rust client handle.
func (c *Client) Close() {
	c.mu.Lock()
	defer c.mu.Unlock()
	if c.handle != nil {
		C.super_api_client_free(c.handle)
		c.handle = nil
	}
}

func (c *Client) dispatch(cmd map[string]any, out any) error {
	c.mu.Lock()
	defer c.mu.Unlock()
	if c.handle == nil {
		return &SDKError{Kind: "invalid_config", Message: "client is closed"}
	}
	encoded, err := json.Marshal(cmd)
	if err != nil {
		return err
	}
	cCmd := C.CString(string(encoded))
	defer C.free(unsafe.Pointer(cCmd))

	cResp := C.super_api_dispatch_json(c.handle, cCmd)
	if cResp == nil {
		return &SDKError{Kind: "transport", Message: "null FFI response"}
	}
	defer C.super_api_string_free(cResp)

	var env ffiEnvelope
	if err := json.Unmarshal([]byte(C.GoString(cResp)), &env); err != nil {
		return err
	}
	if !env.Ok {
		if env.Error != nil {
			return env.Error
		}
		return &SDKError{Kind: "api_error", Message: "unknown FFI error"}
	}
	if out != nil {
		return json.Unmarshal(env.Data, out)
	}
	return nil
}

func (c *Client) ListProjects() (*ProjectsList, error) {
	var out ProjectsList
	if err := c.dispatch(map[string]any{"op": "list_projects"}, &out); err != nil {
		return nil, err
	}
	return &out, nil
}

func (c *Client) CreateProject(name string, id string) (*Project, error) {
	cmd := map[string]any{"op": "create_project", "name": name}
	if id != "" {
		cmd["id"] = id
	}
	var out Project
	if err := c.dispatch(cmd, &out); err != nil {
		return nil, err
	}
	return &out, nil
}

func (c *Client) GetProject(projectID string) (*Project, error) {
	var out Project
	if err := c.dispatch(map[string]any{"op": "get_project", "project_id": projectID}, &out); err != nil {
		return nil, err
	}
	return &out, nil
}

func (c *Client) ListProjectAPIs(projectID string) ([]ProjectAPI, error) {
	var out []ProjectAPI
	if err := c.dispatch(map[string]any{"op": "list_project_apis", "project_id": projectID}, &out); err != nil {
		return nil, err
	}
	return out, nil
}

func (c *Client) CreateInvite(projectID, email string) (*CreatedInvite, error) {
	var out CreatedInvite
	if err := c.dispatch(map[string]any{"op": "create_invite", "project_id": projectID, "email": email}, &out); err != nil {
		return nil, err
	}
	return &out, nil
}

func (c *Client) AcceptInvite(token string) (*Membership, error) {
	var out Membership
	if err := c.dispatch(map[string]any{"op": "accept_invite", "token": token}, &out); err != nil {
		return nil, err
	}
	return &out, nil
}

func (c *Client) DeclineInvite(token string) (*InviteSummary, error) {
	var out InviteSummary
	if err := c.dispatch(map[string]any{"op": "decline_invite", "token": token}, &out); err != nil {
		return nil, err
	}
	return &out, nil
}

func (c *Client) InvokeFlow(req FlowRequest) (*FlowResponse, error) {
	var out FlowResponse
	cmd := map[string]any{
		"op":      "invoke_flow",
		"method":  req.Method,
		"path":    req.Path,
		"query":   req.Query,
		"headers": req.Headers,
		"body":    req.Body,
	}
	if err := c.dispatch(cmd, &out); err != nil {
		return nil, err
	}
	return &out, nil
}

func (c *Client) McpListTools() ([]McpTool, error) {
	var out []McpTool
	if err := c.dispatch(map[string]any{"op": "mcp_list_tools"}, &out); err != nil {
		return nil, err
	}
	return out, nil
}

func (c *Client) McpCallTool(toolName string, args map[string]any) (*McpToolCallResult, error) {
	var out McpToolCallResult
	if err := c.dispatch(map[string]any{"op": "mcp_call_tool", "tool_name": toolName, "arguments": args}, &out); err != nil {
		return nil, err
	}
	return &out, nil
}
