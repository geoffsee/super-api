export type Tier = "free" | "premium" | "ultra";
export type ProjectStatus = "active" | "revoked_by_downgrade";
export type Role = "owner" | "member";
export type MembershipStatus = "active" | "revoked_by_downgrade" | "revoked_by_owner";
export type InviteStatus = "pending" | "accepted" | "declined" | "revoked" | "expired";

export interface ClientConfig {
  baseUrl: string;
  token?: string;
  mcpPath?: string;
  timeoutMs?: number;
  defaultHeaders?: Record<string, string>;
}

export interface Project {
  id: string;
  owner_id: string;
  name: string;
  created_at: number;
  seq: number;
  status: ProjectStatus;
}

export interface ProjectsList {
  tier: Tier;
  projects: Project[];
}

export interface ProjectApi {
  id: string;
  project_id: string;
  name: string;
  method: string;
  path: string;
  upstream_url: string;
  created_at: number;
  seq: number;
}

export interface Membership {
  project_id: string;
  user_id: string;
  role: Role;
  created_at: number;
  seq: number;
  status: MembershipStatus;
}

export interface InviteSummary {
  id: string;
  project_id: string;
  email: string;
  invited_by: string;
  status: InviteStatus;
  created_at: number;
  expires_at: number;
}

export interface CreatedInvite {
  invite: InviteSummary;
  token: string;
}

export interface CreateProjectApiInput {
  id?: string;
  name: string;
  method: string;
  path: string;
  upstream_url: string;
}

export interface FlowRequest {
  method: string;
  path: string;
  query?: Record<string, string>;
  headers?: Record<string, string>;
  body?: unknown;
}

export interface FlowResponse {
  status: number;
  headers: Record<string, string>;
  body_text: string;
  body_json?: unknown;
}

export interface McpInitializeResult {
  protocolVersion: string;
  capabilities: Record<string, unknown>;
  serverInfo: Record<string, unknown>;
}

export interface McpTool {
  name: string;
  description?: string;
  inputSchema: Record<string, unknown>;
}

export interface McpToolCallResult {
  content: unknown[];
  isError: boolean;
  structuredContent?: unknown;
}

export interface SerializedSdkError {
  kind: string;
  message: string;
  reason?: string;
  status?: number;
  code?: number;
  challenge?: Record<string, unknown>;
}

export class SuperApiError extends Error {
  readonly kind: string;
  readonly reason?: string;
  readonly status?: number;
  readonly code?: number;

  constructor(payload: SerializedSdkError) {
    super(payload.message);
    this.name = "SuperApiError";
    this.kind = payload.kind;
    this.reason = payload.reason;
    this.status = payload.status;
    this.code = payload.code;
  }
}

export interface RawClientBinding {
  listProjects(): Promise<string>;
  createProject(name: string, id?: string): Promise<string>;
  getProject(projectId: string): Promise<string>;
  listProjectApis(projectId: string): Promise<string>;
  createProjectApi(projectId: string, requestJson: string): Promise<string>;
  getProjectApi(projectId: string, apiId: string): Promise<string>;
  listProjectInvites(projectId: string): Promise<string>;
  createInvite(projectId: string, email: string): Promise<string>;
  revokeInvite(projectId: string, inviteId: string): Promise<string>;
  revokeMember(projectId: string, userId: string): Promise<string>;
  acceptInvite(token: string): Promise<string>;
  declineInvite(token: string): Promise<string>;
  invokeFlow(requestJson: string): Promise<string>;
  mcpInitialize(clientName: string, clientVersion: string): Promise<string>;
  mcpListTools(): Promise<string>;
  mcpCallTool(toolName: string, argumentsJson?: string): Promise<string>;
}

function parseBindingError(err: unknown): SuperApiError {
  const raw = err instanceof Error ? err.message : String(err);
  try {
    const parsed = JSON.parse(raw) as SerializedSdkError;
    if (parsed && typeof parsed.kind === "string") {
      return new SuperApiError(parsed);
    }
  } catch {
    // Non-JSON runtime error.
  }
  return new SuperApiError({ kind: "transport", message: raw });
}

function toWireConfigJson(config: ClientConfig): string {
  return JSON.stringify({
    base_url: config.baseUrl,
    token: config.token ?? null,
    mcp_path: config.mcpPath ?? null,
    timeout_ms: config.timeoutMs ?? null,
    default_headers: config.defaultHeaders ?? {},
  });
}

