.PHONY: build release test lint fmt build-pages clean

build:
	cargo build

release:
	cargo build --release

test:
	cargo test

lint:
	cargo fmt --all -- --check
	cargo clippy --all-targets -- -D warnings

fmt:
	cargo fmt --all

build-pages:
	rm -rf dist
	mkdir -p dist
	cp -R web/. dist/
	wasm-pack build --release --target web --out-dir dist/pkg -- --features wasm

clean:
	cargo clean
	rm -rf dist
