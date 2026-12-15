# The one place cargo runs: no toolchain and no crate is ever fetched on the host.
FROM rust:1-slim-bookworm
RUN rustup component add clippy rustfmt
ENV CARGO_TARGET_DIR=/target
WORKDIR /work
