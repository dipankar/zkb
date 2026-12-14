# AGENTS.md

Guidance for coding agents (and people) working in this repository. Read [CONTRIBUTING.md](https://github.com/dipankar/.github/blob/main/CONTRIBUTING.md) for the pull request flow.

## Commands

These match `.github/workflows/ci.yml`. CI runs them on stable and on the MSRV (Rust 1.89, set in `Cargo.toml`).

```sh
cargo build --workspace --locked
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --locked --all-targets -- -D warnings
```

Run a single crate's tests with `cargo test -p <crate> --locked` (for example `-p zkb-notes`). Run the CLI with `cargo run -p zkb-cli -- <args>` (the binary is `zkb`). `.github/workflows/audit.yml` runs `cargo deny` and `cargo audit` when `Cargo.toml` or `Cargo.lock` change. Its config is `deny.toml`.

## Layout

A Cargo workspace (edition 2024). Each crate's `Cargo.toml` has a one-line description.

- `crates/zkb-core`: domain types and parsers (notes, wiki-links, tags)
- `crates/zkb-storage`: SQLite store, vault, tenant registry, filesystem mirror (`db/schema.rs` holds the schema)
- `crates/zkb-notes`: note CRUD, attachments, promotion, daily notes, import, templates, graph, research
- `crates/zkb-search`: full-text search and retrieval
- `crates/zkb-synthesis`: health scoring, synthesis, graph metrics
- `crates/zkb-lib`: single-dependency facade; `src/actions/` is the shared action layer used by the CLI and MCP server
- `crates/zkb-cli`: the `zkb` binary (`src/cli.rs` for clap definitions, `src/commands/` per command, `src/error.rs` for exit codes)
- `crates/zkb-mcp`: stdio MCP server; `crates/zkb-server`: HTTP REST server (`zkb serve`)
- `crates/zkb-backup`: S3-compatible backup and restore; `crates/zkb-git`: git-aware reconcile
- `crates/zkb-skills`: the embedded Claude Code skill (`skills/zkb/`); `crates/zkb-templates`: built-in note templates
- `examples/lib_consumer`: smoke test that uses only `zkb-lib`
- `documentation/`: MkDocs site (`mkdocs.yml`, `docs/`)

## Conventions

- Put new behaviour in the action layer (`crates/zkb-lib/src/actions/`) or the domain crates, and keep `crates/zkb-cli/src/commands/` thin, so the CLI and MCP server stay in step.
- `unsafe` code is denied workspace-wide. Clippy runs with `-D warnings` on all targets.
- Tests must not need network access or a real S3 bucket. Use `tempfile` vaults (`Vault::init` in a `TempDir`), as the existing tests do.
- Update `CHANGELOG.md` (Keep a Changelog format) under `[Unreleased]` for user-visible changes.

### CLI output and errors

zkb mostly follows the shared contract of the agent CLIs: JSON results on stdout, JSON errors on stderr, documented exit codes. Known differences:

- Output is human-readable by default. JSON needs `-o json` / `--output json` (or `ZKB_OUTPUT=json`), and errors are plain text on stderr unless JSON is selected.
- The JSON error is `{"success": false, "error": {"code", "message", "hint"}}`.
- Exit codes (`crates/zkb-cli/src/error.rs`): `0` ok, `1` general, `2` usage, `3` configuration (no or unknown tenant, uninitialised vault, S3 settings), `4` not found, `5` vault busy (safe to retry), `6` network or remote storage.

Don't change these in passing. Convergence across the CLIs is being discussed in https://github.com/dipankar/.github/discussions/3.

## What not to touch

- `README.md`, `LICENSE-MIT` and `LICENSE-APACHE`.
- `.github/workflows/release.yml`, `Dockerfile` and version numbers, unless the issue is about them. Releases are cut by the maintainer.
- `deny.toml` and `Cargo.lock`, beyond what your change needs.
- Existing SQLite schema in `crates/zkb-storage/src/db/schema.rs`. Vaults on disk depend on it, so add migrations rather than edit tables.

## Picking work

Open issues are on the roadmap board: https://github.com/users/dipankar/projects/4. Issues labelled `agent-ready` name the files involved and list acceptance criteria. Start with those, and follow each issue's "Done when" checklist and test commands. Comment on the issue before starting so work isn't duplicated.
