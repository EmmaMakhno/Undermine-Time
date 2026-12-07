#!/usr/bin/env bash
# Prepares a fresh Linux x86_64 session machine for this repository (task PP0-03).
#
# What it does, in order:
#   1. Rust: installs the toolchain pinned in rust-toolchain.toml, with rustfmt and clippy.
#   2. Godot: downloads the pinned Godot editor binary and its export templates from the
#      official GitHub release of godotengine/godot, checks them against the release's
#      SHA512-SUMS.txt, and installs them outside the repository.
#   3. Picture packages: checks for xvfb and Mesa software rendering, which
#      tools/picture/render.sh needs, and installs them with apt-get when run as root.
#   4. Verifies `godot --headless --version`.
#
# The script is idempotent: a step whose result is already present is skipped.
# It needs these hosts: github.com, release-assets.githubusercontent.com,
# static.rust-lang.org (only if the pinned Rust toolchain is missing), sh.rustup.rs (only
# if rustup is missing), and the apt mirrors (only if the picture packages are missing).
#
# Settings (environment variables):
#   GODOT_HOME   installation directory          default: $HOME/.local/godot
#   BIN_DIR      directory for the `godot` link  default: $HOME/.local/bin
#   SKIP_PICTURE_PACKAGES=1   do not check or install xvfb and Mesa

set -euo pipefail

# Pinned versions. The Rust version is pinned in rust-toolchain.toml.
# 4.7.2-stable was the newest 4.7.x tag of godotengine/godot on 2026-12-07.
GODOT_TAG="4.7.2-stable"

GODOT_HOME="${GODOT_HOME:-$HOME/.local/godot}"
BIN_DIR="${BIN_DIR:-$HOME/.local/bin}"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

GODOT_URL_BASE="https://github.com/godotengine/godot/releases/download/${GODOT_TAG}"
GODOT_ZIP="Godot_v${GODOT_TAG}_linux.x86_64.zip"
GODOT_BIN_NAME="Godot_v${GODOT_TAG}_linux.x86_64"
GODOT_TPZ="Godot_v${GODOT_TAG}_export_templates.tpz"
# Godot looks for export templates in a directory named "4.7.2.stable".
GODOT_TEMPLATE_DIR="$HOME/.local/share/godot/export_templates/${GODOT_TAG/-/.}"

say() { printf '[setup] %s\n' "$*"; }
fail() { printf '[setup] ERROR: %s\n' "$*" >&2; exit 1; }

need() { command -v "$1" >/dev/null 2>&1 || fail "required program not found: $1"; }

# download URL FILE: writes to FILE.part, then renames, so a broken download is never used.
download() {
    local url="$1" out="$2"
    say "downloading $url"
    if ! curl --fail --location --show-error --silent --retry 3 --output "$out.part" "$url"; then
        rm -f "$out.part"
        fail "download failed: $url"
    fi
    mv "$out.part" "$out"
}

# ---------------------------------------------------------------------------
# 1. Rust
# ---------------------------------------------------------------------------
setup_rust() {
    local toolchain_file="$REPO_ROOT/rust-toolchain.toml"
    [ -f "$toolchain_file" ] || fail "missing $toolchain_file"
    local channel
    channel="$(sed -n 's/^channel *= *"\(.*\)"/\1/p' "$toolchain_file")"
    [ -n "$channel" ] || fail "no channel in $toolchain_file"

    if ! command -v rustup >/dev/null 2>&1; then
        if [ -x "$HOME/.cargo/bin/rustup" ]; then
            export PATH="$HOME/.cargo/bin:$PATH"
        else
            say "rustup not found, installing it"
            need curl
            curl --proto '=https' --tlsv1.2 --fail --silent --show-error https://sh.rustup.rs \
                | sh -s -- -y --profile minimal --default-toolchain none
            export PATH="$HOME/.cargo/bin:$PATH"
        fi
    fi

    if rustup toolchain list | grep -q "^${channel}-"; then
        say "Rust toolchain $channel already installed"
    else
        say "installing Rust toolchain $channel"
    fi
    # Idempotent: installs the toolchain or any missing component, otherwise does nothing.
    rustup toolchain install "$channel" --profile minimal --component rustfmt --component clippy

    # Inside the repository, rust-toolchain.toml selects the pinned toolchain.
    local got
    got="$(cd "$REPO_ROOT" && rustc --version)"
    case "$got" in
        "rustc $channel "*) say "rustc in the repository: $got" ;;
        *) fail "rustc in the repository reports '$got', expected $channel" ;;
    esac
    (cd "$REPO_ROOT" && cargo fmt --version && cargo clippy --version) \
        || fail "rustfmt or clippy is missing from toolchain $channel"
}

# ---------------------------------------------------------------------------
# 2. Godot
# ---------------------------------------------------------------------------
verify_sha512() {
    # verify_sha512 SUMS_FILE FILE: checks FILE against its line in SUMS_FILE.
    local sums="$1" file="$2" name expected actual
    name="$(basename "$file")"
    expected="$(awk -v n="$name" '$2 == n || $2 == "*" n { print $1 }' "$sums")"
    [ -n "$expected" ] || fail "$name is not listed in SHA512-SUMS.txt"
    actual="$(sha512sum "$file" | awk '{ print $1 }')"
    [ "$expected" = "$actual" ] || fail "SHA-512 mismatch for $name"
    say "SHA-512 verified: $name"
}

