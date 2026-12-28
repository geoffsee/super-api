//! Native async ([`SuperApiClient`]) and synchronous ([`BlockingSuperApiClient`]) HTTP clients
//! backed by `reqwest` (`rustls-tls`) and the pure [`crate::protocol`] layer.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use reqwest::Method;
use serde_json::Value;

use crate::error::SdkError;
use crate::protocol::{
    HttpRequestSpec, HttpResponseData, NormalizedConfig, build_accept_invite_request,
    build_create_invite_request, build_create_project_api_request, build_create_project_request,
    build_decline_invite_request, build_flow_request, build_get_project_api_request,
    build_get_project_request, build_list_project_apis_request, build_list_project_invites_request,
    build_list_projects_request, build_mcp_call_tool_request, build_mcp_initialize_request,
    build_mcp_list_tools_request, build_revoke_invite_request, build_revoke_member_request,
    decode_api_envelope, decode_apis_envelope, decode_created_invite, decode_flow_response,
    decode_invite_envelope, decode_invites_envelope, decode_mcp_call_tool, decode_mcp_initialize,
    decode_mcp_list_tools, decode_membership_envelope, decode_project_envelope,
    decode_projects_list,
};
use crate::types::{
    ClientConfig, CreateInviteRequest, CreateProjectApiRequest, CreateProjectRequest,
    CreatedInvite, FlowRequest, FlowResponse, InviteSummary, InviteTokenRequest,
    McpInitializeResult, McpTool, McpToolCallResult, Membership, Project, ProjectApi, ProjectsList,
};

/// Async Rust client for `super-api` control-plane, data-plane, and MCP APIs.
#[derive(Debug, Clone)]
pub struct SuperApiClient {
    http: reqwest::Client,
    config: Arc<NormalizedConfig>,
}

impl SuperApiClient {
    /// Builds a new [`SuperApiClient`] from [`ClientConfig`].
    ///
    /// # Errors
    ///
    /// Returns [`SdkError::InvalidConfig`] or [`SdkError::Transport`] if configuration is invalid
    /// or the underlying TLS/HTTP client cannot be initialized.
    pub fn new(config: ClientConfig) -> Result<Self, SdkError> {
        let normalized = NormalizedConfig::try_from_config(&config)?;
        let http = reqwest::Client::builder()
            .timeout(Duration::from_millis(normalized.timeout_ms))
            .user_agent(concat!("super-api-sdk-rust/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|err| SdkError::Transport {
                message: format!("failed to build HTTP client: {err}"),
            })?;
        Ok(Self {
            http,
            config: Arc::new(normalized),
        })
    }

    async fn execute(&self, spec: HttpRequestSpec) -> Result<HttpResponseData, SdkError> {
        let method =
            Method::from_bytes(spec.method.as_bytes()).map_err(|err| SdkError::InvalidConfig {
                message: format!("invalid HTTP method `{}`: {err}", spec.method),
            })?;
        let mut builder = self.http.request(method, &spec.url);
        for (name, value) in &spec.headers {
            builder = builder.header(name.as_str(), value.as_str());
        }
        if let Some(body) = spec.body {
            builder = builder.body(body);
        }

        let response = builder.send().await.map_err(|err| SdkError::Transport {
            message: err.to_string(),
        })?;
        let status = response.status().as_u16();
        let mut headers = BTreeMap::new();
        for (name, val) in response.headers() {
            if let Ok(s) = val.to_str() {
                headers.insert(name.as_str().to_ascii_lowercase(), s.to_owned());
            }
        }
        let body = response
            .bytes()
            .await
            .map_err(|err| SdkError::Transport {
                message: err.to_string(),
            })?
            .to_vec();

        Ok(HttpResponseData {
            status,
            headers,
            body,
        })
    }

    // ---- Control Plane: Projects, APIs, Invites, Members ----

    /// Lists all projects visible to the authenticated caller along with their subscription tier.
    pub async fn list_projects(&self) -> Result<ProjectsList, SdkError> {
        let spec = build_list_projects_request(&self.config)?;
        decode_projects_list(&self.execute(spec).await?)
    }

    /// Creates a new project subject to the caller's subscription tier project limit.
    pub async fn create_project(&self, req: &CreateProjectRequest) -> Result<Project, SdkError> {
        let spec = build_create_project_request(&self.config, req)?;
        decode_project_envelope(&self.execute(spec).await?)
    }

    /// Retrieves a single visible project by ID.
    pub async fn get_project(&self, project_id: &str) -> Result<Project, SdkError> {
        let spec = build_get_project_request(&self.config, project_id)?;
        decode_project_envelope(&self.execute(spec).await?)
    }

