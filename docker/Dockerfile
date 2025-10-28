# Multi-stage build for MyGit server

# Build stage
FROM rust:1.84-bookworm AS builder

WORKDIR /build

# Copy manifests
COPY Cargo.toml ./
COPY crates/ ./crates/

# Build release binary
RUN cargo build --release -p git-server

# Runtime stage
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && \
    apt-get install -y ca-certificates git && \
    rm -rf /var/lib/apt/lists/*

# Create app user
RUN useradd -m -u 1000 mygit

# Copy binary from builder
COPY --from=builder /build/target/release/git-server /usr/local/bin/git-server

# Create data directory
RUN mkdir -p /data/repos && chown -R mygit:mygit /data

USER mygit
WORKDIR /home/mygit

EXPOSE 3000

CMD ["git-server"]
