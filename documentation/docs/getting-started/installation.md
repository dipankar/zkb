# Installation

## Requirements

- **Rust 1.85** or later (edition 2024)
- A C compiler (for SQLite bundled build)

## Quick Install

The easiest way to install zkb:

```bash
git clone https://github.com/user/zkb.git
cd zkb
./install.sh
```

The install script will:

1. Check for Rust installation
2. Build zkb in release mode
3. Install the binary to `~/.cargo/bin/`

### Install Script Options

```bash
./install.sh --help              # Show help
./install.sh --debug             # Build in debug mode (faster compilation)
./install.sh --install-dir ~/bin # Custom installation directory
```

## Manual Installation

### Clone and Build

```bash
git clone https://github.com/user/zkb.git
cd zkb
cargo build --release
```

The binary will be at `target/release/zkb`.

### Install to PATH

```bash
cargo install --path crates/zkb-cli
```

This installs the `zkb` binary to `~/.cargo/bin/`, which should be in your PATH.

### Verify Installation

```bash
zkb --version
zkb --help
```

## Workspace Structure

zkb is organized as a Cargo workspace with 8 crates:

| Crate | Purpose |
|-------|---------|
| `zkb-core` | Domain types, note models, and shared logic |
| `zkb-storage` | SQLite database, vault config, pack file storage |
| `zkb-ops` | Business operations (health, synthesis, retrieval) |
| `zkb-api` | Public API layer consumed by CLI and server |
| `zkb-server` | Axum-based HTTP REST server |
| `zkb-cli` | Clap-based command-line interface (the `zkb` binary) |
| `zkb-backup` | Backup and restore operations |
| `zkb-mcp` | Model Context Protocol server for AI agent integration |

## Build Options

### Debug Build

For development with faster compilation:

```bash
cargo build
# Binary at target/debug/zkb
```

### Release Build

Optimized build with LTO:

```bash
cargo build --release
# Binary at target/release/zkb
```

The release build includes:

- Link-time optimization (LTO)
- Single codegen unit
- Binary stripping

## Platform Support

zkb is tested on:

- Linux (x86_64, aarch64)
- macOS (x86_64, Apple Silicon)
- Windows (x86_64)

## Dependencies

zkb bundles SQLite and uses these key dependencies:

| Dependency | Purpose |
|------------|---------|
| SQLite | Database storage with FTS5 |
| BLAKE3 | Content hashing |
| Axum | HTTP server |
| Clap | CLI parsing |
| Tokio | Async runtime |
| rmcp | MCP server support |

All dependencies are managed through Cargo and built automatically.

## Troubleshooting

### SQLite Build Errors

If you encounter SQLite build errors, ensure you have a C compiler installed:

=== "Linux"
    ```bash
    sudo apt install build-essential
    # or
    sudo dnf install gcc
    ```

=== "macOS"
    ```bash
    xcode-select --install
    ```

=== "Windows"
    Install Visual Studio Build Tools with C++ support.

### Rust Version

zkb requires Rust 1.85 or later (edition 2024). Check your version:

```bash
rustc --version
```

Update if needed:

```bash
rustup update stable
```