    /// Lists APIs belonging to a visible project.
    pub async fn list_project_apis(&self, project_id: &str) -> Result<Vec<ProjectApi>, SdkError> {
        let spec = build_list_project_apis_request(&self.config, project_id)?;
        decode_apis_envelope(&self.execute(spec).await?)
    }

    /// Registers a new API definition under a project (project owner only).
    pub async fn create_project_api(
        &self,
        project_id: &str,
        req: &CreateProjectApiRequest,
    ) -> Result<ProjectApi, SdkError> {
        let spec = build_create_project_api_request(&self.config, project_id, req)?;
        decode_api_envelope(&self.execute(spec).await?)
    }

    /// Retrieves a single API belonging to a visible project.
    pub async fn get_project_api(
        &self,
        project_id: &str,
        api_id: &str,
    ) -> Result<ProjectApi, SdkError> {
        let spec = build_get_project_api_request(&self.config, project_id, api_id)?;
        decode_api_envelope(&self.execute(spec).await?)
    }

    /// Lists project invites (project owner only).
    pub async fn list_project_invites(
        &self,
        project_id: &str,
    ) -> Result<Vec<InviteSummary>, SdkError> {
        let spec = build_list_project_invites_request(&self.config, project_id)?;
        decode_invites_envelope(&self.execute(spec).await?)
    }

    /// Creates a single-use, 7-day expiring email invite (project owner only).
    pub async fn create_invite(
        &self,
        project_id: &str,
        email: &str,
    ) -> Result<CreatedInvite, SdkError> {
        let spec = build_create_invite_request(
            &self.config,
            project_id,
            &CreateInviteRequest {
                email: email.to_owned(),
            },
        )?;
        decode_created_invite(&self.execute(spec).await?)
    }

    /// Revokes a pending invite (project owner only).
    pub async fn revoke_invite(
        &self,
        project_id: &str,
        invite_id: &str,
    ) -> Result<InviteSummary, SdkError> {
        let spec = build_revoke_invite_request(&self.config, project_id, invite_id)?;
        decode_invite_envelope(&self.execute(spec).await?)
    }

    /// Revokes a project member's access (project owner only).
    pub async fn revoke_member(
        &self,
        project_id: &str,
        user_id: &str,
    ) -> Result<Membership, SdkError> {
        let spec = build_revoke_member_request(&self.config, project_id, user_id)?;
        decode_membership_envelope(&self.execute(spec).await?)
    }

    /// Accepts a single-use invite token (requires exact verified account email match).
    pub async fn accept_invite(&self, token: &str) -> Result<Membership, SdkError> {
        let spec = build_accept_invite_request(
            &self.config,
            &InviteTokenRequest {
                token: token.to_owned(),
            },
        )?;
        decode_membership_envelope(&self.execute(spec).await?)
    }

    /// Declines a pending invite token (requires exact verified account email match).
    pub async fn decline_invite(&self, token: &str) -> Result<InviteSummary, SdkError> {
        let spec = build_decline_invite_request(
            &self.config,
            &InviteTokenRequest {
                token: token.to_owned(),
            },
        )?;
        decode_invite_envelope(&self.execute(spec).await?)
    }

    // ---- Data Plane: Gateway Flows & Remote MCP ----

    /// Invokes any configured data-plane gateway flow (for example, `GET /status`).
    pub async fn invoke_flow(&self, req: &FlowRequest) -> Result<FlowResponse, SdkError> {
        let spec = build_flow_request(&self.config, req)?;
        decode_flow_response(&self.execute(spec).await?)
    }

    /// Sends an MCP `initialize` handshake to `POST /mcp`.
    pub async fn mcp_initialize(
        &self,
        client_name: &str,
        client_version: &str,
    ) -> Result<McpInitializeResult, SdkError> {
        let spec = build_mcp_initialize_request(&self.config, client_name, client_version)?;
        decode_mcp_initialize(&self.execute(spec).await?)
    }

    /// Lists available remote MCP tools via `tools/list` on `POST /mcp`.
    pub async fn mcp_list_tools(&self) -> Result<Vec<McpTool>, SdkError> {
        let spec = build_mcp_list_tools_request(&self.config)?;
        decode_mcp_list_tools(&self.execute(spec).await?)
    }

    /// Invokes a remote MCP tool via `tools/call` on `POST /mcp`.
    pub async fn mcp_call_tool(
        &self,
        tool_name: &str,
        arguments: Value,
    ) -> Result<McpToolCallResult, SdkError> {
        let spec = build_mcp_call_tool_request(&self.config, tool_name, arguments)?;
        decode_mcp_call_tool(&self.execute(spec).await?)
    }
}

