//! C-ABI JSON bridge sharing the compiled `libsuper_api_sdk_ffi` binary with Go (`CGo`).

#![allow(unsafe_code)]

use std::collections::BTreeMap;
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::ptr;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use super_api_sdk::{
    BlockingSuperApiClient, ClientConfig, CreateProjectApiRequest, CreateProjectRequest,
    FlowRequest, SdkError,
};

/// Opaque client handle owned by C / Go callers.
pub struct SuperApiCClient {
    inner: BlockingSuperApiClient,
}

#[derive(Serialize)]
struct CResponseEnvelope<T: Serialize> {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<SdkError>,
}

fn to_c_json<T: Serialize>(result: Result<T, SdkError>) -> *mut c_char {
    let envelope = match result {
        Ok(data) => CResponseEnvelope {
            ok: true,
            data: Some(data),
            error: None,
        },
        Err(err) => CResponseEnvelope {
            ok: false,
            data: None,
            error: Some(err),
        },
    };
    let encoded = serde_json::to_string(&envelope).unwrap_or_else(|_| {
        String::from(
            r#"{"ok":false,"error":{"kind":"serialization","message":"failed to serialize FFI response"}}"#,
        )
    });
    match CString::new(encoded) {
        Ok(cstr) => cstr.into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

unsafe fn read_c_str(ptr: *const c_char) -> Result<String, SdkError> {
    if ptr.is_null() {
        return Err(SdkError::InvalidConfig {
            message: String::from("null C string pointer"),
        });
    }
    let slice = unsafe { CStr::from_ptr(ptr) };
    slice
        .to_str()
        .map(str::to_owned)
        .map_err(|err| SdkError::InvalidConfig {
            message: format!("invalid UTF-8 C string: {err}"),
        })
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum CCommand {
    ListProjects,
    CreateProject {
        id: Option<String>,
        name: String,
    },
    GetProject {
        project_id: String,
    },
    ListProjectApis {
        project_id: String,
    },
    CreateProjectApi {
        project_id: String,
        id: Option<String>,
        name: String,
        method: String,
        path: String,
        upstream_url: String,
    },
    GetProjectApi {
        project_id: String,
        api_id: String,
    },
    ListProjectInvites {
        project_id: String,
    },
    CreateInvite {
        project_id: String,
        email: String,
    },
    RevokeInvite {
        project_id: String,
        invite_id: String,
    },
    RevokeMember {
        project_id: String,
        user_id: String,
    },
    AcceptInvite {
        token: String,
    },
    DeclineInvite {
        token: String,
    },
    InvokeFlow {
        method: String,
        path: String,
        #[serde(default)]
        query: Option<BTreeMap<String, String>>,
        #[serde(default)]
        headers: Option<BTreeMap<String, String>>,
        #[serde(default)]
        body: Option<Value>,
    },
    McpInitialize {
        client_name: String,
        client_version: String,
    },
    McpListTools,
    McpCallTool {
        tool_name: String,
        #[serde(default)]
        arguments: Value,
    },
}

/// Allocates a new [`SuperApiCClient`] from a JSON-encoded [`ClientConfig`].
///
/// On error, returns `NULL` and writes a JSON [`SdkError`] into `*err_out` (when non-null),
/// which the caller must release with [`super_api_string_free`].
///
/// # Safety
///
/// `config_json` must be a valid NUL-terminated UTF-8 C string. If `err_out` is non-null, it must
/// point to writable memory aligned for `*mut c_char`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn super_api_client_new(
    config_json: *const c_char,
    err_out: *mut *mut c_char,
) -> *mut SuperApiCClient {
    let parsed: Result<SuperApiCClient, SdkError> = (|| {
        let raw = unsafe { read_c_str(config_json)? };
        let cfg: ClientConfig =
            serde_json::from_str(&raw).map_err(|err| SdkError::InvalidConfig {
                message: format!("invalid ClientConfig JSON: {err}"),
            })?;
        let inner = BlockingSuperApiClient::new(cfg)?;
        Ok(SuperApiCClient { inner })
    })();

    match parsed {
        Ok(client) => Box::into_raw(Box::new(client)),
        Err(err) => {
            if !err_out.is_null() {
                let encoded = to_c_json::<Value>(Err(err));
                unsafe { *err_out = encoded };
            }
            ptr::null_mut()
        }
    }
}

/// Frees a [`SuperApiCClient`] allocated by [`super_api_client_new`].
///
/// # Safety
///
/// `client` must be either null or a pointer previously returned by [`super_api_client_new`] that
/// has not already been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn super_api_client_free(client: *mut SuperApiCClient) {
    if !client.is_null() {
        drop(unsafe { Box::from_raw(client) });
    }
}

/// Executes a JSON-encoded SDK command against `client` and returns a heap-allocated JSON
/// response envelope that the caller must free via [`super_api_string_free`].
///
/// # Safety
///
/// `client` must be a valid live pointer returned by [`super_api_client_new`], and
/// `command_json` must be a valid NUL-terminated UTF-8 C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn super_api_dispatch_json(
    client: *const SuperApiCClient,
    command_json: *const c_char,
) -> *mut c_char {
    if client.is_null() {
        return to_c_json::<Value>(Err(SdkError::InvalidConfig {
            message: String::from("null client handle"),
        }));
    }
    let client_ref = unsafe { &*client };
    let result: Result<Value, SdkError> = (|| {
        let raw = unsafe { read_c_str(command_json)? };
        let cmd: CCommand = serde_json::from_str(&raw).map_err(|err| SdkError::InvalidConfig {
            message: format!("invalid command JSON: {err}"),
        })?;
        match cmd {
            CCommand::ListProjects => serde_json::to_value(client_ref.inner.list_projects()?),
            CCommand::CreateProject { id, name } => serde_json::to_value(
                client_ref
                    .inner
                    .create_project(&CreateProjectRequest { id, name })?,
            ),
            CCommand::GetProject { project_id } => {
                serde_json::to_value(client_ref.inner.get_project(&project_id)?)
            }
            CCommand::ListProjectApis { project_id } => {
                serde_json::to_value(client_ref.inner.list_project_apis(&project_id)?)
            }
            CCommand::CreateProjectApi {
                project_id,
                id,
                name,
                method,
                path,
                upstream_url,
            } => serde_json::to_value(client_ref.inner.create_project_api(
                &project_id,
                &CreateProjectApiRequest {
                    id,
                    name,
                    method,
                    path,
                    upstream_url,
                },
            )?),
            CCommand::GetProjectApi { project_id, api_id } => {
                serde_json::to_value(client_ref.inner.get_project_api(&project_id, &api_id)?)
            }
            CCommand::ListProjectInvites { project_id } => {
                serde_json::to_value(client_ref.inner.list_project_invites(&project_id)?)
            }
            CCommand::CreateInvite { project_id, email } => {
                serde_json::to_value(client_ref.inner.create_invite(&project_id, &email)?)
            }
            CCommand::RevokeInvite {
                project_id,
                invite_id,
            } => serde_json::to_value(client_ref.inner.revoke_invite(&project_id, &invite_id)?),
            CCommand::RevokeMember {
                project_id,
                user_id,
            } => serde_json::to_value(client_ref.inner.revoke_member(&project_id, &user_id)?),
            CCommand::AcceptInvite { token } => {
                serde_json::to_value(client_ref.inner.accept_invite(&token)?)
            }
            CCommand::DeclineInvite { token } => {
                serde_json::to_value(client_ref.inner.decline_invite(&token)?)
            }
            CCommand::InvokeFlow {
                method,
                path,
                query,
                headers,
                body,
            } => serde_json::to_value(client_ref.inner.invoke_flow(&FlowRequest {
                method,
                path,
                query: query.unwrap_or_default(),
                headers: headers.unwrap_or_default(),
                body,
            })?),
            CCommand::McpInitialize {
                client_name,
                client_version,
            } => serde_json::to_value(
                client_ref
                    .inner
                    .mcp_initialize(&client_name, &client_version)?,
            ),
            CCommand::McpListTools => serde_json::to_value(client_ref.inner.mcp_list_tools()?),
            CCommand::McpCallTool {
                tool_name,
                arguments,
            } => serde_json::to_value(client_ref.inner.mcp_call_tool(
                &tool_name,
                if arguments.is_null() {
                    json!({})
                } else {
                    arguments
                },
            )?),
        }
        .map_err(|err| SdkError::Serialization {
            message: err.to_string(),
        })
    })();

    to_c_json(result)
}

/// Frees a C string previously returned by [`super_api_client_new`] or
/// [`super_api_dispatch_json`].
///
/// # Safety
///
/// `ptr` must be either null or a pointer previously returned by this library that has not
/// already been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn super_api_string_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop(unsafe { CString::from_raw(ptr) });
    }
}
