//! Pure, zero-I/O HTTP request construction and response/error decoding shared identically
//! between the native `reqwest` client and the `wasm32` `fetch` client.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use url::Url;

use crate::error::{DenyReason, ProblemDetails, SdkError, WwwAuthenticateChallenge};
use crate::types::{
    ClientConfig, CreateInviteRequest, CreateProjectApiRequest, CreateProjectRequest,
    CreatedInvite, FlowRequest, FlowResponse, InviteSummary, InviteTokenRequest,
    McpInitializeResult, McpTool, McpToolCallResult, Membership, Project, ProjectApi, ProjectsList,
};

/// Default Streamable HTTP MCP endpoint path on `super-api`.
pub const DEFAULT_MCP_PATH: &str = "/mcp";

/// Latest MCP protocol version supported by `super-api`.
pub const DEFAULT_MCP_PROTOCOL_VERSION: &str = "2025-11-25";

/// Transport-agnostic HTTP request specification produced by the pure protocol layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequestSpec {
    pub method: String,
    pub url: String,
    pub headers: BTreeMap<String, String>,
    pub body: Option<Vec<u8>>,
}

/// Transport-agnostic HTTP response consumed by the pure protocol decoders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponseData {
    pub status: u16,
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}

/// Validated, normalized base URL + auth configuration shared by all protocol builders.
#[derive(Debug, Clone)]
pub struct NormalizedConfig {
    pub base_url: Url,
    pub token: Option<String>,
    pub mcp_path: String,
    pub timeout_ms: u64,
    pub default_headers: BTreeMap<String, String>,
}

impl NormalizedConfig {
    /// Validates and normalizes [`ClientConfig`].
    ///
    /// # Errors
    ///
    /// Returns [`SdkError::InvalidConfig`] when `base_url` is empty, malformed, or uses a
    /// non-HTTP(S) scheme.
    pub fn try_from_config(cfg: &ClientConfig) -> Result<Self, SdkError> {
        let trimmed = cfg.base_url.trim().trim_end_matches('/');
        if trimmed.is_empty() {
            return Err(SdkError::InvalidConfig {
                message: String::from("base_url must not be empty"),
            });
        }
        let parsed = Url::parse(trimmed).map_err(|err| SdkError::InvalidConfig {
            message: format!("invalid base_url `{trimmed}`: {err}"),
        })?;
        if !matches!(parsed.scheme(), "http" | "https") {
            return Err(SdkError::InvalidConfig {
                message: format!("unsupported base_url scheme `{}`", parsed.scheme()),
            });
        }
        let mcp_path = cfg
            .mcp_path
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(DEFAULT_MCP_PATH);
        let mcp_path = if mcp_path.starts_with('/') {
            mcp_path.to_owned()
        } else {
            format!("/{mcp_path}")
        };
        let token = cfg
            .token
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);

        Ok(Self {
            base_url: parsed,
            token,
            mcp_path,
            timeout_ms: cfg.timeout_ms.unwrap_or(30_000),
            default_headers: cfg.default_headers.clone(),
        })
    }

    fn base_headers(&self) -> BTreeMap<String, String> {
        let mut headers = BTreeMap::new();
        headers.insert(String::from("accept"), String::from("application/json"));
        for (k, v) in &self.default_headers {
            headers.insert(k.to_ascii_lowercase(), v.clone());
        }
        if let Some(ref token) = self.token {
            headers.insert(String::from("authorization"), format!("Bearer {token}"));
        }
        headers
    }

    fn build_segments_url(&self, segments: &[&str]) -> Result<String, SdkError> {
        let mut url = self.base_url.clone();
        {
            let mut path_segments =
                url.path_segments_mut()
                    .map_err(|()| SdkError::InvalidConfig {
                        message: String::from("base_url cannot be a cannot-be-a-base URL"),
                    })?;
            path_segments.pop_if_empty();
            for segment in segments {
                let trimmed = segment.trim();
                if trimmed.is_empty() {
                    return Err(SdkError::InvalidConfig {
                        message: String::from("path identifier segment must not be empty"),
                    });
                }
                path_segments.push(trimmed);
            }
        }
        Ok(url.into())
    }

    fn json_request<T: serde::Serialize>(
        &self,
        method: &str,
        url: String,
        body: Option<&T>,
    ) -> Result<HttpRequestSpec, SdkError> {
        let mut headers = self.base_headers();
        let encoded = match body {
            Some(payload) => {
                headers.insert(
                    String::from("content-type"),
                    String::from("application/json"),
                );
                Some(
                    serde_json::to_vec(payload).map_err(|err| SdkError::Serialization {
                        message: err.to_string(),
                    })?,
                )
            }
            None => None,
        };
        Ok(HttpRequestSpec {
            method: method.to_owned(),
            url,
            headers,
            body: encoded,
        })
    }
}

