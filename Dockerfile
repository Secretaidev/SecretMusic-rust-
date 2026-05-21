# ═══════════════════════════════════════════════════════════════
#  SecretMusicBot Dockerfile
#  Ultra-optimized multi-stage build for minimal size
# ═══════════════════════════════════════════════════════════════

# ─── Stage 1: Builder ─────────────────────────────────────────
FROM rust:1.75-slim-bookworm AS builder

WORKDIR /app

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy manifests first for better caching
COPY Cargo.toml Cargo.lock ./

# Create dummy main.rs to cache dependencies
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release && rm -rf src

# Copy actual source code
COPY src ./src

# Build the application
RUN cargo build --release && \
    strip target/release/secret_music_bot

# ─── Stage 2: Runtime ─────────────────────────────────────────
FROM debian:bookworm-slim

LABEL maintainer="@its_me_secret"
LABEL name="SecretMusicBot"
LABEL version="1.0.0"
LABEL description="Premium Telegram Voice Chat Music Bot"

WORKDIR /app

# Install runtime dependencies only
RUN apt-get update && apt-get install -y \
    libssl3 \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && apt-get clean

# Create non-root user for security
RUN useradd -m -u 1000 -s /bin/bash musicbot && \
    chown -R musicbot:musicbot /app

# Copy binary from builder
COPY --from=builder /app/target/release/secret_music_bot /app/secret_music_bot

# Switch to non-root user
USER musicbot

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD pgrep secret_music_bot || exit 1

# Run the bot
ENTRYPOINT ["./secret_music_bot"]
