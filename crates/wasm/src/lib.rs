//! Universal WebAssembly binding (`wasm-bindgen` + global `fetch`) backed by
//! `super-api-sdk`'s zero-I/O protocol layer. Works identically in Cloudflare Workers,
//! browsers, Node.js 22+, and Bun.

use std::collections::BTreeMap;

use js_sys::{Array, Function, Promise, Reflect, Uint8Array};
use serde_json::{Value, json};
use super_api_sdk::protocol::{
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
use super_api_sdk::{
    ClientConfig, CreateInviteRequest, CreateProjectApiRequest, CreateProjectRequest, FlowRequest,
    InviteTokenRequest, SdkError,
};
use wasm_bindgen::JsCast as _;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

fn to_js_error(err: SdkError) -> JsValue {
    let encoded = serde_json::to_string(&err).unwrap_or_else(|_| err.to_string());
    JsValue::from_str(&encoded)
}

fn to_json_result<T: serde::Serialize>(val: Result<T, SdkError>) -> Result<String, JsValue> {
    let inner = val.map_err(to_js_error)?;
    serde_json::to_string(&inner).map_err(|err| {
        to_js_error(SdkError::Serialization {
            message: err.to_string(),
        })
    })
}

async fn execute_fetch(spec: HttpRequestSpec) -> Result<HttpResponseData, SdkError> {
    let global = js_sys::global();
    let fetch_val =
        Reflect::get(&global, &JsValue::from_str("fetch")).map_err(|_| SdkError::Transport {
            message: String::from("global `fetch` is unavailable in this JS runtime"),
        })?;
    let fetch_fn: Function = fetch_val.dyn_into().map_err(|_| SdkError::Transport {
        message: String::from("global `fetch` is not callable"),
    })?;

    let js_headers = web_sys::Headers::new().map_err(|err| SdkError::Transport {
        message: format!("failed to create Headers: {err:?}"),
    })?;
    for (k, v) in &spec.headers {
        js_headers.set(k, v).map_err(|err| SdkError::Transport {
            message: format!("failed to set header `{k}`: {err:?}"),
        })?;
    }

    let init = web_sys::RequestInit::new();
    init.set_method(&spec.method);
    init.set_headers(&js_headers);
    if let Some(body_bytes) = spec.body {
        let array = Uint8Array::from(body_bytes.as_slice());
        init.set_body(&array.into());
    }

    let args = Array::of2(&JsValue::from_str(&spec.url), &init.into());
    let promise_val =
        Reflect::apply(&fetch_fn, &global, &args).map_err(|err| SdkError::Transport {
            message: format!("fetch invocation failed: {err:?}"),
        })?;
    let promise: Promise = Promise::resolve(&promise_val);
    let resp_val = JsFuture::from(promise)
        .await
        .map_err(|err| SdkError::Transport {
            message: format!("fetch rejected: {err:?}"),
        })?;
    let resp: web_sys::Response = resp_val.dyn_into().map_err(|_| SdkError::Transport {
        message: String::from("fetch resolved to a non-Response object"),
    })?;

    let status = resp.status();
    let mut headers = BTreeMap::new();
    if let Ok(iter) = js_sys::try_iter(&resp.headers())
        && let Some(entries) = iter
    {
        for entry in entries.flatten() {
            if let Ok(pair) = entry.dyn_into::<Array>()
                && pair.length() >= 2
                && let (Some(k), Some(v)) = (pair.get(0).as_string(), pair.get(1).as_string())
            {
                headers.insert(k.to_ascii_lowercase(), v);
            }
        }
    }

    let buf_promise = resp.array_buffer().map_err(|err| SdkError::Transport {
        message: format!("failed to read response body: {err:?}"),
    })?;
    let buf_val = JsFuture::from(buf_promise)
        .await
        .map_err(|err| SdkError::Transport {
            message: format!("response arrayBuffer rejected: {err:?}"),
        })?;
    let body = Uint8Array::new(&buf_val).to_vec();

    Ok(HttpResponseData {
        status,
        headers,
        body,
    })
}

/// Wasm client exported to TypeScript/JavaScript runtimes.
#[wasm_bindgen]
pub struct SuperApiWasmClient {
    config: NormalizedConfig,
}

#[wasm_bindgen]
impl SuperApiWasmClient {
    #[wasm_bindgen(constructor)]
    pub fn new(config_json: &str) -> Result<Self, JsValue> {
        let cfg: ClientConfig = serde_json::from_str(config_json).map_err(|err| {
            to_js_error(SdkError::InvalidConfig {
                message: format!("invalid ClientConfig JSON: {err}"),
            })
        })?;
        let config = NormalizedConfig::try_from_config(&cfg).map_err(to_js_error)?;
        Ok(Self { config })
    }

    #[wasm_bindgen(js_name = listProjects)]
    pub async fn list_projects(&self) -> Result<String, JsValue> {
        let spec = build_list_projects_request(&self.config).map_err(to_js_error)?;
        let resp = execute_fetch(spec).await.map_err(to_js_error)?;
        to_json_result(decode_projects_list(&resp))
    }

    #[wasm_bindgen(js_name = createProject)]
    pub async fn create_project(
        &self,
        name: String,
        id: Option<String>,
    ) -> Result<String, JsValue> {
        let spec = build_create_project_request(&self.config, &CreateProjectRequest { id, name })
            .map_err(to_js_error)?;
        let resp = execute_fetch(spec).await.map_err(to_js_error)?;
        to_json_result(decode_project_envelope(&resp))
    }

    #[wasm_bindgen(js_name = getProject)]
    pub async fn get_project(&self, project_id: String) -> Result<String, JsValue> {
        let spec = build_get_project_request(&self.config, &project_id).map_err(to_js_error)?;
        let resp = execute_fetch(spec).await.map_err(to_js_error)?;
        to_json_result(decode_project_envelope(&resp))
    }

    #[wasm_bindgen(js_name = listProjectApis)]
    pub async fn list_project_apis(&self, project_id: String) -> Result<String, JsValue> {
        let spec =
            build_list_project_apis_request(&self.config, &project_id).map_err(to_js_error)?;
        let resp = execute_fetch(spec).await.map_err(to_js_error)?;
        to_json_result(decode_apis_envelope(&resp))
    }

    #[wasm_bindgen(js_name = createProjectApi)]
    pub async fn create_project_api(
        &self,
        project_id: String,
        request_json: String,
    ) -> Result<String, JsValue> {
        let req: CreateProjectApiRequest = serde_json::from_str(&request_json).map_err(|err| {
            to_js_error(SdkError::InvalidConfig {
                message: format!("invalid CreateProjectApiRequest JSON: {err}"),
            })
        })?;
        let spec = build_create_project_api_request(&self.config, &project_id, &req)
            .map_err(to_js_error)?;
        let resp = execute_fetch(spec).await.map_err(to_js_error)?;
        to_json_result(decode_api_envelope(&resp))
    }

    #[wasm_bindgen(js_name = getProjectApi)]
    pub async fn get_project_api(
        &self,
        project_id: String,
        api_id: String,
    ) -> Result<String, JsValue> {
        let spec = build_get_project_api_request(&self.config, &project_id, &api_id)
            .map_err(to_js_error)?;
        let resp = execute_fetch(spec).await.map_err(to_js_error)?;
        to_json_result(decode_api_envelope(&resp))
    }

    #[wasm_bindgen(js_name = listProjectInvites)]
    pub async fn list_project_invites(&self, project_id: String) -> Result<String, JsValue> {
        let spec =
            build_list_project_invites_request(&self.config, &project_id).map_err(to_js_error)?;
        let resp = execute_fetch(spec).await.map_err(to_js_error)?;
        to_json_result(decode_invites_envelope(&resp))
    }

    #[wasm_bindgen(js_name = createInvite)]
    pub async fn create_invite(
        &self,
        project_id: String,
        email: String,
    ) -> Result<String, JsValue> {
        let spec =
            build_create_invite_request(&self.config, &project_id, &CreateInviteRequest { email })
                .map_err(to_js_error)?;
        let resp = execute_fetch(spec).await.map_err(to_js_error)?;
        to_json_result(decode_created_invite(&resp))
    }

    #[wasm_bindgen(js_name = revokeInvite)]
    pub async fn revoke_invite(
        &self,
        project_id: String,
        invite_id: String,
    ) -> Result<String, JsValue> {
        let spec = build_revoke_invite_request(&self.config, &project_id, &invite_id)
            .map_err(to_js_error)?;
        let resp = execute_fetch(spec).await.map_err(to_js_error)?;
        to_json_result(decode_invite_envelope(&resp))
    }

    #[wasm_bindgen(js_name = revokeMember)]
    pub async fn revoke_member(
        &self,
        project_id: String,
        user_id: String,
    ) -> Result<String, JsValue> {
        let spec = build_revoke_member_request(&self.config, &project_id, &user_id)
            .map_err(to_js_error)?;
        let resp = execute_fetch(spec).await.map_err(to_js_error)?;
        to_json_result(decode_membership_envelope(&resp))
    }

    #[wasm_bindgen(js_name = acceptInvite)]
    pub async fn accept_invite(&self, token: String) -> Result<String, JsValue> {
        let spec = build_accept_invite_request(&self.config, &InviteTokenRequest { token })
            .map_err(to_js_error)?;
        let resp = execute_fetch(spec).await.map_err(to_js_error)?;
        to_json_result(decode_membership_envelope(&resp))
    }

    #[wasm_bindgen(js_name = declineInvite)]
    pub async fn decline_invite(&self, token: String) -> Result<String, JsValue> {
        let spec = build_decline_invite_request(&self.config, &InviteTokenRequest { token })
            .map_err(to_js_error)?;
        let resp = execute_fetch(spec).await.map_err(to_js_error)?;
        to_json_result(decode_invite_envelope(&resp))
    }

    #[wasm_bindgen(js_name = invokeFlow)]
    pub async fn invoke_flow(&self, request_json: String) -> Result<String, JsValue> {
        let req: FlowRequest = serde_json::from_str(&request_json).map_err(|err| {
            to_js_error(SdkError::InvalidConfig {
                message: format!("invalid FlowRequest JSON: {err}"),
            })
        })?;
        let spec = build_flow_request(&self.config, &req).map_err(to_js_error)?;
        let resp = execute_fetch(spec).await.map_err(to_js_error)?;
        to_json_result(decode_flow_response(&resp))
    }

    #[wasm_bindgen(js_name = mcpInitialize)]
    pub async fn mcp_initialize(
        &self,
        client_name: String,
        client_version: String,
    ) -> Result<String, JsValue> {
        let spec = build_mcp_initialize_request(&self.config, &client_name, &client_version)
            .map_err(to_js_error)?;
        let resp = execute_fetch(spec).await.map_err(to_js_error)?;
        to_json_result(decode_mcp_initialize(&resp))
    }

    #[wasm_bindgen(js_name = mcpListTools)]
    pub async fn mcp_list_tools(&self) -> Result<String, JsValue> {
        let spec = build_mcp_list_tools_request(&self.config).map_err(to_js_error)?;
        let resp = execute_fetch(spec).await.map_err(to_js_error)?;
        to_json_result(decode_mcp_list_tools(&resp))
    }

    #[wasm_bindgen(js_name = mcpCallTool)]
    pub async fn mcp_call_tool(
        &self,
        tool_name: String,
        arguments_json: Option<String>,
    ) -> Result<String, JsValue> {
        let args = match arguments_json {
            Some(raw) if !raw.trim().is_empty() => {
                serde_json::from_str::<Value>(&raw).map_err(|err| {
                    to_js_error(SdkError::Serialization {
                        message: format!("invalid MCP arguments JSON: {err}"),
                    })
                })?
            }
            _ => json!({}),
        };
        let spec =
            build_mcp_call_tool_request(&self.config, &tool_name, args).map_err(to_js_error)?;
        let resp = execute_fetch(spec).await.map_err(to_js_error)?;
        to_json_result(decode_mcp_call_tool(&resp))
    }
}
