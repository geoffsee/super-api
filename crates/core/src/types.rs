//! Shared domain, control-plane, data-plane, and MCP request/response types.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Configuration for connecting to a `super-api` gateway deployment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientConfig {
    /// Base origin of the `super-api` deployment (for example, `"https://console.super-api.cloud"`).
    pub base_url: String,
    /// Optional Bearer credential (`sapi_...` personal access token or OAuth 2.1 access token).
    #[serde(default)]
    pub token: Option<String>,
    /// Optional override for the MCP endpoint path (defaults to `"/mcp"`).
    #[serde(default)]
    pub mcp_path: Option<String>,
    /// Optional request timeout in milliseconds (defaults to `30_000`).
    #[serde(default)]
    pub timeout_ms: Option<u64>,
    /// Optional additional headers sent on every request.
    #[serde(default)]
    pub default_headers: BTreeMap<String, String>,
}

impl ClientConfig {
    /// Creates a [`ClientConfig`] targeting `base_url`.
    #[must_use]
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            token: None,
            mcp_path: None,
            timeout_ms: None,
            default_headers: BTreeMap::new(),
        }
    }

    /// Attaches a Bearer token (`sapi_...` PAT or OAuth 2.1 access token).
    #[must_use]
    pub fn with_token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }

    /// Overrides the MCP Streamable HTTP endpoint path (defaults to `"/mcp"`).
    #[must_use]
    pub fn with_mcp_path(mut self, path: impl Into<String>) -> Self {
        self.mcp_path = Some(path.into());
        self
    }

    /// Sets the HTTP timeout in milliseconds.
    #[must_use]
    pub const fn with_timeout_ms(mut self, timeout_ms: u64) -> Self {
        self.timeout_ms = Some(timeout_ms);
        self
    }

    /// Appends a default header sent on every outgoing request.
    #[must_use]
    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.default_headers.insert(name.into(), value.into());
        self
    }
}

/// Subscription tier returned by `GET /api/projects`.
#[derive(
    Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    #[default]
    Free,
    Premium,
    Ultra,
}

/// Lifecycle accessibility state of a [`Project`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    #[default]
    Active,
    RevokedByDowngrade,
}

/// Project record returned by `/api/projects*`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub owner_id: String,
    pub name: String,
    pub created_at: i64,
    #[serde(default)]
    pub seq: u64,
    #[serde(default)]
    pub status: ProjectStatus,
}

/// Response payload of `GET /api/projects`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectsList {
    pub tier: Tier,
    pub projects: Vec<Project>,
}

/// API resource owned by a [`Project`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectApi {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub method: String,
    pub path: String,
    pub upstream_url: String,
    pub created_at: i64,
    #[serde(default)]
    pub seq: u64,
}

/// Minimal project role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Owner,
    Member,
}

/// Lifecycle status of a [`Membership`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MembershipStatus {
    #[default]
    Active,
    RevokedByDowngrade,
    RevokedByOwner,
}

/// Project membership record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Membership {
    pub project_id: String,
    pub user_id: String,
    pub role: Role,
    pub created_at: i64,
    #[serde(default)]
    pub seq: u64,
    #[serde(default)]
    pub status: MembershipStatus,
}

/// Invite lifecycle status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InviteStatus {
    Pending,
    Accepted,
    Declined,
    Revoked,
    Expired,
}

/// Sanitized invite metadata (never exposes `token_hash`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteSummary {
    pub id: String,
    pub project_id: String,
    pub email: String,
    pub invited_by: String,
    pub status: InviteStatus,
    pub created_at: i64,
    pub expires_at: i64,
}

/// Response returned once by `POST /api/projects/{project_id}/invites`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatedInvite {
    pub invite: InviteSummary,
    /// One-time plaintext invite token to deliver to the recipient.
    pub token: String,
}

/// Input for `POST /api/projects`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateProjectRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub name: String,
}

/// Input for `POST /api/projects/{project_id}/apis`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateProjectApiRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub name: String,
    pub method: String,
    pub path: String,
    pub upstream_url: String,
}

/// Input for `POST /api/projects/{project_id}/invites`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateInviteRequest {
    pub email: String,
}

/// Input for `POST /api/invites/accept` and `POST /api/invites/decline`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InviteTokenRequest {
    pub token: String,
}

/// Generic data-plane request targeting any gateway flow (for example, `GET /status`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FlowRequest {
    pub method: String,
    pub path: String,
    #[serde(default)]
    pub query: BTreeMap<String, String>,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default)]
    pub body: Option<Value>,
}

impl FlowRequest {
    /// Creates a [`FlowRequest`] for `method` and `path`.
    #[must_use]
    pub fn new(method: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            method: method.into(),
            path: path.into(),
            query: BTreeMap::new(),
            headers: BTreeMap::new(),
            body: None,
        }
    }

    /// Adds a query parameter.
    #[must_use]
    pub fn with_query(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.query.insert(key.into(), value.into());
        self
    }

    /// Adds a request header.
    #[must_use]
    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.insert(name.into(), value.into());
        self
    }

    /// Attaches a JSON request body.
    #[must_use]
    pub fn with_json_body(mut self, body: Value) -> Self {
        self.body = Some(body);
        self
    }
}

/// Response returned from invoking a data-plane gateway flow.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FlowResponse {
    pub status: u16,
    pub headers: BTreeMap<String, String>,
    /// UTF-8 body string (empty for 204/HEAD responses).
    pub body_text: String,
    /// Parsed JSON body when the payload is valid JSON.
    #[serde(default)]
    pub body_json: Option<Value>,
}

/// Result of an MCP `initialize` handshake against `POST /mcp`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct McpInitializeResult {
    #[serde(rename = "protocolVersion")]
    pub protocol_version: String,
    #[serde(default)]
    pub capabilities: Value,
    #[serde(default, rename = "serverInfo")]
    pub server_info: Value,
}

/// MCP tool descriptor returned by `tools/list`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct McpTool {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, rename = "inputSchema")]
    pub input_schema: Value,
}

/// MCP tool execution result returned by `tools/call`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct McpToolCallResult {
    #[serde(default)]
    pub content: Vec<Value>,
    #[serde(default, rename = "isError")]
    pub is_error: bool,
    #[serde(default, rename = "structuredContent")]
    pub structured_content: Option<Value>,
}
