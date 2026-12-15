RUN = docker compose run --rm dev

test:
	$(RUN) cargo test --workspace

lint:
	$(RUN) sh -c "cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings"

fmt:
	$(RUN) cargo fmt --all

.PHONY: test lint fmt
