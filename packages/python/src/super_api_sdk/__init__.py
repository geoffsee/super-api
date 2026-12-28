"""Python SDK for super-api backed by the shared Rust core via UniFFI."""

from __future__ import annotations

import asyncio
import json
from typing import Any

from ._ffi import super_api_sdk_ffi as _ffi

FfiSdkError = _ffi.FfiSdkError


class SuperApiClient:
    """Synchronous Python client delegating to the compiled Rust core via UniFFI."""

    def __init__(
        self,
        base_url: str,
        *,
        token: str | None = None,
        mcp_path: str | None = None,
        timeout_ms: int | None = None,
        default_headers: dict[str, str] | None = None,
    ) -> None:
        cfg = _ffi.FfiClientConfig(
            base_url=base_url,
            token=token,
            mcp_path=mcp_path,
            timeout_ms=timeout_ms,
            default_headers=default_headers or {},
        )
        self._raw = _ffi.SuperApiFfiClient(cfg)

    # ---- Control Plane ----

    def list_projects(self) -> _ffi.FfiProjectsList:
        return self._raw.list_projects()

    def create_project(self, name: str, *, project_id: str | None = None) -> _ffi.FfiProject:
        return self._raw.create_project(name, project_id)

    def get_project(self, project_id: str) -> _ffi.FfiProject:
        return self._raw.get_project(project_id)

    def list_project_apis(self, project_id: str) -> list[_ffi.FfiProjectApi]:
        return self._raw.list_project_apis(project_id)

    def create_project_api(
        self,
        project_id: str,
        *,
        name: str,
        method: str,
        path: str,
        upstream_url: str,
        api_id: str | None = None,
    ) -> _ffi.FfiProjectApi:
        return self._raw.create_project_api(project_id, name, method, path, upstream_url, api_id)

    def get_project_api(self, project_id: str, api_id: str) -> _ffi.FfiProjectApi:
        return self._raw.get_project_api(project_id, api_id)

    def list_project_invites(self, project_id: str) -> list[_ffi.FfiInviteSummary]:
        return self._raw.list_project_invites(project_id)

    def create_invite(self, project_id: str, email: str) -> _ffi.FfiCreatedInvite:
        return self._raw.create_invite(project_id, email)

    def revoke_invite(self, project_id: str, invite_id: str) -> _ffi.FfiInviteSummary:
        return self._raw.revoke_invite(project_id, invite_id)

    def revoke_member(self, project_id: str, user_id: str) -> _ffi.FfiMembership:
        return self._raw.revoke_member(project_id, user_id)

    def accept_invite(self, token: str) -> _ffi.FfiMembership:
        return self._raw.accept_invite(token)

    def decline_invite(self, token: str) -> _ffi.FfiInviteSummary:
        return self._raw.decline_invite(token)

    # ---- Data Plane & MCP ----

    def invoke_flow(
        self,
        method: str,
        path: str,
        *,
        query: dict[str, str] | None = None,
        headers: dict[str, str] | None = None,
        body: Any | None = None,
    ) -> _ffi.FfiFlowResponse:
        body_json = json.dumps(body) if body is not None else None
        return self._raw.invoke_flow(method, path, query or {}, headers or {}, body_json)

    def mcp_initialize(
        self,
        client_name: str = "super-api-sdk-python",
        client_version: str = "0.1.0",
    ) -> dict[str, Any]:
        return json.loads(self._raw.mcp_initialize(client_name, client_version))

    def mcp_list_tools(self) -> list[_ffi.FfiMcpTool]:
        return self._raw.mcp_list_tools()

    def mcp_call_tool(
        self,
        tool_name: str,
        arguments: dict[str, Any] | None = None,
    ) -> _ffi.FfiMcpToolCallResult:
        args_json = json.dumps(arguments or {})
        return self._raw.mcp_call_tool(tool_name, args_json)


class AsyncSuperApiClient:
    """Asyncio wrapper executing Rust FFI calls off the event loop via `asyncio.to_thread`."""

    def __init__(self, *args: Any, **kwargs: Any) -> None:
        self._sync = SuperApiClient(*args, **kwargs)

    async def list_projects(self) -> _ffi.FfiProjectsList:
        return await asyncio.to_thread(self._sync.list_projects)

    async def create_project(self, name: str, *, project_id: str | None = None) -> _ffi.FfiProject:
        return await asyncio.to_thread(self._sync.create_project, name, project_id=project_id)

    async def invoke_flow(
        self,
        method: str,
        path: str,
        *,
        query: dict[str, str] | None = None,
        headers: dict[str, str] | None = None,
        body: Any | None = None,
    ) -> _ffi.FfiFlowResponse:
        return await asyncio.to_thread(
            self._sync.invoke_flow, method, path, query=query, headers=headers, body=body
        )

    async def mcp_list_tools(self) -> list[_ffi.FfiMcpTool]:
        return await asyncio.to_thread(self._sync.mcp_list_tools)

    async def mcp_call_tool(
        self,
        tool_name: str,
        arguments: dict[str, Any] | None = None,
    ) -> _ffi.FfiMcpToolCallResult:
        return await asyncio.to_thread(self._sync.mcp_call_tool, tool_name, arguments)


__all__ = ["AsyncSuperApiClient", "FfiSdkError", "SuperApiClient"]
