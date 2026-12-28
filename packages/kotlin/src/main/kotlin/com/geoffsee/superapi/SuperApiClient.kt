package com.geoffsee.superapi

import uniffi.super_api_sdk_ffi.FfiClientConfig
import uniffi.super_api_sdk_ffi.FfiCreatedInvite
import uniffi.super_api_sdk_ffi.FfiFlowResponse
import uniffi.super_api_sdk_ffi.FfiInviteSummary
import uniffi.super_api_sdk_ffi.FfiMcpTool
import uniffi.super_api_sdk_ffi.FfiMcpToolCallResult
import uniffi.super_api_sdk_ffi.FfiMembership
import uniffi.super_api_sdk_ffi.FfiProject
import uniffi.super_api_sdk_ffi.FfiProjectApi
import uniffi.super_api_sdk_ffi.FfiProjectsList
import uniffi.super_api_sdk_ffi.SuperApiFfiClient

/**
 * Idiomatic Kotlin/JVM SDK client wrapping the compiled Rust core via UniFFI + JNA.
 */
class SuperApiClient(
    baseUrl: String,
    token: String? = null,
    mcpPath: String? = null,
    timeoutMs: ULong? = null,
    defaultHeaders: Map<String, String> = emptyMap(),
) : AutoCloseable {
    private val raw = SuperApiFfiClient(
        FfiClientConfig(
            baseUrl = baseUrl,
            token = token,
            mcpPath = mcpPath,
            timeoutMs = timeoutMs,
            defaultHeaders = defaultHeaders,
        ),
    )

    // ---- Control Plane ----

    fun listProjects(): FfiProjectsList = raw.listProjects()

    fun createProject(name: String, id: String? = null): FfiProject = raw.createProject(name, id)

    fun getProject(projectId: String): FfiProject = raw.getProject(projectId)

    fun listProjectApis(projectId: String): List<FfiProjectApi> = raw.listProjectApis(projectId)

    fun createProjectApi(
        projectId: String,
        name: String,
        method: String,
        path: String,
        upstreamUrl: String,
        id: String? = null,
    ): FfiProjectApi = raw.createProjectApi(projectId, name, method, path, upstreamUrl, id)

    fun getProjectApi(projectId: String, apiId: String): FfiProjectApi =
        raw.getProjectApi(projectId, apiId)

    fun listProjectInvites(projectId: String): List<FfiInviteSummary> =
        raw.listProjectInvites(projectId)

    fun createInvite(projectId: String, email: String): FfiCreatedInvite =
        raw.createInvite(projectId, email)

    fun revokeInvite(projectId: String, inviteId: String): FfiInviteSummary =
        raw.revokeInvite(projectId, inviteId)

    fun revokeMember(projectId: String, userId: String): FfiMembership =
        raw.revokeMember(projectId, userId)

    fun acceptInvite(token: String): FfiMembership = raw.acceptInvite(token)

    fun declineInvite(token: String): FfiInviteSummary = raw.declineInvite(token)

    // ---- Data Plane & MCP ----

    fun invokeFlow(
        method: String,
        path: String,
        query: Map<String, String> = emptyMap(),
        headers: Map<String, String> = emptyMap(),
        bodyJson: String? = null,
    ): FfiFlowResponse = raw.invokeFlow(method, path, query, headers, bodyJson)

    fun mcpInitialize(
        clientName: String = "super-api-sdk-kotlin",
        clientVersion: String = "0.1.0",
    ): String = raw.mcpInitialize(clientName, clientVersion)

    fun mcpListTools(): List<FfiMcpTool> = raw.mcpListTools()

    fun mcpCallTool(toolName: String, argumentsJson: String? = null): FfiMcpToolCallResult =
        raw.mcpCallTool(toolName, argumentsJson)

    override fun close() {
        raw.close()
    }
}