async function wrapJson<T>(promise: Promise<string>): Promise<T> {
  try {
    const raw = await promise;
    return JSON.parse(raw) as T;
  } catch (err) {
    throw parseBindingError(err);
  }
}

/**
 * Unified TypeScript/JavaScript SDK client backed by the shared Rust core
 * (NAPI-RS native addon when available on Node/Bun, or universal WebAssembly + `fetch`
 * on Cloudflare Workers, browsers, Node 22+, and Bun).
 */
export class SuperApiClient {
  private readonly raw: RawClientBinding;

  constructor(raw: RawClientBinding) {
    this.raw = raw;
  }

  /**
   * Instantiates a client from a loaded Wasm or NAPI-RS constructor.
   */
  static fromBinding(
    BindingCtor: new (configJson: string) => RawClientBinding,
    config: ClientConfig,
  ): SuperApiClient {
    try {
      return new SuperApiClient(new BindingCtor(toWireConfigJson(config)));
    } catch (err) {
      throw parseBindingError(err);
    }
  }

  /**
   * Loads the bundled Rust WebAssembly (`wasm-pkg`) backend (works in Node 22+, Bun,
   * Cloudflare Workers, and browsers).
   */
  static async create(config: ClientConfig): Promise<SuperApiClient> {
    const mod = (await import("../wasm-pkg/super_api_sdk_wasm.js")) as {
      SuperApiWasmClient: new (configJson: string) => RawClientBinding;
    };
    return SuperApiClient.fromBinding(mod.SuperApiWasmClient, config);
  }

  // ---- Control Plane ----

  listProjects(): Promise<ProjectsList> {
    return wrapJson(this.raw.listProjects());
  }

  createProject(name: string, id?: string): Promise<Project> {
    return wrapJson(this.raw.createProject(name, id));
  }

  getProject(projectId: string): Promise<Project> {
    return wrapJson(this.raw.getProject(projectId));
  }

  listProjectApis(projectId: string): Promise<ProjectApi[]> {
    return wrapJson(this.raw.listProjectApis(projectId));
  }

  createProjectApi(projectId: string, input: CreateProjectApiInput): Promise<ProjectApi> {
    return wrapJson(this.raw.createProjectApi(projectId, JSON.stringify(input)));
  }

  getProjectApi(projectId: string, apiId: string): Promise<ProjectApi> {
    return wrapJson(this.raw.getProjectApi(projectId, apiId));
  }

  listProjectInvites(projectId: string): Promise<InviteSummary[]> {
    return wrapJson(this.raw.listProjectInvites(projectId));
  }

  createInvite(projectId: string, email: string): Promise<CreatedInvite> {
    return wrapJson(this.raw.createInvite(projectId, email));
  }

  revokeInvite(projectId: string, inviteId: string): Promise<InviteSummary> {
    return wrapJson(this.raw.revokeInvite(projectId, inviteId));
  }

  revokeMember(projectId: string, userId: string): Promise<Membership> {
    return wrapJson(this.raw.revokeMember(projectId, userId));
  }

  acceptInvite(token: string): Promise<Membership> {
    return wrapJson(this.raw.acceptInvite(token));
  }

  declineInvite(token: string): Promise<InviteSummary> {
    return wrapJson(this.raw.declineInvite(token));
  }

  // ---- Data Plane & MCP ----

  invokeFlow(request: FlowRequest): Promise<FlowResponse> {
    return wrapJson(
      this.raw.invokeFlow(
        JSON.stringify({
          method: request.method,
          path: request.path,
          query: request.query ?? {},
          headers: request.headers ?? {},
          body: request.body ?? null,
        }),
      ),
    );
  }

  mcpInitialize(clientName = "@super-api/super-api", clientVersion = "0.1.0"): Promise<McpInitializeResult> {
    return wrapJson(this.raw.mcpInitialize(clientName, clientVersion));
  }

  mcpListTools(): Promise<McpTool[]> {
    return wrapJson(this.raw.mcpListTools());
  }

  mcpCallTool(toolName: string, args: Record<string, unknown> = {}): Promise<McpToolCallResult> {
    return wrapJson(this.raw.mcpCallTool(toolName, JSON.stringify(args)));
  }
}
