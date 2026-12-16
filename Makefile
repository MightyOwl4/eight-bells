RUN = docker compose run --rm dev

test:
	$(RUN) cargo test --workspace

lint:
	$(RUN) sh -c "cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings"

fmt:
	$(RUN) cargo fmt --all

.PHONY: test lint fmt

# both bindings, built and run against the vectors
bindings:
	$(RUN) sh -c "rm -rf /target/wheels /tmp/venv \
		&& maturin build -m bindings/python/Cargo.toml --out /target/wheels \
		&& python3 -m venv /tmp/venv && /tmp/venv/bin/pip install -q /target/wheels/*.whl \
		&& /tmp/venv/bin/python bindings/python/tests/run_vectors.py \
		&& sh bindings/wasm/build.sh && node bindings/wasm/tests/vectors.mjs"

.PHONY: bindings

# the app's front, built once so the Rust side has it to embed
front:
	$(RUN) sh -c "cd app && npm ci && npm run build"

.PHONY: front
