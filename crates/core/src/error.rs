//! Typed SDK error hierarchy mirroring `super-api`'s RFC 9457 Problem Details,
//! RFC 9728 `WWW-Authenticate` Bearer challenges, and `super-api-policy-engine` [`DenyReason`]s.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

/// Stable machine-readable policy denial reasons returned by `super-api` on `403 Forbidden`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DenyReason {
    NotMember,
    NotProjectOwner,
    MembershipRevoked,
    ProjectRevokedByDowngrade,
    ProjectLimitReached,
    InvitesDisabledOnFreeTier,
    MemberLimitReached,
    UnverifiedEmail,
    InviteEmailMismatch,
    InvalidInviteToken,
    InviteExpired,
    InviteAlreadyUsed,
    InviteRevoked,
    InviteDeclined,
    AlreadyProjectMember,
    InviteAlreadyPending,
    ForbiddenOrigin,
    /// Forward-compatible fallback for newer server reason codes.
    #[serde(untagged)]
    Other(String),
}

impl DenyReason {
    /// Parses a snake_case server reason string into [`DenyReason`].
    #[must_use]
    pub fn from_code(code: &str) -> Self {
        match code {
            "not_member" => Self::NotMember,
            "not_project_owner" => Self::NotProjectOwner,
            "membership_revoked" => Self::MembershipRevoked,
            "project_revoked_by_downgrade" => Self::ProjectRevokedByDowngrade,
            "project_limit_reached" => Self::ProjectLimitReached,
            "invites_disabled_on_free_tier" => Self::InvitesDisabledOnFreeTier,
            "member_limit_reached" => Self::MemberLimitReached,
            "unverified_email" => Self::UnverifiedEmail,
            "invite_email_mismatch" => Self::InviteEmailMismatch,
            "invalid_invite_token" => Self::InvalidInviteToken,
            "invite_expired" => Self::InviteExpired,
            "invite_already_used" => Self::InviteAlreadyUsed,
            "invite_revoked" => Self::InviteRevoked,
            "invite_declined" => Self::InviteDeclined,
            "already_project_member" => Self::AlreadyProjectMember,
            "invite_already_pending" => Self::InviteAlreadyPending,
            "forbidden_origin" => Self::ForbiddenOrigin,
            other => Self::Other(other.to_owned()),
        }
    }

    /// Returns the canonical snake_case reason code string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::NotMember => "not_member",
            Self::NotProjectOwner => "not_project_owner",
            Self::MembershipRevoked => "membership_revoked",
            Self::ProjectRevokedByDowngrade => "project_revoked_by_downgrade",
            Self::ProjectLimitReached => "project_limit_reached",
            Self::InvitesDisabledOnFreeTier => "invites_disabled_on_free_tier",
            Self::MemberLimitReached => "member_limit_reached",
            Self::UnverifiedEmail => "unverified_email",
            Self::InviteEmailMismatch => "invite_email_mismatch",
            Self::InvalidInviteToken => "invalid_invite_token",
            Self::InviteExpired => "invite_expired",
            Self::InviteAlreadyUsed => "invite_already_used",
            Self::InviteRevoked => "invite_revoked",
            Self::InviteDeclined => "invite_declined",
            Self::AlreadyProjectMember => "already_project_member",
            Self::InviteAlreadyPending => "invite_already_pending",
            Self::ForbiddenOrigin => "forbidden_origin",
            Self::Other(code) => code.as_str(),
        }
    }
}

impl fmt::Display for DenyReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Parsed RFC 9457 Problem Details payload returned by `super-api`.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProblemDetails {
    #[serde(default, rename = "type")]
    pub problem_type: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub status: Option<u16>,
    #[serde(default)]
    pub detail: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub errors: Vec<String>,
}

/// Parsed RFC 6750 / RFC 9728 `WWW-Authenticate: Bearer ...` challenge parameters.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WwwAuthenticateChallenge {
    pub realm: Option<String>,
    pub error: Option<String>,
    pub error_description: Option<String>,
    pub scope: Option<String>,
    pub resource_metadata: Option<String>,
    pub params: BTreeMap<String, String>,
}

/// Unified SDK error returned across control-plane, data-plane, and MCP operations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SdkError {
    /// Invalid client configuration or caller arguments (for example, malformed base URL).
    InvalidConfig { message: String },
    /// `401 Unauthorized` with optional RFC 9728 `WWW-Authenticate` metadata.
    Unauthorized {
        message: String,
        challenge: Option<Box<WwwAuthenticateChallenge>>,
    },
    /// `403 Forbidden` with optional typed [`DenyReason`].
    Forbidden {
        reason: Option<DenyReason>,
        message: String,
    },
    /// `404 Not Found`.
    NotFound { message: String },
    /// `409 Conflict` (for example, duplicate project or API ID).
    Conflict { message: String },
    /// Other non-2xx HTTP error returned by the gateway.
    ApiError {
        status: u16,
        message: String,
        problem: Option<Box<ProblemDetails>>,
    },
    /// JSON-RPC 2.0 error returned by `/mcp`.
    McpError { code: i64, message: String },
    /// Network, TLS, timeout, or runtime transport failure.
    Transport { message: String },
    /// JSON encoding or decoding failure.
    Serialization { message: String },
}

impl SdkError {
    /// Returns a concise machine-readable error kind identifier.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::InvalidConfig { .. } => "invalid_config",
            Self::Unauthorized { .. } => "unauthorized",
            Self::Forbidden { .. } => "forbidden",
            Self::NotFound { .. } => "not_found",
            Self::Conflict { .. } => "conflict",
            Self::ApiError { .. } => "api_error",
            Self::McpError { .. } => "mcp_error",
            Self::Transport { .. } => "transport",
            Self::Serialization { .. } => "serialization",
        }
    }

    /// Returns the typed policy [`DenyReason`] if this error is a policy `403 Forbidden`.
    #[must_use]
    pub const fn deny_reason(&self) -> Option<&DenyReason> {
        match self {
            Self::Forbidden { reason, .. } => reason.as_ref(),
            _ => None,
        }
    }
}

impl fmt::Display for SdkError {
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
            Self::ApiError {
                status, message, ..
            } => write!(f, "api error ({status}): {message}"),
            Self::McpError { code, message } => write!(f, "mcp error ({code}): {message}"),
            Self::Transport { message } => write!(f, "transport error: {message}"),
            Self::Serialization { message } => write!(f, "serialization error: {message}"),
        }
    }
}

impl std::error::Error for SdkError {}