/// Builds `GET /api/projects`.
pub fn build_list_projects_request(cfg: &NormalizedConfig) -> Result<HttpRequestSpec, SdkError> {
    let url = cfg.build_segments_url(&["api", "projects"])?;
    cfg.json_request::<()>("GET", url, None)
}

/// Builds `POST /api/projects`.
pub fn build_create_project_request(
    cfg: &NormalizedConfig,
    req: &CreateProjectRequest,
) -> Result<HttpRequestSpec, SdkError> {
    let url = cfg.build_segments_url(&["api", "projects"])?;
    cfg.json_request("POST", url, Some(req))
}

/// Builds `GET /api/projects/{project_id}`.
pub fn build_get_project_request(
    cfg: &NormalizedConfig,
    project_id: &str,
) -> Result<HttpRequestSpec, SdkError> {
    let url = cfg.build_segments_url(&["api", "projects", project_id])?;
    cfg.json_request::<()>("GET", url, None)
}

/// Builds `GET /api/projects/{project_id}/apis`.
pub fn build_list_project_apis_request(
    cfg: &NormalizedConfig,
    project_id: &str,
) -> Result<HttpRequestSpec, SdkError> {
    let url = cfg.build_segments_url(&["api", "projects", project_id, "apis"])?;
    cfg.json_request::<()>("GET", url, None)
}

/// Builds `POST /api/projects/{project_id}/apis`.
pub fn build_create_project_api_request(
    cfg: &NormalizedConfig,
    project_id: &str,
    req: &CreateProjectApiRequest,
) -> Result<HttpRequestSpec, SdkError> {
    let url = cfg.build_segments_url(&["api", "projects", project_id, "apis"])?;
    cfg.json_request("POST", url, Some(req))
}

/// Builds `GET /api/projects/{project_id}/apis/{api_id}`.
pub fn build_get_project_api_request(
    cfg: &NormalizedConfig,
    project_id: &str,
    api_id: &str,
) -> Result<HttpRequestSpec, SdkError> {
    let url = cfg.build_segments_url(&["api", "projects", project_id, "apis", api_id])?;
    cfg.json_request::<()>("GET", url, None)
}

/// Builds `GET /api/projects/{project_id}/invites`.
pub fn build_list_project_invites_request(
    cfg: &NormalizedConfig,
    project_id: &str,
) -> Result<HttpRequestSpec, SdkError> {
    let url = cfg.build_segments_url(&["api", "projects", project_id, "invites"])?;
    cfg.json_request::<()>("GET", url, None)
}

/// Builds `POST /api/projects/{project_id}/invites`.
pub fn build_create_invite_request(
    cfg: &NormalizedConfig,
    project_id: &str,
    req: &CreateInviteRequest,
) -> Result<HttpRequestSpec, SdkError> {
    let url = cfg.build_segments_url(&["api", "projects", project_id, "invites"])?;
    cfg.json_request("POST", url, Some(req))
}

/// Builds `POST /api/projects/{project_id}/invites/{invite_id}/revoke`.
pub fn build_revoke_invite_request(
    cfg: &NormalizedConfig,
    project_id: &str,
    invite_id: &str,
) -> Result<HttpRequestSpec, SdkError> {
    let url = cfg.build_segments_url(&[
        "api", "projects", project_id, "invites", invite_id, "revoke",
    ])?;
    cfg.json_request::<()>("POST", url, None)
}

