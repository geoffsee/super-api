# SUPER-API CLI & Polyglot SDK

**One CLI + six language SDKs for [SUPER-API](https://console.super-api.geoffsee.com).**

This is the official public distribution repository for:
1. **`super-api-ctl`** — Prebuilt cross-platform CLI binaries (`macOS`, `Linux`, `Windows`) for authenticating (`auth login`/`whoami`/`logout`), scaffolding declarative manifests (`init`), validating and previewing remote drift (`validate`/`diff`), idempotently syncing manifests to the Control Plane (`sync`), and pulling live Console state back into Git (`pull`).
2. **`super-api-sdk`** — The polyglot SDK (**TypeScript/JavaScript, Python, Go, Rust, Kotlin, and Ruby**) backed by a single compiled Rust protocol core.

---

## Install `super-api-ctl` CLI

Prebuilt binaries with SHA-256 verification are published to [GitHub Releases](https://github.com/geoffsee/super-api/releases).

### macOS & Linux (`sh`)

```sh
curl -fsSL https://raw.githubusercontent.com/geoffsee/super-api/main/scripts/install.sh | sh
```

Or pin a specific release / destination directory:

```sh
SUPER_API_CTL_VERSION=v0.1.0 SUPER_API_CTL_INSTALL_DIR="$HOME/.local/bin" \
  curl -fsSL https://github.com/geoffsee/super-api/releases/latest/download/install.sh | sh
```

### Windows (PowerShell)

```powershell
irm https://raw.githubusercontent.com/geoffsee/super-api/main/scripts/install.ps1 | iex
```

### Supported Targets

| Platform | Architecture | Release Asset |
| --- | --- | --- |
| macOS | Apple Silicon (`arm64`) | `super-api-ctl-<tag>-aarch64-apple-darwin.tar.gz` |
| macOS | Intel (`x86_64`) | `super-api-ctl-<tag>-x86_64-apple-darwin.tar.gz` |
| Linux (static musl) | `x86_64` | `super-api-ctl-<tag>-x86_64-unknown-linux-musl.tar.gz` |
| Linux (static musl) | `aarch64` | `super-api-ctl-<tag>-aarch64-unknown-linux-musl.tar.gz` |
| Windows | `x86_64` | `super-api-ctl-<tag>-x86_64-pc-windows-msvc.zip` |

Every release includes `super-api-ctl-SHA256SUMS.txt` for verifying downloaded archives.

### CLI Quickstart

```sh
# 1. Authenticate (browser OAuth 2.1 PKCE or scoped sapi_ PAT via stdin)
super-api-ctl auth login
# or headless/CI:
printf '%s' "$SUPER_API_TOKEN" | super-api-ctl auth login --with-token
super-api-ctl auth whoami

# 2. Scaffold a declarative super-api.yaml manifest (or seed from OpenAPI)
super-api-ctl init --project "My Gateway"
super-api-ctl init --from-openapi ./openapi.yaml

# 3. Validate offline and preview remote changes
super-api-ctl validate super-api.yaml
super-api-ctl diff super-api.yaml --exit-code

# 4. Idempotently reconcile local YAML against the Control Plane
super-api-ctl sync super-api.yaml --dry-run
super-api-ctl sync super-api.yaml

# 5. Export live Console changes back into deterministic super-api.yaml
super-api-ctl pull --project proj_my_gateway --output super-api.yaml
```

---

## Polyglot SDK (`super-api-sdk`)

**One SDK. Six languages. Identical behavior from edge Workers to backend agents.**

Call your gateway's aggregated APIs, invoke remote MCP tools, and manage projects, APIs, and team invites from **TypeScript/JavaScript, Python, Go, Rust, Kotlin, and Ruby** with zero hand-rolled HTTP plumbing.

### Why use `super-api-sdk`?

- **Built for AI agents and multi-language teams** — Whether your agent runs in Python, your app runs in TypeScript/Cloudflare Workers, and your services run in Go, Kotlin, Ruby, or Rust, every SDK executes the exact same compiled Rust protocol core. No subtle drift between languages.
- **Remote MCP in two lines** — Discover and invoke Streamable HTTP MCP tools (`POST /mcp`) without managing JSON-RPC 2.0 envelopes, `MCP-Protocol-Version` headers, or error decoding.
- **Typed policy & auth errors, never brittle status-code guessing** — Every RFC 9457 Problem Details response and `super-api` policy denial decodes into structured errors (`project_limit_reached`, `api_limit_reached`, `invite_email_mismatch`, `invite_expired`, `not_member`), and `401` responses expose parsed RFC 9728 `WWW-Authenticate` `resource_metadata` for OAuth discovery.
- **Drop-in `sapi_` PAT & OAuth 2.1 Bearer auth** — Pass a scoped Personal Access Token or OAuth token once; every Control Plane, Data Plane, and MCP call is authenticated automatically.
- **Works in Cloudflare Workers, browsers, Node, and Bun** — The TypeScript package ships a universal WebAssembly + `fetch` core alongside native bindings, so it runs everywhere without polyfills.

---

## 60-Second SDK Quickstarts

### TypeScript / JavaScript (Node, Bun, Cloudflare Workers, Browsers)

```ts
import { SuperApiClient, SuperApiError } from "@geoffsee/super-api";

const client = await SuperApiClient.create({
  baseUrl: "https://console.super-api.geoffsee.com",
  token: process.env.SUPER_API_TOKEN, // sapi_... PAT or OAuth 2.1 Bearer token
});

// 1. Call any Data Plane gateway route
const status = await client.invokeFlow({ method: "GET", path: "/status" });
console.log(status.body_json);

// 2. Discover & invoke Remote MCP tools
const tools = await client.mcpListTools();
const whoami = await client.mcpCallTool("whoami");
console.log(tools.map((t) => t.name), whoami.content);

// 3. Manage projects & invites with typed policy error handling
try {
  const project = await client.createProject("Threat Intel Gateway");
  const { token } = await client.createInvite(project.id, "teammate@company.com");
  console.log("Send one-time invite token:", token);
} catch (err) {
  if (err instanceof SuperApiError && err.reason === "project_limit_reached") {
    console.error("Upgrade plan to create more projects.");
  } else {
    throw err;
  }
}
```

### Python (Sync & Async)

```python
import os
from super_api_sdk import FfiSdkError, SuperApiClient

client = SuperApiClient(
    "https://console.super-api.geoffsee.com",
    token=os.environ["SUPER_API_TOKEN"],
)

# Call a gateway route
resp = client.invoke_flow("GET", "/status")
print(resp.status, resp.body_json)

# Invoke a remote MCP tool
tools = client.mcp_list_tools()
result = client.mcp_call_tool("whoami")
print([t.name for t in tools], result.content_json)

# Handle quota & permission denials cleanly
try:
    project = client.create_project("Agent Tools")
except FfiSdkError.Forbidden as err:
    if err.reason == "project_limit_reached":
        print("Tier project cap reached")
```

### Go

```go
client, err := superapi.NewClient(superapi.Config{
    BaseURL: "https://console.super-api.geoffsee.com",
    Token:   os.Getenv("SUPER_API_TOKEN"),
})
if err != nil {
    log.Fatal(err)
}
defer client.Close()

// Invoke a gateway flow & list MCP tools
flow, err := client.InvokeFlow(superapi.FlowRequest{Method: "GET", Path: "/status"})
tools, err := client.McpListTools()

// Typed policy denials
if _, err := client.CreateProject("Core API", ""); err != nil {
    var sdkErr *superapi.SDKError
    if errors.As(err, &sdkErr) && sdkErr.Reason == "project_limit_reached" {
        log.Println("Upgrade tier to add more projects")
    }
}
```

### Rust

```rust
use super_api_sdk::{ClientConfig, CreateProjectRequest, DenyReason, FlowRequest, SuperApiClient};

let client = SuperApiClient::new(
    ClientConfig::new("https://console.super-api.geoffsee.com")
        .with_token(std::env::var("SUPER_API_TOKEN")?),
)?;

let status = client.invoke_flow(&FlowRequest::new("GET", "/status")).await?;
let tools = client.mcp_list_tools().await?;

if let Err(err) = client.create_project(&CreateProjectRequest { id: None, name: "Edge API".into() }).await {
    if err.deny_reason() == Some(&DenyReason::ProjectLimitReached) {
        eprintln!("Project limit reached on current tier");
    }
}
```

### Kotlin / JVM

```kotlin
import com.geoffsee.superapi.SuperApiClient

SuperApiClient(
    baseUrl = "https://console.super-api.geoffsee.com",
    token = System.getenv("SUPER_API_TOKEN"),
).use { client ->
    val status = client.invokeFlow("GET", "/status")
    val tools = client.mcpListTools()
    val projects = client.listProjects()
    println("Tier: ${projects.tier}, tools: ${tools.map { it.name }}, status: ${status.status}")
}
```

### Ruby

```ruby
require "super_api_sdk"

client = SuperApi::Client.new(
  base_url: "https://console.super-api.geoffsee.com",
  token: ENV.fetch("SUPER_API_TOKEN")
)

status = client.invoke_flow(method: "GET", path: "/status")
tools  = client.mcp_list_tools
list   = client.list_projects
puts "Tier: #{list.tier} | Tools: #{tools.map(&:name).join(', ')} | Status: #{status.status}"
```

---

## What You Can Do With It

| Surface | Operations |
| --- | --- |
| **Data Plane** | `invoke_flow` with custom HTTP method, path, query params, headers, and JSON body |
| **Remote MCP (`/mcp`)** | `mcp_initialize`, `mcp_list_tools`, `mcp_call_tool` (Streamable HTTP JSON-RPC 2.0) |
| **Projects & APIs** | `list_projects` (visibility-filtered + active tier), `create_project`, `get_project`, `list_project_apis`, `create_project_api`, `get_project_api` |
| **Team Invites & Access** | `create_invite` (one-time token), `list_project_invites`, `accept_invite` (exact verified email), `decline_invite`, `revoke_invite`, `revoke_member` |

---

## SDK Installation

All packages are published automatically by GitHub Actions on every release tag (`v*.*.*`).

### TypeScript / JavaScript (`npm` / `bun`)
```sh
echo "@geoffsee:registry=https://npm.pkg.github.com" >> .npmrc
npm install @geoffsee/super-api
```

### Python
Download the wheel from [GitHub Releases](https://github.com/geoffsee/super-api/releases):
```sh
pip install super_api_sdk-0.1.0-py3-none-any.whl
```

### Kotlin / Gradle (Maven)
```kotlin
repositories {
    maven {
        url = uri("https://maven.pkg.github.com/geoffsee/super-api")
        credentials {
            username = project.findProperty("gpr.user") as String? ?: System.getenv("GITHUB_ACTOR")
            password = project.findProperty("gpr.key") as String? ?: System.getenv("GITHUB_TOKEN")
        }
    }
}
dependencies {
    implementation("com.geoffsee:super-api-sdk:0.1.0")
}
```

### Ruby (`Gemfile`)
```ruby
source "https://rubygems.pkg.github.com/geoffsee" do
  gem "super_api_sdk", "~> 0.1.0"
end
```

### Rust (`Cargo.toml`)
```toml
[dependencies]
super-api-sdk = { git = "https://github.com/geoffsee/super-api", tag = "v0.1.0" }
```

### Go
```sh
go get github.com/geoffsee/super-api/packages/go@v0.1.0
```

---

<details>
<summary><strong>Contributing &amp; Building the SDK from Source</strong></summary>

All six language SDKs wrap a single Rust core (`crates/core`) via UniFFI (`crates/ffi` for Python, Kotlin, Ruby), C-ABI (`crates/ffi` for Go), NAPI-RS (`crates/napi`), and `wasm-bindgen` (`crates/wasm`).

```sh
# Rust core & bindings
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Generate UniFFI bindings (Python, Kotlin, Ruby)
cargo build -p super-api-sdk-ffi --release
LIB="target/release/libsuper_api_sdk_ffi.$(uname -s | grep -q Darwin && echo dylib || echo so)"
cargo run -p super-api-sdk-ffi --bin uniffi-bindgen -- generate --library "$LIB" --language python --out-dir packages/python/src/super_api_sdk/_ffi
cargo run -p super-api-sdk-ffi --bin uniffi-bindgen -- generate --library "$LIB" --language kotlin --out-dir packages/kotlin/src/main/kotlin
cargo run -p super-api-sdk-ffi --bin uniffi-bindgen -- generate --library "$LIB" --language ruby   --out-dir packages/ruby/lib/super_api_sdk

# Run cross-language integration tests
wasm-pack build crates/wasm --target nodejs --out-dir ../../packages/typescript/wasm-pkg
node --test packages/typescript/test/client.test.mjs
cp "$LIB" packages/python/src/super_api_sdk/_ffi/
PYTHONPATH=packages/python/src python3 -m unittest discover -s packages/python/tests
(cd packages/go && CGO_LDFLAGS="-L$PWD/../../target/release -Wl,-rpath,$PWD/../../target/release" go test -v ./...)
```

</details>
