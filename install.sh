#!/usr/bin/env bash

set -euo pipefail

GREEN='\033[0;32m'
RED='\033[0;31m'
BLUE='\033[0;34m'
NC='\033[0m'

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CXXPM_HOME="${CXXPM_HOME:-$HOME/.cxxpm}"
BIN_DIR="${INSTALL_DIR:-$CXXPM_HOME/bin}"
BINARY_NAME="cxxpm"
TARGET_PATH="$BIN_DIR/$BINARY_NAME"
ENV_FILE="$CXXPM_HOME/env"
SOURCE_BINARY="$SCRIPT_DIR/target/release/$BINARY_NAME"
MARKER_START="# >>> cxxpm initialize >>>"
MARKER_END="# <<< cxxpm initialize <<<"

export CXXPM_HOME
if [ -n "${INSTALL_DIR:-}" ]; then
    export INSTALL_DIR
fi

log_info() { echo -e "${BLUE}-->${NC} $1"; }
log_error() { echo -e "${RED}Error:${NC} $1" >&2; }
log_success() { echo -e "${GREEN}-->${NC} $1"; }

if [ "${1:-}" = "--uninstall" ] || [ "${1:-}" = "-u" ]; then
    exec "$SCRIPT_DIR/uninstall.sh"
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
mkdir -p "$BIN_DIR"
cp "$SOURCE_BINARY" "$TARGET_PATH"
chmod +x "$TARGET_PATH"

mkdir -p "$CXXPM_HOME"
cat > "$ENV_FILE" <<EOF
#!/bin/sh
# cxxpm shell setup
case ":\$PATH:" in
    *":$BIN_DIR:"*) ;;
    *) export PATH="$BIN_DIR:\$PATH" ;;
esac
EOF
chmod +x "$ENV_FILE"

add_profile_block() {
    local profile_file="$1"
    if grep -Fq "$MARKER_START" "$profile_file" 2>/dev/null; then
        return
    fi
    {
        printf '\n%s\n' "$MARKER_START"
        printf 'if [ -f "%s" ]; then\n' "$ENV_FILE"
        printf '    . "%s"\n' "$ENV_FILE"
        printf 'fi\n'
        printf '%s\n' "$MARKER_END"
    } >> "$profile_file"
}

log_info "Updating PATH in shell profiles..."
touch "$HOME/.profile"
add_profile_block "$HOME/.profile"

if [ -f "$HOME/.bashrc" ] || command -v bash >/dev/null 2>&1; then
    touch "$HOME/.bashrc"
    add_profile_block "$HOME/.bashrc"
fi
if [ -f "$HOME/.bash_profile" ]; then
    add_profile_block "$HOME/.bash_profile"
fi
if [ -f "$HOME/.zshrc" ] || [ -f "$HOME/.zprofile" ] || command -v zsh >/dev/null 2>&1; then
    if [ -f "$HOME/.zshrc" ] || command -v zsh >/dev/null 2>&1; then
        touch "$HOME/.zshrc"
        add_profile_block "$HOME/.zshrc"
    fi
    if [ -f "$HOME/.zprofile" ]; then
        add_profile_block "$HOME/.zprofile"
    fi
fi

if command -v fish >/dev/null 2>&1 || [ -d "$HOME/.config/fish" ]; then
    FISH_CONF_DIR="$HOME/.config/fish/conf.d"
    mkdir -p "$FISH_CONF_DIR"
    cat > "$FISH_CONF_DIR/cxxpm.fish" <<EOF
if not contains -- "$BIN_DIR" \$PATH
    set -gx PATH "$BIN_DIR" \$PATH
end
EOF
fi

log_success "Success! $BINARY_NAME installed to $TARGET_PATH"
echo "PATH configuration was added to your shell profiles."
echo "To use cxxpm in the current shell, run:"
echo "    source \"$ENV_FILE\""
echo "or open a new terminal and run: cxxpm --version"