/// Builds `POST /api/projects/{project_id}/members/{user_id}/revoke`.
pub fn build_revoke_member_request(
    cfg: &NormalizedConfig,
    project_id: &str,
    user_id: &str,
) -> Result<HttpRequestSpec, SdkError> {
    let url =
        cfg.build_segments_url(&["api", "projects", project_id, "members", user_id, "revoke"])?;
    cfg.json_request::<()>("POST", url, None)
}

/// Builds `POST /api/invites/accept`.
pub fn build_accept_invite_request(
    cfg: &NormalizedConfig,
    req: &InviteTokenRequest,
) -> Result<HttpRequestSpec, SdkError> {
    let url = cfg.build_segments_url(&["api", "invites", "accept"])?;
    cfg.json_request("POST", url, Some(req))
}

/// Builds `POST /api/invites/decline`.
pub fn build_decline_invite_request(
    cfg: &NormalizedConfig,
    req: &InviteTokenRequest,
) -> Result<HttpRequestSpec, SdkError> {
    let url = cfg.build_segments_url(&["api", "invites", "decline"])?;
    cfg.json_request("POST", url, Some(req))
}

/// Builds a generic data-plane gateway flow invocation request.
pub fn build_flow_request(
    cfg: &NormalizedConfig,
    req: &FlowRequest,
) -> Result<HttpRequestSpec, SdkError> {
    let method = req.method.trim().to_ascii_uppercase();
    if method.is_empty() {
        return Err(SdkError::InvalidConfig {
            message: String::from("flow HTTP method must not be empty"),
        });
    }
    let clean = req.path.trim();
    if clean.is_empty() || !clean.starts_with('/') {
        return Err(SdkError::InvalidConfig {
            message: String::from("flow path must start with `/`"),
        });
    }

    let mut url = cfg
        .base_url
        .join(clean)
        .map_err(|err| SdkError::InvalidConfig {
            message: format!("invalid flow path `{clean}`: {err}"),
        })?;
    if !req.query.is_empty() {
        let mut pairs = url.query_pairs_mut();
        for (k, v) in &req.query {
            pairs.append_pair(k, v);
        }
    }

    let mut headers = cfg.base_headers();
    for (k, v) in &req.headers {
        headers.insert(k.to_ascii_lowercase(), v.clone());
    }
    let body = match &req.body {
        Some(value) => {
            headers
                .entry(String::from("content-type"))
                .or_insert_with(|| String::from("application/json"));
            Some(
                serde_json::to_vec(value).map_err(|err| SdkError::Serialization {
                    message: err.to_string(),
                })?,
            )
        }
        None => None,
    };

    Ok(HttpRequestSpec {
        method,
        url: url.into(),
        headers,
        body,
    })
}

/// Builds a Streamable HTTP JSON-RPC 2.0 request targeting `POST /mcp`.
pub fn build_mcp_jsonrpc_request(
    cfg: &NormalizedConfig,
    id: u64,
    rpc_method: &str,
    params: Value,
) -> Result<HttpRequestSpec, SdkError> {
    let url = cfg
        .base_url
        .join(&cfg.mcp_path)
        .map_err(|err| SdkError::InvalidConfig {
            message: format!("invalid mcp_path `{}`: {err}", cfg.mcp_path),
        })?;
    let mut headers = cfg.base_headers();
    headers.insert(
        String::from("accept"),
        String::from("application/json, text/event-stream"),
    );
    headers.insert(
        String::from("content-type"),
        String::from("application/json"),
    );
    headers.insert(
        String::from("mcp-protocol-version"),
        String::from(DEFAULT_MCP_PROTOCOL_VERSION),
    );
    let envelope = json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": rpc_method,
        "params": params,
    });
    let body = serde_json::to_vec(&envelope).map_err(|err| SdkError::Serialization {
        message: err.to_string(),
    })?;

    Ok(HttpRequestSpec {
        method: String::from("POST"),
        url: url.into(),
        headers,
        body: Some(body),
    })
}

