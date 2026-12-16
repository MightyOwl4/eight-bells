# The one place cargo and npm run: no toolchain, crate or package is
# ever fetched on the host.
# The official images, taken from AWS's public mirror of them: Docker Hub
# refuses GitHub's shared runners for hours at a time (429).
FROM public.ecr.aws/docker/library/rust:1-slim-bookworm

# Node, for the app's front
COPY --from=public.ecr.aws/docker/library/node:22-bookworm-slim /usr/local/bin /usr/local/bin
COPY --from=public.ecr.aws/docker/library/node:22-bookworm-slim /usr/local/lib/node_modules /usr/local/lib/node_modules

# What Tauri and the sound library link against on Linux, so the
# app's Rust side is checked and tested here too. The app itself is
# built for Windows by CI.
RUN apt-get update && apt-get install -y --no-install-recommends \
        build-essential pkg-config curl file \
        libwebkit2gtk-4.1-dev libssl-dev libxdo-dev \
        libayatana-appindicator3-dev librsvg2-dev libasound2-dev \
    && rm -rf /var/lib/apt/lists/*

RUN rustup component add clippy rustfmt

# The bindings: Python and maturin for the wheel; the wasm target and
# the wasm-bindgen tool for the npm package. The tool's version is the
# crate's, in bindings/wasm/Cargo.toml.
ARG WASM_BINDGEN=0.2.130
RUN apt-get update && apt-get install -y --no-install-recommends \
        python3 python3-pip python3-venv \
    && rm -rf /var/lib/apt/lists/* \
    && pip3 install --no-cache-dir --break-system-packages "maturin>=1.7,<2" \
    && rustup target add wasm32-unknown-unknown \
    && curl -fsSL "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/${WASM_BINDGEN}/wasm-bindgen-${WASM_BINDGEN}-x86_64-unknown-linux-musl.tar.gz" \
        | tar -xz -C /usr/local/bin --strip-components=1 --wildcards "*/wasm-bindgen"
ENV CARGO_TARGET_DIR=/target
WORKDIR /work
