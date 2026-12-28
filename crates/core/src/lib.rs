//! Shared Rust core SDK for `super-api`.
//!
//! Provides both:
//! - A **zero-I/O protocol, type, and error layer** (`error`, `types`, `protocol`) that compiles
//!   identically for native targets and `wasm32-unknown-unknown`.
//! - Native async ([`SuperApiClient`]) and blocking ([`BlockingSuperApiClient`]) HTTP clients
//!   behind the `native` feature (enabled by default).

#![forbid(unsafe_code)]

#[cfg(feature = "native")]
pub mod client;
pub mod error;
pub mod protocol;
pub mod types;

#[cfg(feature = "native")]
pub use crate::client::{BlockingSuperApiClient, SuperApiClient};
pub use crate::error::{DenyReason, ProblemDetails, SdkError, WwwAuthenticateChallenge};
pub use crate::protocol::{
    DEFAULT_MCP_PATH, DEFAULT_MCP_PROTOCOL_VERSION, HttpRequestSpec, HttpResponseData,
};
pub use crate::types::{
    ClientConfig, CreateInviteRequest, CreateProjectApiRequest, CreateProjectRequest,
    CreatedInvite, FlowRequest, FlowResponse, InviteStatus, InviteSummary, InviteTokenRequest,
    McpInitializeResult, McpTool, McpToolCallResult, Membership, MembershipStatus, Project,
    ProjectApi, ProjectStatus, ProjectsList, Role, Tier,
};