/// Builds the MCP `initialize` JSON-RPC request.
pub fn build_mcp_initialize_request(
    cfg: &NormalizedConfig,
    client_name: &str,
    client_version: &str,
) -> Result<HttpRequestSpec, SdkError> {
    build_mcp_jsonrpc_request(
        cfg,
        1,
        "initialize",
        json!({
            "protocolVersion": DEFAULT_MCP_PROTOCOL_VERSION,
            "capabilities": {},
            "clientInfo": {
                "name": client_name,
                "version": client_version,
            },
        }),
    )
}

/// Builds the MCP `tools/list` JSON-RPC request.
pub fn build_mcp_list_tools_request(cfg: &NormalizedConfig) -> Result<HttpRequestSpec, SdkError> {
    build_mcp_jsonrpc_request(cfg, 2, "tools/list", json!({}))
}

/// Builds the MCP `tools/call` JSON-RPC request.
pub fn build_mcp_call_tool_request(
    cfg: &NormalizedConfig,
    tool_name: &str,
    arguments: Value,
) -> Result<HttpRequestSpec, SdkError> {
    build_mcp_jsonrpc_request(
        cfg,
        3,
        "tools/call",
        json!({
            "name": tool_name,
            "arguments": arguments,
        }),
    )
}

/// Parses an RFC 6750 / RFC 9728 `WWW-Authenticate: Bearer ...` header value.
#[must_use]
pub fn parse_www_authenticate(header: &str) -> Option<WwwAuthenticateChallenge> {
    let trimmed = header.trim();
    let rest = trimmed
        .strip_prefix("Bearer ")
        .or_else(|| trimmed.strip_prefix("bearer "))
        .or_else(|| {
            if trimmed.eq_ignore_ascii_case("Bearer") {
                Some("")
            } else {
                None
            }
        })?;

    let mut params = BTreeMap::new();
    let mut chars = rest.chars().peekable();
    while chars.peek().is_some() {
        while matches!(chars.peek(), Some(' ' | ',' | '\t')) {
            chars.next();
        }
        let mut key = String::new();
        while let Some(&ch) = chars.peek() {
            if ch == '=' || ch == ',' {
                break;
            }
            key.push(ch);
            chars.next();
        }
        let key = key.trim().to_ascii_lowercase();
        if chars.peek() != Some(&'=') {
            continue;
        }
        chars.next(); // consume '='

        let mut value = String::new();
        if chars.peek() == Some(&'"') {
            chars.next(); // opening quote
            while let Some(ch) = chars.next() {
                if ch == '\\' {
                    if let Some(escaped) = chars.next() {
                        value.push(escaped);
                    }
                } else if ch == '"' {
                    break;
                } else {
                    value.push(ch);
                }
            }
        } else {
            while let Some(&ch) = chars.peek() {
                if ch == ',' {
                    break;
                }
                value.push(ch);
                chars.next();
            }
            value = value.trim().to_owned();
        }
        if !key.is_empty() {
            params.insert(key, value);
        }
    }

    Some(WwwAuthenticateChallenge {
        realm: params.get("realm").cloned(),
        error: params.get("error").cloned(),
        error_description: params.get("error_description").cloned(),
        scope: params.get("scope").cloned(),
        resource_metadata: params.get("resource_metadata").cloned(),
        params,
    })
}

/// Maps any non-2xx [`HttpResponseData`] into a strongly typed [`SdkError`].
#[must_use]
pub fn decode_api_error(resp: &HttpResponseData) -> SdkError {
    let problem: Option<ProblemDetails> = serde_json::from_slice(&resp.body).ok();
    let fallback_text = String::from_utf8_lossy(&resp.body).trim().to_owned();
    let message = problem
        .as_ref()
        .and_then(|p| p.detail.clone().or_else(|| p.title.clone()))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if fallback_text.is_empty() {
                format!("HTTP {}", resp.status)
            } else {
                fallback_text
            }
        });

    match resp.status {
        401 => {
            let challenge = resp
                .headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("www-authenticate"))
                .and_then(|(_, v)| parse_www_authenticate(v))
                .map(Box::new);
            SdkError::Unauthorized { message, challenge }
        }
        403 => {
            let reason = problem
                .as_ref()
                .and_then(|p| p.reason.as_deref())
                .map(DenyReason::from_code);
            SdkError::Forbidden { reason, message }
        }
        404 => SdkError::NotFound { message },
        409 => SdkError::Conflict { message },
        status => SdkError::ApiError {
            status,
            message,
            problem: problem.map(Box::new),
        },
    }
}

