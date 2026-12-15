# The one place cargo and npm run: no toolchain, crate or package is
# ever fetched on the host.
FROM rust:1-slim-bookworm

# Node, for the app's front
COPY --from=node:22-bookworm-slim /usr/local/bin /usr/local/bin
COPY --from=node:22-bookworm-slim /usr/local/lib/node_modules /usr/local/lib/node_modules

# What Tauri and the sound library link against on Linux, so the
# app's Rust side is checked and tested here too. The app itself is
# built for Windows by CI.
RUN apt-get update && apt-get install -y --no-install-recommends \
        build-essential pkg-config curl file \
        libwebkit2gtk-4.1-dev libssl-dev libxdo-dev \
        libayatana-appindicator3-dev librsvg2-dev libasound2-dev \
    && rm -rf /var/lib/apt/lists/*

RUN rustup component add clippy rustfmt
ENV CARGO_TARGET_DIR=/target
WORKDIR /work
