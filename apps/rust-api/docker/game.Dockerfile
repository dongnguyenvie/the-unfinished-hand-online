# syntax=docker/dockerfile:1
# The game server node (docs/specs/server.md §5.8), and the wanderers service (`rb_bin_wanderers`, issue
# 116: the compose service `wanderers` runs this image with another entrypoint). Build context: the
# repository root (`docker build -f apps/rust-api/docker/game.Dockerfile .`). No gate builds it.

# The builder and the runtime are the same Debian release: a newer builder glibc would not load.
# Pinned: apalis-redis 0.7.4 does not compile on the newest stable (never-type fallback), and
# RUSTUP_TOOLCHAIN keeps `channel = "stable"` of rust-toolchain.toml from downloading it.
ARG RUST_VERSION=1.99.1
FROM rust:${RUST_VERSION}-slim-trixie AS chef
ENV RUSTUP_TOOLCHAIN=${RUST_VERSION}
RUN cargo install cargo-chef --locked
WORKDIR /app

FROM chef AS planner
COPY apps/rust-api .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config cmake make && rm -rf /var/lib/apt/lists/*
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook -p rb_bin_game -p rb_bin_wanderers --profile game-release --recipe-path recipe.json
COPY apps/rust-api .
RUN cargo build -p rb_bin_game -p rb_bin_wanderers --profile game-release
# Zone rooms (GAME_ZONES=1) load the compiled game content (mmo.md §6.3, `pnpm generate:content`).
COPY content /content
RUN cargo run -q -p rb_bin_content_gen --profile game-release -- \
      --content /content --out /content-gen --out-ts /tmp/content-ts

FROM debian:trixie-slim
# curl is for the container healthcheck.
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/game-release/rb_bin_game /usr/local/bin/game
COPY --from=builder /app/target/game-release/rb_bin_wanderers /usr/local/bin/wanderers
COPY --from=builder /content-gen/content.bin /usr/local/share/game/content.bin
# The names and chat lines of the wanderers and the Scrapers (content/wanderers, content/scrapers,
# compiled with the content).
COPY --from=builder /content-gen/wanderers.json /usr/local/share/game/wanderers.json
COPY --from=builder /content-gen/scrapers.json /usr/local/share/game/scrapers.json
USER 65532:65532
# 7000: WebSocket /play (public, behind TLS), 7001: admin (/metrics, /healthz, /readyz; keep private).
EXPOSE 7000 7001
ENV GAME_BIND=0.0.0.0:7000 GAME_ADMIN_BIND=0.0.0.0:7001 \
    GAME_CONTENT_PATH=/usr/local/share/game/content.bin
ENTRYPOINT ["/usr/local/bin/game"]
