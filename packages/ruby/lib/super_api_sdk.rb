# frozen_string_literal: true

require "json"
require_relative "super_api_sdk/super_api_sdk_ffi"

module SuperApi
  # Idiomatic Ruby client wrapping the shared Rust core via UniFFI.
  class Client
    def initialize(base_url:, token: nil, mcp_path: nil, timeout_ms: nil, default_headers: {})
      config = SuperApiSdkFfi::FfiClientConfig.new(
        base_url: base_url,
        token: token,
        mcp_path: mcp_path,
        timeout_ms: timeout_ms,
        default_headers: default_headers
      )
      @raw = SuperApiSdkFfi::SuperApiFfiClient.new(config)
    end

    # ---- Control Plane ----

    def list_projects
      @raw.list_projects
    end

    def create_project(name:, id: nil)
      @raw.create_project(name, id)
    end

    def get_project(project_id)
      @raw.get_project(project_id)
    end

    def list_project_apis(project_id)
      @raw.list_project_apis(project_id)
    end

    def create_project_api(project_id:, name:, method:, path:, upstream_url:, id: nil)
      @raw.create_project_api(project_id, name, method, path, upstream_url, id)
    end

    def get_project_api(project_id, api_id)
      @raw.get_project_api(project_id, api_id)
    end

    def list_project_invites(project_id)
      @raw.list_project_invites(project_id)
    end

    def create_invite(project_id:, email:)
      @raw.create_invite(project_id, email)
    end

    def revoke_invite(project_id:, invite_id:)
      @raw.revoke_invite(project_id, invite_id)
    end

    def revoke_member(project_id:, user_id:)
      @raw.revoke_member(project_id, user_id)
    end

    def accept_invite(token)
      @raw.accept_invite(token)
    end

    def decline_invite(token)
      @raw.decline_invite(token)
    end

    # ---- Data Plane & MCP ----

    def invoke_flow(method:, path:, query: {}, headers: {}, body: nil)
      body_json = body.nil? ? nil : JSON.generate(body)
      @raw.invoke_flow(method, path, query, headers, body_json)
    end

    def mcp_initialize(client_name: "super-api-sdk-ruby", client_version: "0.1.0")
      JSON.parse(@raw.mcp_initialize(client_name, client_version))
    end

    def mcp_list_tools
      @raw.mcp_list_tools
    end

    def mcp_call_tool(tool_name, arguments: {})
      @raw.mcp_call_tool(tool_name, JSON.generate(arguments))
    end
  end
end
