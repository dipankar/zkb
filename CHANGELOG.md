# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed
- `zkb tag rename` now rewrites matching inline tags, refreshes affected mirrors and search results, and merges into an existing destination tag.

### Security
- Upgraded dependencies to clear current RustSec advisories: rusqlite 0.44 (bundled SQLite via libsqlite3-sys 0.41), object_store 0.14 (quick-xml 0.41), rmcp 3, git2 0.21, and indicatif 0.18 (drops the unmaintained number_prefix)

### Changed
- Minimum supported Rust version is now 1.89 (required by rusqlite 0.41+)

## [0.1.7] - 2026-05-07

### Fixed
- Revert x86_64-apple-darwin release build back to `macos-13` (cross-compilation from `macos-latest` fails on OpenSSL architecture mismatch)

## [0.1.6] - 2026-05-07

### Fixed
- Fixed Dockerfile `ARG APP_NAME` scope so `strip` no longer errors on a directory
- Switched x86_64-apple-darwin release build to `macos-latest` (cross-compile) to avoid macos-13 queue delays
- Added `CARGO_PROFILE_RELEASE_LTO=thin` in Docker build to reduce memory pressure

## [0.1.5] - 2026-05-07

### Fixed
- Added `Unicode-3.0` and `BSD-2-Clause` to `deny.toml` license allowlist

## [0.1.4] - 2026-05-07

### Fixed
- Regenerated `Cargo.lock` after version bump to fix `--locked` CI builds
- Added `RUSTSEC-2025-0119` ignore to `deny.toml` (`number_prefix` unmaintained, non-security)

## [0.1.3] - 2026-05-07

### Security
- Updated `rustls-webpki` to 0.103.13 (RUSTSEC-2026-0104, RUSTSEC-2026-0098, RUSTSEC-2026-0099)
- Updated `git2` to 0.20 (RUSTSEC-2026-0008)
- Updated `rand` transitive dependencies (RUSTSEC-2026-0097)

### Changed
- Bumped workspace version to 0.1.3 to sync with release tag

## [0.1.1] - 2026-05-07

### Added
- Production readiness assessment and remediation plan
- LICENSE-MIT and LICENSE-APACHE-2.0 files
- CHANGELOG.md
- Expanded .gitignore for IDE and OS artifacts
- GitHub Actions CI workflow for testing, linting, and formatting
- GitHub Actions release workflow for cross-platform binaries
- GitHub Actions audit workflow for cargo-deny and cargo-audit
- deny.toml for license/advisory/ban policy configuration
- Dockerfile and .dockerignore for containerized deployment
- Body size limits on attachment uploads
- Input validation for query parameters (limit clamping)
- CORS origin allowlist configuration
- Tracing subscriber initialization in server
- Structured logging middleware for HTTP requests

### Security
- Fixed `$EDITOR` command injection vulnerability in CLI
- Added filename sanitization for attachment uploads
- Restricted CORS to configurable origins instead of `Any`

### Fixed
- Server error details now logged before returning generic 500s
- Pack compaction now updates DB offsets after compaction

## [0.1.0] - 2026-05-06

### Added
- Initial release of the zkb (Zettelkasten Knowledge Base) system
- 15-crate Rust workspace with clean architectural boundaries
- SQLite canonical storage with filesystem mirror and advisory locks
- Multi-tenant vault support via `--tenant`
- 4 strict note types: permanent, fleeting, literature, structure
- WikiLink and Folgezettel graph navigation
- FTS5 full-text search with multi-hop retrieval
- Health scoring algorithm (0-100) with 6 weighted metrics
- Graph analytics: PageRank, degree centrality, community detection
- S3 backup/restore with zstd compression
- REST API server via Axum with CORS support
- MCP server with 18 tools for AI agent integration
- zkb-lib facade for external consumers
- Comprehensive documentation site via MkDocs
- install.sh for cargo-based installation
- 171+ unit tests across 27 source files
