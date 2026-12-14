#!/usr/bin/env bash
#
# zkb installation script
# Builds and installs zkb from source.
# Run from a clone of https://github.com/dipankar/zkb
# Prebuilt binaries: https://github.com/dipankar/zkb/releases
#

set -euo pipefail

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Print functions
info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

error() {
    echo -e "${RED}[ERROR]${NC} $1"
    exit 1
}

# Default installation directory
INSTALL_DIR="${CARGO_HOME:-$HOME/.cargo}/bin"

# Parse arguments
BUILD_TYPE="release"
SKIP_BUILD=false

while [[ $# -gt 0 ]]; do
    case $1 in
        --debug)
            BUILD_TYPE="debug"
            shift
            ;;
        --install-dir)
            INSTALL_DIR="$2"
            shift 2
            ;;
        --help|-h)
            echo "Usage: ./install.sh [OPTIONS]"
            echo ""
            echo "Options:"
            echo "  --debug         Build in debug mode (faster compilation)"
            echo "  --install-dir   Custom installation directory (default: ~/.cargo/bin)"
            echo "  -h, --help      Show this help message"
            exit 0
            ;;
        *)
            error "Unknown option: $1"
            ;;
    esac
done

echo ""
echo "  ╔═══════════════════════════════════════╗"
echo "  ║           zkb installer               ║"
echo "  ║   Zettelkasten Knowledge Base CLI     ║"
echo "  ╚═══════════════════════════════════════╝"
echo ""

# Check for Rust
info "Checking for Rust installation..."
if ! command -v rustc &> /dev/null; then
    error "Rust is not installed. Please install Rust first:

    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

Then run this script again."
fi

RUST_VERSION=$(rustc --version | cut -d' ' -f2)
info "Found Rust $RUST_VERSION"

# Check Rust version (need 1.88+)
REQUIRED_VERSION="1.88.0"
if [ "$(printf '%s\n' "$REQUIRED_VERSION" "$RUST_VERSION" | sort -V | head -n1)" != "$REQUIRED_VERSION" ]; then
    warn "Rust $RUST_VERSION may be too old. zkb requires Rust 1.88+"
    warn "Consider running: rustup update stable"
fi

# Check for Cargo
if ! command -v cargo &> /dev/null; then
    error "Cargo is not installed. Please install Rust with Cargo."
fi

# Ensure we're in the project directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

if [[ ! -f "Cargo.toml" ]]; then
    error "Cargo.toml not found. Please run this script from the zkb project root."
fi

# Build
info "Building zkb in $BUILD_TYPE mode..."
if [[ "$BUILD_TYPE" == "release" ]]; then
    cargo build --release --package zkb-cli
    BINARY_PATH="target/release/zkb"
else
    cargo build --package zkb-cli
    BINARY_PATH="target/debug/zkb"
fi

if [[ ! -f "$BINARY_PATH" ]]; then
    error "Build failed. Binary not found at $BINARY_PATH"
fi

success "Build completed!"

# Install
info "Installing to $INSTALL_DIR..."

# Create install directory if needed
mkdir -p "$INSTALL_DIR"

# Copy binary
cp "$BINARY_PATH" "$INSTALL_DIR/zkb"
chmod +x "$INSTALL_DIR/zkb"

success "zkb installed to $INSTALL_DIR/zkb"

# Check if install dir is in PATH
if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
    warn "$INSTALL_DIR is not in your PATH"
    echo ""
    echo "Add it to your shell configuration:"
    echo ""
    echo "  # For bash (~/.bashrc):"
    echo "  export PATH=\"$INSTALL_DIR:\$PATH\""
    echo ""
    echo "  # For zsh (~/.zshrc):"
    echo "  export PATH=\"$INSTALL_DIR:\$PATH\""
    echo ""
    echo "  # For fish (~/.config/fish/config.fish):"
    echo "  set -gx PATH \"$INSTALL_DIR\" \$PATH"
    echo ""
fi

# Verify installation
if command -v zkb &> /dev/null; then
    echo ""
    success "Installation complete!"
    echo ""
    zkb --version
    echo ""
    echo "Get started:"
    echo "  zkb tenant create my-kb"
    echo "  zkb -T my-kb note create \"My First Note\" -c \"Hello, Zettelkasten\""
    echo ""
    echo "For help:"
    echo "  zkb --help"
    echo ""
else
    echo ""
    success "Binary installed. Restart your shell or run:"
    echo "  source ~/.bashrc  # or ~/.zshrc"
    echo ""
fi
