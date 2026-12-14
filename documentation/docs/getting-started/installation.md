# Installation

## Prebuilt binaries

Each tagged release on [GitHub Releases](https://github.com/dipankar/zkb/releases) ships a `zkb` binary for:

- Linux x86_64 (`zkb-x86_64-unknown-linux-gnu.tar.gz`)
- macOS Apple Silicon (`zkb-aarch64-apple-darwin.tar.gz`)
- Windows x86_64 (`zkb-x86_64-pc-windows-msvc.zip`)

Download the archive for your platform, extract it, rename the binary to `zkb` (`zkb.exe` on Windows) and put it on your `PATH`.

For other platforms, build from source.

## Install with Cargo

zkb is not published on crates.io. Install the CLI straight from the repository:

```bash
cargo install --git https://github.com/dipankar/zkb zkb-cli
```

This builds the `zkb` binary and installs it to `~/.cargo/bin/`.

### Requirements

- **Rust 1.89** or later (edition 2024)
- A C compiler and CMake (for the bundled SQLite and vendored libgit2 builds)

## Build from source

### Install script

```bash
git clone https://github.com/dipankar/zkb.git
cd zkb
./install.sh
```

The install script will:

1. Check for a Rust installation
2. Build zkb in release mode
3. Copy the binary to `~/.cargo/bin/`

```bash
./install.sh --help              # Show help
./install.sh --debug             # Build in debug mode (faster compilation)
./install.sh --install-dir ~/bin # Custom installation directory
```

### Manual build

```bash
git clone https://github.com/dipankar/zkb.git
cd zkb
cargo build --release
```

The binary will be at `target/release/zkb`. To put it on your `PATH`:

```bash
cargo install --path crates/zkb-cli
```

### Docker

The repository includes a multi-stage `Dockerfile` with a `cli` target (entrypoint `zkb`) and a `server` target (runs `zkb serve`, port 3847):

```bash
docker build --target cli -t zkb .
docker run --rm zkb --help
```

Both images keep the tenant registry and vaults under `/data` (`ZKB_ROOT=/data`). The server image runs `zkb serve --bind 0.0.0.0` and needs an existing tenant named by `ZKB_TENANT`:

```bash
docker build --target server -t zkb-server .
docker volume create zkb-data
docker run --rm -v zkb-data:/data --entrypoint zkb zkb-server tenant create my-kb
docker run --rm -v zkb-data:/data -e ZKB_TENANT=my-kb -p 3847:3847 zkb-server
```

The REST API has no authentication; only publish the port where that is acceptable.

### Verify installation

```bash
zkb --version
zkb --help
```

## Workspace Structure

zkb is organized as a Cargo workspace under `crates/`:

| Crate | Purpose |
|-------|---------|
| `zkb-core` | Domain types, parsers, quality rules, metric types |
| `zkb-storage` | SQLite vault, filesystem mirror, write lock, tenant registry, pack files |
| `zkb-notes` | Note CRUD, attachments, promotion, folgezettel, daily notes, import, templates |
| `zkb-search` | Full-text search and context retrieval (search + one-hop link expansion) |
| `zkb-synthesis` | Health scoring, synthesis, graph metrics |
| `zkb-git` | Git-aware vault reconciliation |
| `zkb-skills` | Embedded Claude Code skill and install logic |
| `zkb-templates` | Built-in note templates |
| `zkb-api` | Shared HTTP request/response types |
| `zkb-server` | Axum-based HTTP REST server |
| `zkb-backup` | S3 backup and restore with zstd compression |
| `zkb-mcp` | Model Context Protocol server for AI agent integration |
| `zkb-lib` | Single-dependency facade for Rust programs embedding zkb |
| `zkb-cli` | Clap-based command-line interface (the `zkb` binary) |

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

CI builds and tests zkb on Linux (stable Rust and the 1.89 minimum). Release binaries are built for Linux x86_64, macOS Apple Silicon and Windows x86_64.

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

zkb requires Rust 1.89 or later (edition 2024). Check your version:

```bash
rustc --version
```

Update if needed:

```bash
rustup update stable
```
