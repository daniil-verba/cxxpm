#!/usr/bin/env bash

set -euo pipefail

GREEN='\033[0;32m'
RED='\033[0;31m'
BLUE='\033[0;34m'
NC='\033[0m'

INSTALL_DIR="${INSTALL_DIR:-/usr/local/bin}"
BINARY_NAME="cxxpm"
TARGET_PATH="$INSTALL_DIR/$BINARY_NAME"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SOURCE_BINARY="$SCRIPT_DIR/target/release/$BINARY_NAME"

log_info() { echo -e "${BLUE}-->${NC} $1"; }
log_error() { echo -e "${RED}Error:${NC} $1" >&2; }
log_success() { echo -e "${GREEN}-->${NC} $1"; }

run_privileged() {
    if [ "$(id -u)" -eq 0 ]; then
        "$@"
    elif command -v sudo >/dev/null 2>&1; then
        sudo "$@"
    else
        log_error "Permission denied for '$1'. Re-run with sufficient permissions or set INSTALL_DIR."
        exit 1
    fi
}

uninstall() {
    log_info "Uninstalling $BINARY_NAME from $TARGET_PATH..."
    if [ -f "$TARGET_PATH" ]; then
        if [ -w "$TARGET_PATH" ] || [ -w "$INSTALL_DIR" ]; then
            rm -f "$TARGET_PATH"
        else
            run_privileged rm -f "$TARGET_PATH"
        fi
        log_success "$BINARY_NAME has been removed from $TARGET_PATH."
    else
        log_error "$BINARY_NAME is not found in $INSTALL_DIR (already uninstalled)."
        exit 1
    fi
}

if [ "${1:-}" = "--uninstall" ] || [ "${1:-}" = "-u" ]; then
    uninstall
    exit 0
fi

if [ ! -f "$SCRIPT_DIR/Cargo.toml" ]; then
    log_error "Cargo.toml not found in '$SCRIPT_DIR'. Run install.sh from the repository."
    exit 1
fi

if ! command -v cargo >/dev/null 2>&1; then
    log_error "'cargo' is not installed. Install Rust from https://rustup.rs and try again."
    exit 1
fi

log_info "Building cxxpm in release mode..."
cd "$SCRIPT_DIR"
cargo build --release

if [ ! -f "$SOURCE_BINARY" ]; then
    log_error "Built binary '$SOURCE_BINARY' not found."
    exit 1
fi

log_info "Installing $BINARY_NAME to $TARGET_PATH..."
if mkdir -p "$INSTALL_DIR" 2>/dev/null && [ -w "$INSTALL_DIR" ]; then
    cp "$SOURCE_BINARY" "$TARGET_PATH"
    chmod +x "$TARGET_PATH"
else
    run_privileged mkdir -p "$INSTALL_DIR"
    run_privileged cp "$SOURCE_BINARY" "$TARGET_PATH"
    run_privileged chmod +x "$TARGET_PATH"
fi

log_success "Success! $BINARY_NAME installed to $TARGET_PATH"
echo "You can now use it anywhere by typing: $BINARY_NAME"
