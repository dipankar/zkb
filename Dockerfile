# syntax=docker/dockerfile:1

# Multi-stage build for zkb server and CLI.
# git2 uses vendored-libgit2, so no runtime libgit2 dependency is needed.

ARG RUST_VERSION=1.94
ARG APP_NAME=zkb

# =============================================================================
# Builder stage
# =============================================================================
FROM rust:${RUST_VERSION}-slim-bookworm AS builder
ARG APP_NAME

# Install build dependencies for openssl, cmake (required by vendored libgit2),
# and other C libraries.
RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential \
    cmake \
    pkg-config \
    libssl-dev \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy workspace manifests first for layer caching
COPY Cargo.toml Cargo.lock ./
COPY crates/ ./crates/
COPY examples/ ./examples/

# Build the release binaries.
# Use thin LTO and multiple codegen units to avoid OOM in constrained CI runners.
RUN CARGO_PROFILE_RELEASE_LTO=thin CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
    cargo build --workspace --locked --release \
    && strip target/release/${APP_NAME}

# =============================================================================
# Runtime stage — Server
# =============================================================================
FROM debian:bookworm-slim AS server

# Install only runtime dependencies (ca-certificates for TLS, libssl3)
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# Create non-root user and a data directory it owns. The tenant registry
# and vaults live under /data (mount a volume there to persist them).
RUN useradd -m -u 1000 -s /bin/sh zkb \
    && mkdir -p /data && chown zkb:zkb /data
ENV ZKB_ROOT=/data

WORKDIR /data

# Copy the server binary
COPY --from=builder /app/target/release/zkb /usr/local/bin/zkb

# Expose the default server port
EXPOSE 3847

USER zkb

ENTRYPOINT ["/usr/local/bin/zkb"]
# `serve` binds to 127.0.0.1 by default, which is unreachable from outside a
# container. Requires an existing tenant, selected with ZKB_TENANT.
CMD ["serve", "--bind", "0.0.0.0"]

# =============================================================================
# Runtime stage — CLI (optional, can be used separately)
# =============================================================================
FROM debian:bookworm-slim AS cli

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

RUN useradd -m -u 1000 -s /bin/sh zkb \
    && mkdir -p /data && chown zkb:zkb /data
ENV ZKB_ROOT=/data

WORKDIR /data

COPY --from=builder /app/target/release/zkb /usr/local/bin/zkb

USER zkb

ENTRYPOINT ["/usr/local/bin/zkb"]
