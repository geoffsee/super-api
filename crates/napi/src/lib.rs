//! NAPI-RS native Node.js / Bun binding over [`super_api_sdk::SuperApiClient`].

use napi::bindgen_prelude::*;
use napi_derive::napi;
use serde_json::{Value, json};
use super_api_sdk::{
    ClientConfig, CreateProjectApiRequest, CreateProjectRequest, FlowRequest, SdkError,
    SuperApiClient,
};

fn to_napi_error(err: SdkError) -> Error {
    let encoded = serde_json::to_string(&err).unwrap_or_else(|_| err.to_string());
    Error::new(Status::GenericFailure, encoded)
}

fn to_json_string<T: serde::Serialize>(val: &T) -> Result<String> {
    serde_json::to_string(val).map_err(|err| Error::new(Status::GenericFailure, err.to_string()))
}

#[napi]
pub struct SuperApiNativeClient {
    inner: SuperApiClient,
}

#[napi]
impl SuperApiNativeClient {
    #[napi(constructor)]
    pub fn new(config_json: String) -> Result<Self> {
        let cfg: ClientConfig = serde_json::from_str(&config_json).map_err(|err| {
            to_napi_error(SdkError::InvalidConfig {
                message: format!("invalid ClientConfig JSON: {err}"),
            })
        })?;
        let inner = SuperApiClient::new(cfg).map_err(to_napi_error)?;
        Ok(Self { inner })
    }

    #[napi]
    pub async fn list_projects(&self) -> Result<String> {
        let res = self.inner.list_projects().await.map_err(to_napi_error)?;
        to_json_string(&res)
    }

    #[napi]
    pub async fn create_project(&self, name: String, id: Option<String>) -> Result<String> {
        let res = self
            .inner
            .create_project(&CreateProjectRequest { id, name })
            .await
            .map_err(to_napi_error)?;
        to_json_string(&res)
    }

    #[napi]
    pub async fn get_project(&self, project_id: String) -> Result<String> {
        let res = self
            .inner
            .get_project(&project_id)
            .await
            .map_err(to_napi_error)?;
        to_json_string(&res)
    }

    #[napi]
    pub async fn list_project_apis(&self, project_id: String) -> Result<String> {
        let res = self
            .inner
            .list_project_apis(&project_id)
            .await
            .map_err(to_napi_error)?;
        to_json_string(&res)
    }

    #[napi]
    pub async fn create_project_api(
        &self,
        project_id: String,
        request_json: String,
    ) -> Result<String> {
        let req: CreateProjectApiRequest = serde_json::from_str(&request_json).map_err(|err| {
            to_napi_error(SdkError::InvalidConfig {
                message: format!("invalid CreateProjectApiRequest JSON: {err}"),
            })
        })?;
        let res = self
            .inner
            .create_project_api(&project_id, &req)
            .await
            .map_err(to_napi_error)?;
        to_json_string(&res)
    }

    #[napi]
    pub async fn get_project_api(&self, project_id: String, api_id: String) -> Result<String> {
        let res = self
            .inner
            .get_project_api(&project_id, &api_id)
            .await
            .map_err(to_napi_error)?;
        to_json_string(&res)
    }

    #[napi]
    pub async fn list_project_invites(&self, project_id: String) -> Result<String> {
        let res = self
            .inner
            .list_project_invites(&project_id)
            .await
            .map_err(to_napi_error)?;
        to_json_string(&res)
    }

    #[napi]
    pub async fn create_invite(&self, project_id: String, email: String) -> Result<String> {
        let res = self
            .inner
            .create_invite(&project_id, &email)
            .await
            .map_err(to_napi_error)?;
        to_json_string(&res)
    }

    #[napi]
    pub async fn revoke_invite(&self, project_id: String, invite_id: String) -> Result<String> {
        let res = self
            .inner
            .revoke_invite(&project_id, &invite_id)
            .await
            .map_err(to_napi_error)?;
        to_json_string(&res)
    }

    #[napi]
    pub async fn revoke_member(&self, project_id: String, user_id: String) -> Result<String> {
        let res = self
            .inner
            .revoke_member(&project_id, &user_id)
            .await
            .map_err(to_napi_error)?;
        to_json_string(&res)
    }

    #[napi]
    pub async fn accept_invite(&self, token: String) -> Result<String> {
        let res = self
            .inner
            .accept_invite(&token)
            .await
            .map_err(to_napi_error)?;
        to_json_string(&res)
    }

    #[napi]
    pub async fn decline_invite(&self, token: String) -> Result<String> {
        let res = self
            .inner
            .decline_invite(&token)
            .await
            .map_err(to_napi_error)?;
        to_json_string(&res)
    }

    #[napi]
    pub async fn invoke_flow(&self, request_json: String) -> Result<String> {
        let req: FlowRequest = serde_json::from_str(&request_json).map_err(|err| {
            to_napi_error(SdkError::InvalidConfig {
                message: format!("invalid FlowRequest JSON: {err}"),
            })
        })?;
        let res = self.inner.invoke_flow(&req).await.map_err(to_napi_error)?;
        to_json_string(&res)
    }

    #[napi]
    pub async fn mcp_initialize(
        &self,
        client_name: String,
        client_version: String,
    ) -> Result<String> {
        let res = self
            .inner
            .mcp_initialize(&client_name, &client_version)
            .await
            .map_err(to_napi_error)?;
        to_json_string(&res)
    }

    #[napi]
    pub async fn mcp_list_tools(&self) -> Result<String> {
        let res = self.inner.mcp_list_tools().await.map_err(to_napi_error)?;
        to_json_string(&res)
    }

    #[napi]
    pub async fn mcp_call_tool(
        &self,
        tool_name: String,
        arguments_json: Option<String>,
    ) -> Result<String> {
        let args = match arguments_json {
            Some(raw) if !raw.trim().is_empty() => {
                serde_json::from_str::<Value>(&raw).map_err(|err| {
                    to_napi_error(SdkError::Serialization {
                        message: format!("invalid MCP arguments JSON: {err}"),
                    })
                })?
            }
            _ => json!({}),
        };
        let res = self
            .inner
            .mcp_call_tool(&tool_name, args)
            .await
            .map_err(to_napi_error)?;
        to_json_string(&res)
    }
}