setup_godot() {
    need curl; need unzip; need sha512sum
    [ "$(uname -s)" = "Linux" ] && [ "$(uname -m)" = "x86_64" ] \
        || fail "this script installs the Linux x86_64 build only"

    local dest="$GODOT_HOME/$GODOT_TAG"
    local bin="$dest/$GODOT_BIN_NAME"
    local cache="$GODOT_HOME/downloads/$GODOT_TAG"
    mkdir -p "$dest" "$cache" "$BIN_DIR"

    if [ -x "$bin" ] && [ -f "$GODOT_TEMPLATE_DIR/version.txt" ]; then
        say "Godot $GODOT_TAG and its export templates are already installed"
    else
        [ -f "$cache/SHA512-SUMS.txt" ] || download "$GODOT_URL_BASE/SHA512-SUMS.txt" "$cache/SHA512-SUMS.txt"
    fi

    if [ ! -x "$bin" ]; then
        [ -f "$cache/$GODOT_ZIP" ] || download "$GODOT_URL_BASE/$GODOT_ZIP" "$cache/$GODOT_ZIP"
        verify_sha512 "$cache/SHA512-SUMS.txt" "$cache/$GODOT_ZIP"
        unzip -q -o "$cache/$GODOT_ZIP" -d "$dest"
        chmod +x "$bin"
        rm -f "$cache/$GODOT_ZIP"
    fi

    if [ ! -f "$GODOT_TEMPLATE_DIR/version.txt" ]; then
        [ -f "$cache/$GODOT_TPZ" ] || download "$GODOT_URL_BASE/$GODOT_TPZ" "$cache/$GODOT_TPZ"
        verify_sha512 "$cache/SHA512-SUMS.txt" "$cache/$GODOT_TPZ"
        # The .tpz file is a zip archive whose content sits in a directory "templates".
        local tmp="$cache/templates-unpack"
        rm -rf "$tmp"
        mkdir -p "$tmp"
        unzip -q -o "$cache/$GODOT_TPZ" -d "$tmp"
        [ -f "$tmp/templates/version.txt" ] || fail "unexpected layout of $GODOT_TPZ"
        mkdir -p "$(dirname "$GODOT_TEMPLATE_DIR")"
        rm -rf "$GODOT_TEMPLATE_DIR"
        mv "$tmp/templates" "$GODOT_TEMPLATE_DIR"
        rm -rf "$tmp" "$cache/$GODOT_TPZ"
    fi
    say "export templates: $GODOT_TEMPLATE_DIR ($(cat "$GODOT_TEMPLATE_DIR/version.txt"))"

    ln -sfn "$bin" "$BIN_DIR/godot"
    say "godot -> $bin"

    case ":$PATH:" in
        *":$BIN_DIR:"*) ;;
        *)
            export PATH="$BIN_DIR:$PATH"
            local line="export PATH=\"$BIN_DIR:\$PATH\""
            if [ -f "$HOME/.profile" ] && grep -qF "$line" "$HOME/.profile"; then
                :
            else
                printf '\n# Added by tools/setup.sh of Undermine Time\n%s\n' "$line" >> "$HOME/.profile"
                say "$BIN_DIR was not on PATH; added it to $HOME/.profile"
            fi
            ;;
    esac
}

# ---------------------------------------------------------------------------
# 3. Packages for drawing without a screen (tools/picture/render.sh)
# ---------------------------------------------------------------------------
setup_picture_packages() {
    [ "${SKIP_PICTURE_PACKAGES:-0}" = "1" ] && { say "picture packages: skipped"; return 0; }
    local missing=()
    command -v xvfb-run >/dev/null 2>&1 || missing+=(xvfb)
    # Mesa's software renderer (llvmpipe) is part of the Mesa DRI drivers.
    if command -v dpkg-query >/dev/null 2>&1; then
        local p
        for p in libgl1 libgl1-mesa-dri libglx-mesa0; do
            dpkg-query -W -f='${Status}' "$p" 2>/dev/null | grep -q 'install ok installed' || missing+=("$p")
        done
    fi
    if [ "${#missing[@]}" -eq 0 ]; then
        say "picture packages: xvfb and Mesa are installed"
        return 0
    fi
    say "picture packages missing: ${missing[*]}"
    if command -v apt-get >/dev/null 2>&1 && [ "$(id -u)" = "0" ]; then
        if apt-get update -q && DEBIAN_FRONTEND=noninteractive apt-get install -y -q --no-install-recommends "${missing[@]}"; then
            say "picture packages installed"
        else
            say "WARNING: apt-get could not install ${missing[*]}; tools/picture/render.sh will not work"
        fi
    else
        say "WARNING: not root or no apt-get; install ${missing[*]} by hand for tools/picture/render.sh"
    fi
}

# ---------------------------------------------------------------------------
# 4. Check
# ---------------------------------------------------------------------------
verify_godot() {
    local version
    version="$(godot --headless --version)" || fail "godot --headless --version failed"
    say "godot --headless --version: $version"
    case "$version" in
        4.7.*) ;;
        *) fail "expected Godot 4.7, got $version" ;;
    esac
}

setup_rust
setup_godot
setup_picture_packages
verify_godot
say "done"
