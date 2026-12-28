# super-api-sdk

Official polyglot SDK for [`super-api`](https://github.com/geoffsee/super-api), backed by a single shared Rust core and published automatically to GitHub-hosted packages.

Supports both:
- **Control Plane APIs**: `/api/projects`, `/api/projects/{id}/apis`, `/api/projects/{id}/invites`, `/api/invites/{accept,decline}`, `/api/projects/{id}/members/{uid}/revoke`, and typed `DenyReason` / RFC 9457 Problem Details errors.
- **Data Plane & MCP**: Arbitrary gateway flow invocations (`GET /status`, etc.), `sapi_` personal access token & OAuth 2.1 Bearer auth, RFC 9728 `WWW-Authenticate` metadata parsing, and Streamable HTTP JSON-RPC 2.0 `/mcp` calls (`initialize`, `tools/list`, `tools/call`).

## Architecture

| Language | Binding Layer | Distribution |
| --- | --- | --- |
| **Rust** | `crates/core` (`super-api-sdk`) | GitHub Git tag (`v*.*.*`) |
| **TypeScript / JavaScript** | `crates/wasm` (`wasm-bindgen` + `fetch`) & `crates/napi` (NAPI-RS) | GitHub Packages npm (`@geoffsee/super-api`) |
| **Python** | `crates/ffi` (UniFFI) | GitHub Releases wheels (`.whl`) |
| **Kotlin / JVM** | `crates/ffi` (UniFFI + JNA) | GitHub Packages Maven (`com.geoffsee:super-api-sdk`) |
| **Ruby** | `crates/ffi` (UniFFI + `ffi`) | GitHub Packages RubyGems (`super_api_sdk`) |
| **Go** | `crates/ffi` (C-ABI via CGo) | Go module tags (`github.com/geoffsee/super-api-sdk/packages/go`) + GitHub Release libs |

## Local Development

```sh
# 1. Build & test the shared Rust workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

# 2. Build the shared FFI library & generate UniFFI bindings (Python, Kotlin, Ruby)
cargo build -p super-api-sdk-ffi --release
LIB="target/release/libsuper_api_sdk_ffi.$(uname -s | grep -q Darwin && echo dylib || echo so)"
cargo run -p super-api-sdk-ffi --bin uniffi-bindgen -- generate --library "$LIB" --language python --out-dir packages/python/src/super_api_sdk/_ffi
cargo run -p super-api-sdk-ffi --bin uniffi-bindgen -- generate --library "$LIB" --language kotlin --out-dir packages/kotlin/src/main/kotlin
cargo run -p super-api-sdk-ffi --bin uniffi-bindgen -- generate --library "$LIB" --language ruby   --out-dir packages/ruby/lib/super_api_sdk

# 3. Build universal WebAssembly bundle & test TypeScript SDK
wasm-pack build crates/wasm --target nodejs --out-dir ../../packages/typescript/wasm-pkg
node --test packages/typescript/test/client.test.mjs

# 4. Run Python & Go integration tests against the compiled Rust library
cp "$LIB" packages/python/src/super_api_sdk/_ffi/
PYTHONPATH=packages/python/src python3 -m unittest discover -s packages/python/tests
(cd packages/go && CGO_LDFLAGS="-L$PWD/../../target/release -Wl,-rpath,$PWD/../../target/release" go test -v ./...)
```

## Installing Published Packages (GitHub Packages)

### TypeScript / JavaScript (`npm` / `bun`)
```sh
echo "@geoffsee:registry=https://npm.pkg.github.com" >> .npmrc
npm install @geoffsee/super-api
```

### Kotlin / Gradle (Maven)
```kotlin
repositories {
    maven {
        url = uri("https://maven.pkg.github.com/geoffsee/super-api-sdk")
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
super-api-sdk = { git = "https://github.com/geoffsee/super-api-sdk", tag = "v0.1.0" }
```

### Go
```sh
go get github.com/geoffsee/super-api-sdk/packages/go@v0.1.0
```
