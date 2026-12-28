#!/usr/bin/env bash

set -euo pipefail

GREEN='\033[0;32m'
RED='\033[0;31m'
BLUE='\033[0;34m'
NC='\033[0m'

INSTALL_DIR="${INSTALL_DIR:-/usr/local/bin}"
BINARY_NAME="cxxpm"
TARGET_PATH="$INSTALL_DIR/$BINARY_NAME"

log_info() { echo -e "${BLUE}-->${NC} $1"; }
log_error() { echo -e "${RED}Error:${NC} $1" >&2; }
log_success() { echo -e "${GREEN}-->${NC} $1"; }

log_info "Uninstalling $BINARY_NAME from $TARGET_PATH..."

if [ ! -f "$TARGET_PATH" ]; then
    log_error "$BINARY_NAME is not found in $INSTALL_DIR. It might not be installed."
    exit 1
fi

if [ -w "$TARGET_PATH" ] || [ -w "$INSTALL_DIR" ]; then
    rm -f "$TARGET_PATH"
elif command -v sudo >/dev/null 2>&1; then
    sudo rm -f "$TARGET_PATH"
else
    log_error "Permission denied. Re-run with sufficient permissions or set INSTALL_DIR."
    exit 1
fi

log_success "$BINARY_NAME has been successfully removed."