/// Decodes a `2xx` JSON response body into `T`, or returns a typed [`SdkError`].
pub fn decode_json_response<T: DeserializeOwned>(resp: &HttpResponseData) -> Result<T, SdkError> {
    if !(200..300).contains(&resp.status) {
        return Err(decode_api_error(resp));
    }
    serde_json::from_slice(&resp.body).map_err(|err| SdkError::Serialization {
        message: format!("failed to decode JSON response: {err}"),
    })
}

/// Decodes a data-plane flow response (`2xx` returns [`FlowResponse`], non-2xx returns [`SdkError`]).
pub fn decode_flow_response(resp: &HttpResponseData) -> Result<FlowResponse, SdkError> {
    if !(200..300).contains(&resp.status) {
        return Err(decode_api_error(resp));
    }
    let body_text = String::from_utf8_lossy(&resp.body).into_owned();
    let body_json = if resp.body.is_empty() {
        None
    } else {
        serde_json::from_slice::<Value>(&resp.body).ok()
    };
    Ok(FlowResponse {
        status: resp.status,
        headers: resp.headers.clone(),
        body_text,
        body_json,
    })
}

#[derive(Deserialize)]
struct ProjectEnvelope {
    project: Project,
}

#[derive(Deserialize)]
struct ApiEnvelope {
    api: ProjectApi,
}

#[derive(Deserialize)]
struct ApisEnvelope {
    apis: Vec<ProjectApi>,
}

#[derive(Deserialize)]
struct InviteEnvelope {
    invite: InviteSummary,
}

#[derive(Deserialize)]
struct InvitesEnvelope {
    invites: Vec<InviteSummary>,
}

#[derive(Deserialize)]
struct MembershipEnvelope {
    membership: Membership,
}

#[derive(Deserialize)]
struct McpToolsEnvelope {
    #[serde(default)]
    tools: Vec<McpTool>,
}

#[derive(Deserialize)]
struct JsonRpcErrorObj {
    code: i64,
    message: String,
}

#[derive(Deserialize)]
struct JsonRpcEnvelope<T> {
    result: Option<T>,
    error: Option<JsonRpcErrorObj>,
}

/// Decodes `GET /api/projects`.
pub fn decode_projects_list(resp: &HttpResponseData) -> Result<ProjectsList, SdkError> {
    decode_json_response(resp)
}

/// Decodes `POST /api/projects` or `GET /api/projects/{id}`.
pub fn decode_project_envelope(resp: &HttpResponseData) -> Result<Project, SdkError> {
    decode_json_response::<ProjectEnvelope>(resp).map(|e| e.project)
}

/// Decodes `GET /api/projects/{id}/apis`.
pub fn decode_apis_envelope(resp: &HttpResponseData) -> Result<Vec<ProjectApi>, SdkError> {
    decode_json_response::<ApisEnvelope>(resp).map(|e| e.apis)
}

/// Decodes `POST /api/projects/{id}/apis` or `GET /api/projects/{id}/apis/{api_id}`.
pub fn decode_api_envelope(resp: &HttpResponseData) -> Result<ProjectApi, SdkError> {
    decode_json_response::<ApiEnvelope>(resp).map(|e| e.api)
}

/// Decodes `GET /api/projects/{id}/invites`.
pub fn decode_invites_envelope(resp: &HttpResponseData) -> Result<Vec<InviteSummary>, SdkError> {
    decode_json_response::<InvitesEnvelope>(resp).map(|e| e.invites)
}

/// Decodes `POST /api/projects/{id}/invites`.
pub fn decode_created_invite(resp: &HttpResponseData) -> Result<CreatedInvite, SdkError> {
    decode_json_response(resp)
}

