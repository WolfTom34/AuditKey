.PHONY: check fmt lint test web audit export clean

# Full quality gate: format, lint, Rust tests, UI typecheck and tests, packaging,
# capability manifest, rule literals, secret scan.
check:
	./scripts/check-all.sh

fmt:
	cargo fmt --all

lint:
	cargo clippy --workspace --all-targets -- -D warnings

test:
	cargo test --workspace

web:
	npm --prefix src-ui run typecheck
	npm --prefix src-ui test

audit:
	cargo audit

export:
	./scripts/export-source.sh

clean:
	cargo clean
	rm -rf src-ui/dist dist
