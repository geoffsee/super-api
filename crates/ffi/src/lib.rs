//! UniFFI (Kotlin, Python, Ruby) and C-ABI (Go) bindings backed by `super-api-sdk`.

pub mod c_abi;

use std::collections::HashMap;
use std::fmt;
use std::sync::Mutex;

use serde_json::{Value, json};
use super_api_sdk::{
    BlockingSuperApiClient, ClientConfig, CreateProjectApiRequest, CreateProjectRequest,
    FlowRequest, InviteStatus, MembershipStatus, ProjectStatus, Role, SdkError, Tier,
};

uniffi::setup_scaffolding!();

/// UniFFI-exported error type mirroring [`SdkError`].
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Error)]
pub enum FfiSdkError {
    InvalidConfig {
        message: String,
    },
    Unauthorized {
        message: String,
        resource_metadata: Option<String>,
    },
    Forbidden {
        reason: Option<String>,
        message: String,
    },
    NotFound {
        message: String,
    },
    Conflict {
        message: String,
    },
    ApiError {
        status: u16,
        message: String,
    },
    McpError {
        code: i64,
        message: String,
    },
    Transport {
        message: String,
    },
    Serialization {
        message: String,
    },
}

impl fmt::Display for FfiSdkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidConfig { message } => write!(f, "invalid config: {message}"),
            Self::Unauthorized { message, .. } => write!(f, "unauthorized: {message}"),
            Self::Forbidden {
                reason: Some(reason),
                message,
            } => write!(f, "forbidden ({reason}): {message}"),
            Self::Forbidden {
                reason: None,
                message,
            } => write!(f, "forbidden: {message}"),
            Self::NotFound { message } => write!(f, "not found: {message}"),
            Self::Conflict { message } => write!(f, "conflict: {message}"),
            Self::ApiError { status, message } => write!(f, "api error ({status}): {message}"),
            Self::McpError { code, message } => write!(f, "mcp error ({code}): {message}"),
            Self::Transport { message } => write!(f, "transport error: {message}"),
            Self::Serialization { message } => write!(f, "serialization error: {message}"),
        }
    }
}

impl std::error::Error for FfiSdkError {}