/// Blocking wrapper over [`SuperApiClient`] used by synchronous Rust callers and UniFFI / C-ABI
/// language bindings (Python, Kotlin, Ruby, Go).
#[derive(Debug)]
pub struct BlockingSuperApiClient {
    inner: SuperApiClient,
    runtime: tokio::runtime::Runtime,
}

impl BlockingSuperApiClient {
    /// Creates a new [`BlockingSuperApiClient`] with an owned single-threaded Tokio runtime.
    pub fn new(config: ClientConfig) -> Result<Self, SdkError> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|err| SdkError::Transport {
                message: format!("failed to create async runtime: {err}"),
            })?;
        let inner = SuperApiClient::new(config)?;
        Ok(Self { inner, runtime })
    }

    pub fn list_projects(&self) -> Result<ProjectsList, SdkError> {
        self.runtime.block_on(self.inner.list_projects())
    }

    pub fn create_project(&self, req: &CreateProjectRequest) -> Result<Project, SdkError> {
        self.runtime.block_on(self.inner.create_project(req))
    }

    pub fn get_project(&self, project_id: &str) -> Result<Project, SdkError> {
        self.runtime.block_on(self.inner.get_project(project_id))
    }

    pub fn list_project_apis(&self, project_id: &str) -> Result<Vec<ProjectApi>, SdkError> {
        self.runtime
            .block_on(self.inner.list_project_apis(project_id))
    }

    pub fn create_project_api(
        &self,
        project_id: &str,
        req: &CreateProjectApiRequest,
    ) -> Result<ProjectApi, SdkError> {
        self.runtime
            .block_on(self.inner.create_project_api(project_id, req))
    }

    pub fn get_project_api(&self, project_id: &str, api_id: &str) -> Result<ProjectApi, SdkError> {
        self.runtime
            .block_on(self.inner.get_project_api(project_id, api_id))
    }

    pub fn list_project_invites(&self, project_id: &str) -> Result<Vec<InviteSummary>, SdkError> {
        self.runtime
            .block_on(self.inner.list_project_invites(project_id))
    }

    pub fn create_invite(&self, project_id: &str, email: &str) -> Result<CreatedInvite, SdkError> {
        self.runtime
            .block_on(self.inner.create_invite(project_id, email))
    }

    pub fn revoke_invite(
        &self,
        project_id: &str,
        invite_id: &str,
    ) -> Result<InviteSummary, SdkError> {
        self.runtime
            .block_on(self.inner.revoke_invite(project_id, invite_id))
    }

    pub fn revoke_member(&self, project_id: &str, user_id: &str) -> Result<Membership, SdkError> {
        self.runtime
            .block_on(self.inner.revoke_member(project_id, user_id))
    }

    pub fn accept_invite(&self, token: &str) -> Result<Membership, SdkError> {
        self.runtime.block_on(self.inner.accept_invite(token))
    }

    pub fn decline_invite(&self, token: &str) -> Result<InviteSummary, SdkError> {
        self.runtime.block_on(self.inner.decline_invite(token))
    }

    pub fn invoke_flow(&self, req: &FlowRequest) -> Result<FlowResponse, SdkError> {
        self.runtime.block_on(self.inner.invoke_flow(req))
    }

    pub fn mcp_initialize(
        &self,
        client_name: &str,
        client_version: &str,
    ) -> Result<McpInitializeResult, SdkError> {
        self.runtime
            .block_on(self.inner.mcp_initialize(client_name, client_version))
    }

    pub fn mcp_list_tools(&self) -> Result<Vec<McpTool>, SdkError> {
        self.runtime.block_on(self.inner.mcp_list_tools())
    }

    pub fn mcp_call_tool(
        &self,
        tool_name: &str,
        arguments: Value,
    ) -> Result<McpToolCallResult, SdkError> {
        self.runtime
            .block_on(self.inner.mcp_call_tool(tool_name, arguments))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
    use tokio::net::TcpListener;

    use crate::error::DenyReason;
    use crate::types::Tier;

    use super::*;

    async fn spawn_stub_server() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");

        tokio::spawn(async move {
            loop {
                let Ok((mut stream, _)) = listener.accept().await else {
                    break;
                };
                tokio::spawn(async move {
                    let mut buf = vec![0_u8; 16_384];
                    let Ok(n) = stream.read(&mut buf).await else {
                        return;
                    };
                    let raw = String::from_utf8_lossy(&buf[..n]);
                    let first_line = raw.lines().next().unwrap_or("");
                    let mut parts = first_line.split_whitespace();
                    let method = parts.next().unwrap_or("");
                    let path = parts.next().unwrap_or("");
                    let body_str = raw.split("\r\n\r\n").nth(1).unwrap_or("");

                    let (status, content_type, extra_header, resp_body) = match (method, path) {
                        ("GET", "/api/projects") => (
                            "200 OK",
                            "application/json",
                            "",
                            json!({
                                "tier": "premium",
                                "projects": [{
                                    "id": "proj-1",
                                    "owner_id": "u-1",
                                    "name": "Alpha",
                                    "created_at": 1000,
                                    "seq": 1,
                                    "status": "active"
                                }]
                            })
                            .to_string(),
                        ),
                        ("POST", "/api/projects") if body_str.contains("OverLimit") => (
                            "403 Forbidden",
                            "application/problem+json",
                            "",
                            json!({
                                "type": "about:blank",
                                "title": "Forbidden",
                                "status": 403,
                                "reason": "project_limit_reached",
                                "detail": "project limit reached",
                                "errors": ["FORBIDDEN"]
                            })
                            .to_string(),
                        ),
                        ("POST", "/api/projects/proj-1/invites") => (
                            "201 Created",
                            "application/json",
                            "",
                            json!({
                                "invite": {
                                    "id": "inv-1",
                                    "project_id": "proj-1",
                                    "email": "alice@example.com",
                                    "invited_by": "u-1",
                                    "status": "pending",
                                    "created_at": 1000,
                                    "expires_at": 605800
                                },
                                "token": "sapi_inv_test_token"
                            })
                            .to_string(),
                        ),
                        ("GET", "/status?verbose=1") => (
                            "200 OK",
                            "application/json",
                            "",
                            json!({"status": "healthy", "verbose": true}).to_string(),
                        ),
                        ("POST", "/mcp") if body_str.contains("\"tools/list\"") => (
                            "200 OK",
                            "application/json",
                            "",
                            json!({
                                "jsonrpc": "2.0",
                                "id": 2,
                                "result": {
                                    "tools": [{
                                        "name": "whoami",
                                        "description": "Returns authenticated identity",
                                        "inputSchema": {"type": "object"}
                                    }]
                                }
                            })
                            .to_string(),
                        ),
                        ("POST", "/mcp") if body_str.contains("\"tools/call\"") => (
                            "200 OK",
                            "application/json",
                            "",
                            json!({
                                "jsonrpc": "2.0",
                                "id": 3,
                                "result": {
                                    "content": [{"type": "text", "text": "u-1"}],
                                    "isError": false
                                }
                            })
                            .to_string(),
                        ),
                        _ => (
                            "401 Unauthorized",
                            "application/problem+json",
                            "WWW-Authenticate: Bearer realm=\"restricted\", error=\"invalid_token\"\r\n",
                            json!({"title": "Unauthorized", "status": 401}).to_string(),
                        ),
                    };

                    let response = format!(
                        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\n{extra_header}Connection: close\r\n\r\n{resp_body}",
                        resp_body.len()
                    );
                    let _ = stream.write_all(response.as_bytes()).await;
                });
            }
        });

        format!("http://{addr}")
    }

    #[tokio::test]
    async fn client_exercises_control_plane_data_plane_mcp_and_typed_errors() {
        let base_url = spawn_stub_server().await;
        let client =
            SuperApiClient::new(ClientConfig::new(&base_url).with_token("sapi_test_token"))
                .expect("client");

        // Control plane: list projects & create invite.
        let list = client.list_projects().await.expect("list projects");
        assert_eq!(list.tier, Tier::Premium);
        assert_eq!(list.projects.len(), 1);
        assert_eq!(list.projects[0].id, "proj-1");

        let created = client
            .create_invite("proj-1", "alice@example.com")
            .await
            .expect("create invite");
        assert_eq!(created.token, "sapi_inv_test_token");

        // Policy denial maps to typed DenyReason.
        let err = client
            .create_project(&CreateProjectRequest {
                id: None,
                name: String::from("OverLimit"),
            })
            .await
            .expect_err("over limit must fail");
        assert_eq!(err.deny_reason(), Some(&DenyReason::ProjectLimitReached));

        // Data plane: invoke flow with query parameters.
        let flow = client
            .invoke_flow(&FlowRequest::new("GET", "/status").with_query("verbose", "1"))
            .await
            .expect("invoke flow");
        assert_eq!(flow.status, 200);
        assert_eq!(
            flow.body_json,
            Some(json!({"status": "healthy", "verbose": true}))
        );

        // Data plane: MCP tools/list & tools/call.
        let tools = client.mcp_list_tools().await.expect("mcp list tools");
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].name, "whoami");

        let call = client
            .mcp_call_tool("whoami", json!({}))
            .await
            .expect("mcp call tool");
        assert!(!call.is_error);
        assert_eq!(call.content.len(), 1);
    }
}
