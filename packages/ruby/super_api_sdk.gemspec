# frozen_string_literal: true

Gem::Specification.new do |spec|
  spec.name          = "super_api_sdk"
  spec.version       = ENV.fetch("SDK_VERSION", "0.1.0").sub(/\Av/, "")
  spec.authors       = ["Geoff Seemueller"]
  spec.summary       = "Ruby SDK for super-api backed by the shared Rust core via UniFFI"
  spec.homepage      = "https://github.com/super-api-cloud/super-api"
  spec.license       = "MIT"
  spec.required_ruby_version = ">= 3.1"

  spec.metadata["source_code_uri"]   = "https://github.com/super-api-cloud/super-api"
  spec.metadata["github_repo"]       = "ssh://github.com/super-api-cloud/super-api"
  spec.metadata["allowed_push_host"] = "https://rubygems.pkg.github.com/super-api-cloud"

  spec.files         = Dir["lib/**/*.rb", "lib/**/*.so", "lib/**/*.dylib", "lib/**/*.dll"]
  spec.require_paths = ["lib"]

  spec.add_dependency "ffi", "~> 1.17"
end
