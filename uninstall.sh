#!/usr/bin/env bash

set -euo pipefail

GREEN='\033[0;32m'
RED='\033[0;31m'
BLUE='\033[0;34m'
NC='\033[0m'

CXXPM_HOME="${CXXPM_HOME:-$HOME/.cxxpm}"
BIN_DIR="${INSTALL_DIR:-$CXXPM_HOME/bin}"
BINARY_NAME="cxxpm"
TARGET_PATH="$BIN_DIR/$BINARY_NAME"
ENV_FILE="$CXXPM_HOME/env"
FISH_CONFIG="$HOME/.config/fish/conf.d/cxxpm.fish"
MARKER_START="# >>> cxxpm initialize >>>"
MARKER_END="# <<< cxxpm initialize <<<"

log_info() { echo -e "${BLUE}-->${NC} $1"; }
log_error() { echo -e "${RED}Error:${NC} $1" >&2; }
log_success() { echo -e "${GREEN}-->${NC} $1"; }

remove_profile_block() {
    local profile_file="$1"
    [ -f "$profile_file" ] || return 0
    grep -Fq "$MARKER_START" "$profile_file" 2>/dev/null || return 0

    local tmp_file="$profile_file.cxxpm.tmp.$$"
    awk -v start="$MARKER_START" -v end="$MARKER_END" '
        $0 == start { skip = 1; next }
        $0 == end { skip = 0; next }
        !skip { print }
    ' "$profile_file" > "$tmp_file"
    cat "$tmp_file" > "$profile_file"
    rm -f "$tmp_file"
}

log_info "Uninstalling $BINARY_NAME..."

found=0
if [ -f "$TARGET_PATH" ]; then
    rm -f "$TARGET_PATH"
    found=1
fi

log_info "Removing PATH configuration..."
for profile_file in \
    "$HOME/.profile" \
    "$HOME/.bashrc" \
    "$HOME/.bash_profile" \
    "$HOME/.zshrc" \
    "$HOME/.zprofile"; do
    remove_profile_block "$profile_file"
done

rm -f "$ENV_FILE" "$FISH_CONFIG"
if [ -d "$BIN_DIR" ] && [ -z "$(ls -A "$BIN_DIR" 2>/dev/null)" ]; then
    rmdir "$BIN_DIR" 2>/dev/null || true
fi
rmdir "$CXXPM_HOME" 2>/dev/null || true

if [ "$found" -eq 1 ]; then
    log_success "$BINARY_NAME has been successfully removed."
    echo "Open a new terminal to refresh your PATH."
else
    log_error "$BINARY_NAME is not found in $BIN_DIR. It might not be installed."
    exit 1
fi
