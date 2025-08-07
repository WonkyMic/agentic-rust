# Universal Dockerfile for Agentic Organization CLI
# Automatically adapts to target platform and build configuration

ARG PLATFORM=linux/amd64
ARG BUILD_TARGET=release
ARG RUST_VERSION=1.83

# Builder stage with automatic platform detection
FROM --platform=$PLATFORM rust:${RUST_VERSION}-slim as builder

# Install build dependencies (adjusted for target platform)
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    libpq-dev \
    build-essential \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Install nightly toolchain for edition2024 support
RUN rustup toolchain install nightly && rustup default nightly

# Platform-specific optimizations
ARG PLATFORM
RUN case "$PLATFORM" in \
    "linux/arm64") \
        echo "Configuring ARM64 optimizations for Raspberry Pi" && \
        export RUSTFLAGS="-C target-cpu=native -C opt-level=3 -C link-arg=-s" \
        ;; \
    "linux/amd64") \
        echo "Configuring x86_64 optimizations for development" && \
        export RUSTFLAGS="-C target-cpu=native -C opt-level=2" \
        ;; \
    esac

# Copy dependency manifests first (better layer caching)
COPY Cargo.toml Cargo.lock ./
COPY core/Cargo.toml ./core/
COPY orchestrator/Cargo.toml ./orchestrator/
COPY departments/statistics/Cargo.toml ./departments/statistics/
COPY cli/Cargo.toml ./cli/
COPY llm-service/Cargo.toml ./llm-service/
COPY api-server/Cargo.toml ./api-server/
COPY mcp-server/Cargo.toml ./mcp-server/

# Pre-build dependencies only (this layer rarely changes)
RUN mkdir -p core/src orchestrator/src departments/statistics/src cli/src llm-service/src api-server/src mcp-server/src && \
    echo "fn main() {}" > core/src/lib.rs && \
    echo "fn main() {}" > orchestrator/src/lib.rs && \
    echo "fn main() {}" > departments/statistics/src/lib.rs && \
    echo "fn main() {}" > cli/src/main.rs && \
    echo "fn main() {}" > llm-service/src/lib.rs && \
    echo "fn main() {}" > api-server/src/main.rs && \
    echo "fn main() {}" > mcp-server/src/main.rs && \
    cargo build --release --features postgres && \
    rm -rf core/src orchestrator/src departments/statistics/src cli/src llm-service/src api-server/src mcp-server/src

# Copy actual source code
COPY core/src ./core/src
COPY orchestrator/src ./orchestrator/src
COPY departments/statistics/src ./departments/statistics/src
COPY cli/src ./cli/src
COPY llm-service/src ./llm-service/src
COPY api-server/src ./api-server/src
COPY mcp-server/src ./mcp-server/src
COPY infrastructure/database ./infrastructure/database

# Build the actual applications
ARG BUILD_TARGET
RUN if [ "$BUILD_TARGET" = "debug" ]; then \
        cargo build --bin agentic --bin agentic-api-server --bin agentic-mcp-server --features postgres; \
        cp target/debug/agentic target/release/agentic; \
        cp target/debug/agentic-api-server target/release/agentic-api-server; \
        cp target/debug/agentic-mcp-server target/release/agentic-mcp-server; \
    else \
        cargo build --release --bin agentic --bin agentic-api-server --bin agentic-mcp-server --features postgres; \
    fi

# Runtime stage (minimal)
FROM --platform=$PLATFORM debian:bookworm-slim

# Install only runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    libpq5 \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd -r agentic \
    && useradd -r -g agentic agentic

WORKDIR /app

# Copy applications and database schema
COPY --from=builder /app/target/release/agentic /usr/local/bin/agentic
COPY --from=builder /app/target/release/agentic-api-server /usr/local/bin/agentic-api-server
COPY --from=builder /app/target/release/agentic-mcp-server /usr/local/bin/agentic-mcp-server
COPY --from=builder /app/infrastructure/database ./infrastructure/database

# Set ownership and switch to non-root user
RUN chown -R agentic:agentic /app
USER agentic

# Health check
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD agentic status || exit 1

# Expose ports (CLI internal, API external)
EXPOSE 8080

# Default command - can be overridden in docker-compose
CMD ["agentic-api-server"]
