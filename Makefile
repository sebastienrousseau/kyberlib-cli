ci:
	cargo fmt --all -- --check
	cargo clippy --all-targets -- -D warnings
	cargo test --locked

check-docs:
	python3 scripts/check_docs.py

demo:
	vhs .github/demo.tape