/// Decodes `POST /api/projects/{id}/invites/{invite_id}/revoke` or `POST /api/invites/decline`.
pub fn decode_invite_envelope(resp: &HttpResponseData) -> Result<InviteSummary, SdkError> {
    decode_json_response::<InviteEnvelope>(resp).map(|e| e.invite)
}

/// Decodes `POST /api/invites/accept` or `POST /api/projects/{id}/members/{uid}/revoke`.
pub fn decode_membership_envelope(resp: &HttpResponseData) -> Result<Membership, SdkError> {
    decode_json_response::<MembershipEnvelope>(resp).map(|e| e.membership)
}

/// Decodes a JSON-RPC 2.0 MCP response envelope.
pub fn decode_mcp_result<T: DeserializeOwned>(resp: &HttpResponseData) -> Result<T, SdkError> {
    let envelope: JsonRpcEnvelope<T> = decode_json_response(resp)?;
    if let Some(err) = envelope.error {
        return Err(SdkError::McpError {
            code: err.code,
            message: err.message,
        });
    }
    envelope.result.ok_or_else(|| SdkError::Serialization {
        message: String::from("JSON-RPC response missing both `result` and `error`"),
    })
}

/// Decodes MCP `initialize`.
pub fn decode_mcp_initialize(resp: &HttpResponseData) -> Result<McpInitializeResult, SdkError> {
    decode_mcp_result(resp)
}

/// Decodes MCP `tools/list`.
pub fn decode_mcp_list_tools(resp: &HttpResponseData) -> Result<Vec<McpTool>, SdkError> {
    decode_mcp_result::<McpToolsEnvelope>(resp).map(|e| e.tools)
}

/// Decodes MCP `tools/call`.
pub fn decode_mcp_call_tool(resp: &HttpResponseData) -> Result<McpToolCallResult, SdkError> {
    decode_mcp_result(resp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rfc9728_www_authenticate_and_policy_deny_reason_errors() {
        let mut headers = BTreeMap::new();
        headers.insert(
            String::from("www-authenticate"),
            String::from(
                r#"Bearer realm="restricted", error="invalid_token", error_description="expired", resource_metadata="https://console.super-api.cloud/.well-known/oauth-protected-resource""#,
            ),
        );
        let err = decode_api_error(&HttpResponseData {
            status: 401,
            headers,
            body: br#"{"title":"Unauthorized","status":401}"#.to_vec(),
        });
        match err {
            SdkError::Unauthorized {
                challenge: Some(ch),
                ..
            } => {
                assert_eq!(ch.realm.as_deref(), Some("restricted"));
                assert_eq!(ch.error.as_deref(), Some("invalid_token"));
                assert_eq!(
                    ch.resource_metadata.as_deref(),
                    Some("https://console.super-api.cloud/.well-known/oauth-protected-resource")
                );
            }
            other => panic!("unexpected error: {other:?}"),
        }

        let forbidden = decode_api_error(&HttpResponseData {
            status: 403,
            headers: BTreeMap::new(),
            body: br#"{"title":"Forbidden","status":403,"reason":"project_limit_reached","detail":"limit reached"}"#
                .to_vec(),
        });
        assert_eq!(
            forbidden.deny_reason(),
            Some(&DenyReason::ProjectLimitReached)
        );
    }

    #[test]
    fn builds_escaped_urls_and_mcp_headers() {
        let cfg = NormalizedConfig::try_from_config(
            &ClientConfig::new("https://console.super-api.cloud/").with_token("sapi_test_123"),
        )
        .expect("valid config");

        let req = build_get_project_api_request(&cfg, "proj/1", "api 2").expect("request");
        assert_eq!(
            req.url,
            "https://console.super-api.cloud/api/projects/proj%2F1/apis/api%202"
        );
        assert_eq!(
            req.headers.get("authorization").map(String::as_str),
            Some("Bearer sapi_test_123")
        );

        let mcp = build_mcp_list_tools_request(&cfg).expect("mcp request");
        assert_eq!(mcp.url, "https://console.super-api.cloud/mcp");
        assert_eq!(
            mcp.headers.get("mcp-protocol-version").map(String::as_str),
            Some(DEFAULT_MCP_PROTOCOL_VERSION)
        );
    }
}
