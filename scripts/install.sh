#!/bin/sh
# Install super-api-ctl from public GitHub Releases (https://github.com/super-api-cloud/super-api).
#
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/super-api-cloud/super-api/main/scripts/install.sh | sh
#   curl -fsSL https://github.com/super-api-cloud/super-api/releases/latest/download/install.sh | sh
#
# Optional environment variables:
#   SUPER_API_CTL_VERSION      Release tag to install (e.g. v0.1.0; default: latest)
#   SUPER_API_CTL_INSTALL_DIR  Destination directory (default: $HOME/.local/bin)
#   SUPER_API_CTL_REPO         GitHub owner/repo override (default: super-api-cloud/super-api)

set -eu

REPO="${SUPER_API_CTL_REPO:-super-api-cloud/super-api}"
VERSION="${SUPER_API_CTL_VERSION:-latest}"
INSTALL_DIR="${SUPER_API_CTL_INSTALL_DIR:-${HOME}/.local/bin}"
BIN_NAME="super-api-ctl"
TMPDIR=""
TMP_BIN=""

err() {
    printf 'error: %s\n' "$*" >&2
    exit 1
}

cleanup() {
    if [ -n "${TMP_BIN:-}" ] && [ -e "$TMP_BIN" ]; then
        rm -f "$TMP_BIN"
    fi
    if [ -n "${TMPDIR:-}" ] && [ -d "$TMPDIR" ]; then
        rm -rf "$TMPDIR"
    fi
}

need_cmd() {
    command -v "$1" >/dev/null 2>&1 || err "required command not found: $1"
}

validate_repo() {
    awk 'BEGIN { exit !(ARGV[1] ~ /^[A-Za-z0-9._-]+\/[A-Za-z0-9._-]+$/) }' "$1" \
        || err "invalid repository format: $1 (expected owner/repo)"
    case "$1" in
        *..* | ./* | */.)
            err "invalid repository format: $1"
            ;;
    esac
}

validate_tag() {
    case "$1" in
        "" | *[!0-9A-Za-z.-]* | *..*)
            err "invalid release tag: $1"
            ;;
    esac
    awk 'BEGIN { exit !(ARGV[1] ~ /^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z]+(\.[0-9A-Za-z]+)*)?$/) }' "$1" \
        || err "invalid release tag: $1"
}

detect_target() {
    os="$(uname -s)"
    arch="$(uname -m)"

    case "$os" in
        Darwin)
            case "$arch" in
                arm64 | aarch64) printf '%s\n' "aarch64-apple-darwin" ;;
                x86_64 | amd64)  printf '%s\n' "x86_64-apple-darwin" ;;
                *) err "unsupported macOS architecture: $arch" ;;
            esac
            ;;
        Linux)
            case "$arch" in
                x86_64 | amd64)  printf '%s\n' "x86_64-unknown-linux-musl" ;;
                aarch64 | arm64) printf '%s\n' "aarch64-unknown-linux-musl" ;;
                *) err "unsupported Linux architecture: $arch" ;;
            esac
            ;;
        *)
            err "unsupported operating system: $os (for Windows, use install.ps1)"
            ;;
    esac
}

resolve_tag() {
    if [ "$VERSION" != "latest" ]; then
        case "$VERSION" in
            v*) tag="$VERSION" ;;
            *)  tag="v$VERSION" ;;
        esac
    else
        effective_url="$(curl --proto '=https' --tlsv1.2 -fsSL -o /dev/null -w '%{url_effective}' "https://github.com/${REPO}/releases/latest")" \
            || err "failed to resolve latest release from https://github.com/${REPO}/releases/latest"
        tag="${effective_url##*/}"
        if [ -z "$tag" ] || [ "$tag" = "releases" ] || [ "$tag" = "latest" ]; then
            err "no published releases found in https://github.com/${REPO}/releases"
        fi
    fi

    validate_tag "$tag"
    printf '%s\n' "$tag"
}

compute_sha256() {
    file="$1"
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$file" | awk '{print tolower($1)}'
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$file" | awk '{print tolower($1)}'
    else
        err "neither sha256sum nor shasum is installed; cannot verify download integrity"
    fi
}

main() {
    need_cmd curl
    need_cmd tar
    need_cmd mktemp
    need_cmd awk

    validate_repo "$REPO"
    target="$(detect_target)"
    tag="$(resolve_tag)"
    archive="${BIN_NAME}-${tag}-${target}.tar.gz"
    checksums="${BIN_NAME}-SHA256SUMS.txt"
    base_url="https://github.com/${REPO}/releases/download/${tag}"

    trap cleanup EXIT
    trap 'exit 130' INT
    trap 'exit 143' TERM

    TMPDIR="$(mktemp -d)"

    printf 'Downloading %s (%s, %s)...\n' "$BIN_NAME" "$tag" "$target"
    curl --proto '=https' --tlsv1.2 -fsSL "${base_url}/${archive}" -o "${TMPDIR}/${archive}" \
        || err "failed to download ${base_url}/${archive}"
    curl --proto '=https' --tlsv1.2 -fsSL "${base_url}/${checksums}" -o "${TMPDIR}/${checksums}" \
        || err "failed to download ${base_url}/${checksums}"

    expected="$(awk -v name="$archive" '
        {
            sub(/\r$/, "")
            fname = $2
            sub(/^\*/, "", fname)
            sub(/^\.\//, "", fname)
            if (fname == name) {
                print tolower($1)
                exit
            }
        }
    ' "${TMPDIR}/${checksums}")"
    [ -n "$expected" ] || err "checksum entry for ${archive} not found in ${checksums}"
    awk 'BEGIN { exit !(ARGV[1] ~ /^[0-9a-f]{64}$/) }' "$expected" \
        || err "invalid SHA-256 format in ${checksums} for ${archive}"

    actual="$(compute_sha256 "${TMPDIR}/${archive}")"
    if [ "$actual" != "$expected" ]; then
        err "SHA-256 verification failed for ${archive} (expected ${expected}, got ${actual})"
    fi

    tar -xzf "${TMPDIR}/${archive}" -C "$TMPDIR"
    [ -f "${TMPDIR}/${BIN_NAME}" ] || err "archive ${archive} did not contain ${BIN_NAME}"

    mkdir -p "$INSTALL_DIR"
    TMP_BIN="$(mktemp "${INSTALL_DIR}/.${BIN_NAME}.tmp.XXXXXX")"
    cp "${TMPDIR}/${BIN_NAME}" "$TMP_BIN"
    chmod 0755 "$TMP_BIN"
    mv -f "$TMP_BIN" "${INSTALL_DIR}/${BIN_NAME}"
    TMP_BIN=""

    printf 'Installed %s to %s\n' "$BIN_NAME" "${INSTALL_DIR}/${BIN_NAME}"
    "${INSTALL_DIR}/${BIN_NAME}" --version || true

    case ":${PATH}:" in
        *":${INSTALL_DIR}:"*) ;;
        *)
            printf '\nAdd %s to your PATH to run %s from anywhere:\n' "$INSTALL_DIR" "$BIN_NAME"
            # shellcheck disable=SC2016
            printf '  export PATH="%s:$PATH"\n' "$INSTALL_DIR"
            ;;
    esac
}

main "$@"
