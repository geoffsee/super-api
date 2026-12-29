#!/bin/sh
# Install super-api-ctl from public GitHub Releases (https://github.com/geoffsee/super-api).
#
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/geoffsee/super-api/main/scripts/install.sh | sh
#   curl -fsSL https://github.com/geoffsee/super-api/releases/latest/download/install.sh | sh
#
# Optional environment variables:
#   SUPER_API_CTL_VERSION      Release tag to install (e.g. v0.1.0; default: latest)
#   SUPER_API_CTL_INSTALL_DIR  Destination directory (default: $HOME/.local/bin)
#   SUPER_API_CTL_REPO         GitHub owner/repo override (default: geoffsee/super-api)

set -eu

REPO="${SUPER_API_CTL_REPO:-geoffsee/super-api}"
VERSION="${SUPER_API_CTL_VERSION:-latest}"
INSTALL_DIR="${SUPER_API_CTL_INSTALL_DIR:-${HOME}/.local/bin}"
BIN_NAME="super-api-ctl"

err() {
    printf 'error: %s\n' "$*" >&2
    exit 1
}

need_cmd() {
    command -v "$1" >/dev/null 2>&1 || err "required command not found: $1"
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
        effective_url="$(curl -fsSL -o /dev/null -w '%{url_effective}' "https://github.com/${REPO}/releases/latest")" \
            || err "failed to resolve latest release from https://github.com/${REPO}/releases/latest"
        tag="${effective_url##*/}"
        if [ -z "$tag" ] || [ "$tag" = "releases" ] || [ "$tag" = "latest" ]; then
            err "no published releases found in https://github.com/${REPO}/releases"
        fi
    fi

    case "$tag" in
        v[0-9]*.[0-9]*.[0-9]*)
            printf '%s\n' "$tag"
            ;;
        *)
            err "invalid release tag resolved: ${tag}"
            ;;
    esac
}

compute_sha256() {
    file="$1"
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$file" | awk '{print $1}'
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$file" | awk '{print $1}'
    else
        err "neither sha256sum nor shasum is installed; cannot verify download integrity"
    fi
}

main() {
    need_cmd curl
    need_cmd tar
    need_cmd mktemp
    need_cmd awk

    target="$(detect_target)"
    tag="$(resolve_tag)"
    archive="${BIN_NAME}-${tag}-${target}.tar.gz"
    checksums="${BIN_NAME}-SHA256SUMS.txt"
    base_url="https://github.com/${REPO}/releases/download/${tag}"

    tmpdir="$(mktemp -d)"
    trap 'rm -rf "$tmpdir"' EXIT INT TERM

    printf 'Downloading %s (%s, %s)...\n' "$BIN_NAME" "$tag" "$target"
    curl --proto '=https' --tlsv1.2 -fsSL "${base_url}/${archive}" -o "${tmpdir}/${archive}" \
        || err "failed to download ${base_url}/${archive}"
    curl --proto '=https' --tlsv1.2 -fsSL "${base_url}/${checksums}" -o "${tmpdir}/${checksums}" \
        || err "failed to download ${base_url}/${checksums}"

    expected="$(awk -v name="$archive" '$2 == name || $2 == ("./" name) || $2 == ("*" name) { print $1; exit }' "${tmpdir}/${checksums}")"
    [ -n "$expected" ] || err "checksum entry for ${archive} not found in ${checksums}"

    actual="$(compute_sha256 "${tmpdir}/${archive}")"
    if [ "$actual" != "$expected" ]; then
        err "SHA-256 verification failed for ${archive} (expected ${expected}, got ${actual})"
    fi

    tar -xzf "${tmpdir}/${archive}" -C "$tmpdir"
    [ -f "${tmpdir}/${BIN_NAME}" ] || err "archive ${archive} did not contain ${BIN_NAME}"

    mkdir -p "$INSTALL_DIR"
    tmp_bin="${INSTALL_DIR}/.${BIN_NAME}.tmp.$$"
    cp "${tmpdir}/${BIN_NAME}" "$tmp_bin"
    chmod 0755 "$tmp_bin"
    mv -f "$tmp_bin" "${INSTALL_DIR}/${BIN_NAME}"

    printf 'Installed %s to %s\n' "$BIN_NAME" "${INSTALL_DIR}/${BIN_NAME}"
    "${INSTALL_DIR}/${BIN_NAME}" --version || true

    case ":${PATH}:" in
        *":${INSTALL_DIR}:"*) ;;
        *)
            printf '\nAdd %s to your PATH to run %s from anywhere:\n' "$INSTALL_DIR" "$BIN_NAME"
            printf '  export PATH="%s:$PATH"\n' "$INSTALL_DIR"
            ;;
    esac
}

main "$@"
