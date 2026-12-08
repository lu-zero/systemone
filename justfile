default:
    @just --list

build *ARGS:
    cargo build --workspace {{ARGS}}

check *ARGS:
    cargo check --workspace --tests {{ARGS}}

test *ARGS:
    cargo test --workspace {{ARGS}}

lint:
    cargo clippy --workspace --all-targets -- -D warnings

lint-fix:
    cargo clippy --workspace --all-targets --fix

fmt-check:
    cargo fmt --all -- --check

fmt:
    cargo fmt --all

doc *ARGS:
    cargo doc --workspace --no-deps {{ARGS}}

ci: fmt-check lint test doc

version := `awk -F'"' '/^version[[:space:]]*=/ {print $2; exit}' Cargo.toml`

release-card:
    sed 's/@VERSION@/{{version}}/' docs/release-template.svg | resvg -w 1600 - release.png