impl From<SdkError> for FfiSdkError {
    fn from(err: SdkError) -> Self {
        match err {
            SdkError::InvalidConfig { message } => Self::InvalidConfig { message },
            SdkError::Unauthorized { message, challenge } => Self::Unauthorized {
                message,
                resource_metadata: challenge.and_then(|c| c.resource_metadata),
            },
            SdkError::Forbidden { reason, message } => Self::Forbidden {
                reason: reason.map(|r| r.as_str().to_owned()),
                message,
            },
            SdkError::NotFound { message } => Self::NotFound { message },
            SdkError::Conflict { message } => Self::Conflict { message },
            SdkError::ApiError {
                status, message, ..
            } => Self::ApiError { status, message },
            SdkError::McpError { code, message } => Self::McpError { code, message },
            SdkError::Transport { message } => Self::Transport { message },
            SdkError::Serialization { message } => Self::Serialization { message },
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiClientConfig {
    pub base_url: String,
    pub token: Option<String>,
    pub mcp_path: Option<String>,
    pub timeout_ms: Option<u64>,
    pub default_headers: HashMap<String, String>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiProject {
    pub id: String,
    pub owner_id: String,
    pub name: String,
    pub created_at: i64,
    pub seq: u64,
    pub status: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiProjectsList {
    pub tier: String,
    pub projects: Vec<FfiProject>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiProjectApi {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub method: String,
    pub path: String,
    pub upstream_url: String,
    pub created_at: i64,
    pub seq: u64,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiMembership {
    pub project_id: String,
    pub user_id: String,
    pub role: String,
    pub created_at: i64,
    pub seq: u64,
    pub status: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiInviteSummary {
    pub id: String,
    pub project_id: String,
    pub email: String,
    pub invited_by: String,
    pub status: String,
    pub created_at: i64,
    pub expires_at: i64,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiCreatedInvite {
    pub invite: FfiInviteSummary,
    pub token: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiFlowResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body_text: String,
    pub body_json: Option<String>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiMcpTool {
    pub name: String,
    pub description: Option<String>,
    pub input_schema_json: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiMcpToolCallResult {
    pub content_json: String,
    pub is_error: bool,
    pub structured_content_json: Option<String>,
}

const fn tier_str(tier: Tier) -> &'static str {
    match tier {
        Tier::Free => "free",
        Tier::Premium => "premium",
        Tier::Ultra => "ultra",
    }
}

const fn project_status_str(status: ProjectStatus) -> &'static str {
    match status {
        ProjectStatus::Active => "active",
        ProjectStatus::RevokedByDowngrade => "revoked_by_downgrade",
    }
}

const fn role_str(role: Role) -> &'static str {
    match role {
        Role::Owner => "owner",
        Role::Member => "member",
    }
}

const fn membership_status_str(status: MembershipStatus) -> &'static str {
    match status {
        MembershipStatus::Active => "active",
        MembershipStatus::RevokedByDowngrade => "revoked_by_downgrade",
        MembershipStatus::RevokedByOwner => "revoked_by_owner",
    }
}

const fn invite_status_str(status: InviteStatus) -> &'static str {
    match status {
        InviteStatus::Pending => "pending",
        InviteStatus::Accepted => "accepted",
        InviteStatus::Declined => "declined",
        InviteStatus::Revoked => "revoked",
        InviteStatus::Expired => "expired",
    }
}

impl From<super_api_sdk::Project> for FfiProject {
    fn from(p: super_api_sdk::Project) -> Self {
        Self {
            id: p.id,
            owner_id: p.owner_id,
            name: p.name,
            created_at: p.created_at,
            seq: p.seq,
            status: project_status_str(p.status).to_owned(),
        }
    }
}

impl From<super_api_sdk::ProjectApi> for FfiProjectApi {
    fn from(a: super_api_sdk::ProjectApi) -> Self {
        Self {
            id: a.id,
            project_id: a.project_id,
            name: a.name,
            method: a.method,
            path: a.path,
            upstream_url: a.upstream_url,
            created_at: a.created_at,
            seq: a.seq,
        }
    }
}

impl From<super_api_sdk::Membership> for FfiMembership {
    fn from(m: super_api_sdk::Membership) -> Self {
        Self {
            project_id: m.project_id,
            user_id: m.user_id,
            role: role_str(m.role).to_owned(),
            created_at: m.created_at,
            seq: m.seq,
            status: membership_status_str(m.status).to_owned(),
        }
    }
}

impl From<super_api_sdk::InviteSummary> for FfiInviteSummary {
    fn from(i: super_api_sdk::InviteSummary) -> Self {
        Self {
            id: i.id,
            project_id: i.project_id,
            email: i.email,
            invited_by: i.invited_by,
            status: invite_status_str(i.status).to_owned(),
            created_at: i.created_at,
            expires_at: i.expires_at,
        }
    }
}

/// Thread-safe UniFFI client handle exposing all `super-api` control-plane, data-plane, and MCP
/// operations to Kotlin, Python, and Ruby.
#[derive(uniffi::Object)]
pub struct SuperApiFfiClient {
    inner: Mutex<BlockingSuperApiClient>,
}

impl SuperApiFfiClient {
    fn lock_client(&self) -> std::sync::MutexGuard<'_, BlockingSuperApiClient> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[uniffi::export]
impl SuperApiFfiClient {
    #[uniffi::constructor]
    pub fn new(config: FfiClientConfig) -> Result<Self, FfiSdkError> {
        let mut core_cfg = ClientConfig::new(config.base_url);
        core_cfg.token = config.token;
        core_cfg.mcp_path = config.mcp_path;
        core_cfg.timeout_ms = config.timeout_ms;
        core_cfg.default_headers = config.default_headers.into_iter().collect();
        let client = BlockingSuperApiClient::new(core_cfg)?;
        Ok(Self {
            inner: Mutex::new(client),
        })
    }

    pub fn list_projects(&self) -> Result<FfiProjectsList, FfiSdkError> {
        let list = self.lock_client().list_projects()?;
        Ok(FfiProjectsList {
            tier: tier_str(list.tier).to_owned(),
            projects: list.projects.into_iter().map(FfiProject::from).collect(),
        })
    }

    pub fn create_project(
        &self,
        name: String,
        id: Option<String>,
    ) -> Result<FfiProject, FfiSdkError> {
        let project = self
            .lock_client()
            .create_project(&CreateProjectRequest { id, name })?;
        Ok(FfiProject::from(project))
    }

    pub fn get_project(&self, project_id: String) -> Result<FfiProject, FfiSdkError> {
        Ok(FfiProject::from(
            self.lock_client().get_project(&project_id)?,
        ))
    }

    pub fn list_project_apis(&self, project_id: String) -> Result<Vec<FfiProjectApi>, FfiSdkError> {
        let apis = self.lock_client().list_project_apis(&project_id)?;
        Ok(apis.into_iter().map(FfiProjectApi::from).collect())
    }

    pub fn create_project_api(
        &self,
        project_id: String,
        name: String,
        method: String,
        path: String,
        upstream_url: String,
        id: Option<String>,
    ) -> Result<FfiProjectApi, FfiSdkError> {
        let api = self.lock_client().create_project_api(
            &project_id,
            &CreateProjectApiRequest {
                id,
                name,
                method,
                path,
                upstream_url,
            },
        )?;
        Ok(FfiProjectApi::from(api))
    }

    pub fn get_project_api(
        &self,
        project_id: String,
        api_id: String,
    ) -> Result<FfiProjectApi, FfiSdkError> {
        Ok(FfiProjectApi::from(
            self.lock_client().get_project_api(&project_id, &api_id)?,
        ))
    }

    pub fn list_project_invites(
        &self,
        project_id: String,
    ) -> Result<Vec<FfiInviteSummary>, FfiSdkError> {
        let invites = self.lock_client().list_project_invites(&project_id)?;
        Ok(invites.into_iter().map(FfiInviteSummary::from).collect())
    }

    pub fn create_invite(
        &self,
        project_id: String,
        email: String,
    ) -> Result<FfiCreatedInvite, FfiSdkError> {
        let created = self.lock_client().create_invite(&project_id, &email)?;
        Ok(FfiCreatedInvite {
            invite: FfiInviteSummary::from(created.invite),
            token: created.token,
        })
    }

    pub fn revoke_invite(
        &self,
        project_id: String,
        invite_id: String,
    ) -> Result<FfiInviteSummary, FfiSdkError> {
        Ok(FfiInviteSummary::from(
            self.lock_client().revoke_invite(&project_id, &invite_id)?,
        ))
    }

    pub fn revoke_member(
        &self,
        project_id: String,
        user_id: String,
    ) -> Result<FfiMembership, FfiSdkError> {
        Ok(FfiMembership::from(
            self.lock_client().revoke_member(&project_id, &user_id)?,
        ))
    }

    pub fn accept_invite(&self, token: String) -> Result<FfiMembership, FfiSdkError> {
        Ok(FfiMembership::from(
            self.lock_client().accept_invite(&token)?,
        ))
    }

    pub fn decline_invite(&self, token: String) -> Result<FfiInviteSummary, FfiSdkError> {
        Ok(FfiInviteSummary::from(
            self.lock_client().decline_invite(&token)?,
        ))
    }

    pub fn invoke_flow(
        &self,
        method: String,
        path: String,
        query: HashMap<String, String>,
        headers: HashMap<String, String>,
        body_json: Option<String>,
    ) -> Result<FfiFlowResponse, FfiSdkError> {
        let parsed_body = match body_json {
            Some(raw) if !raw.trim().is_empty() => {
                Some(serde_json::from_str::<Value>(&raw).map_err(|err| {
                    FfiSdkError::Serialization {
                        message: format!("invalid flow body JSON: {err}"),
                    }
                })?)
            }
            _ => None,
        };
        let resp = self.lock_client().invoke_flow(&FlowRequest {
            method,
            path,
            query: query.into_iter().collect(),
            headers: headers.into_iter().collect(),
            body: parsed_body,
        })?;
        Ok(FfiFlowResponse {
            status: resp.status,
            headers: resp.headers.into_iter().collect(),
            body_text: resp.body_text,
            body_json: resp.body_json.and_then(|v| serde_json::to_string(&v).ok()),
        })
    }

    pub fn mcp_initialize(
        &self,
        client_name: String,
        client_version: String,
    ) -> Result<String, FfiSdkError> {
        let init = self
            .lock_client()
            .mcp_initialize(&client_name, &client_version)?;
        serde_json::to_string(&init).map_err(|err| FfiSdkError::Serialization {
            message: err.to_string(),
        })
    }

    pub fn mcp_list_tools(&self) -> Result<Vec<FfiMcpTool>, FfiSdkError> {
        let tools = self.lock_client().mcp_list_tools()?;
        Ok(tools
            .into_iter()
            .map(|t| FfiMcpTool {
                name: t.name,
                description: t.description,
                input_schema_json: serde_json::to_string(&t.input_schema)
                    .unwrap_or_else(|_| String::from("{}")),
            })
            .collect())
    }

    pub fn mcp_call_tool(
        &self,
        tool_name: String,
        arguments_json: Option<String>,
    ) -> Result<FfiMcpToolCallResult, FfiSdkError> {
        let args = match arguments_json {
            Some(raw) if !raw.trim().is_empty() => {
                serde_json::from_str::<Value>(&raw).map_err(|err| FfiSdkError::Serialization {
                    message: format!("invalid MCP arguments JSON: {err}"),
                })?
            }
            _ => json!({}),
        };
        let result = self.lock_client().mcp_call_tool(&tool_name, args)?;
        Ok(FfiMcpToolCallResult {
            content_json: serde_json::to_string(&result.content)
                .unwrap_or_else(|_| String::from("[]")),
            is_error: result.is_error,
            structured_content_json: result
                .structured_content
                .and_then(|v| serde_json::to_string(&v).ok()),
        })
    }
}
