# ydaw project runner
# Usage: just <command>

# Formatting
format:
    cargo fmt --all

fmt:
    cargo fmt --all

# Linting
clippy:
    cargo clippy --all-targets --all-features -- -D warnings

# Type checking
check:
    cargo check --all-targets --all-features

# Tests
test:
    cargo test --all-features --verbose

bench:
    cargo bench --all-features

# CI pipeline (matches .github/workflows/ci.yml)
ci:
    cargo fmt --all -- --check
    cargo check --all-targets --all-features
    cargo clippy --all-targets --all-features -- -D warnings
    cargo test --all-features --verbose

# Pre-commit setup
setup-hooks:
    pre-commit install
    @echo "Pre-commit hooks installed"

# Full project setup
setup:
    cargo fmt --all
    cargo check --all-targets --all-features
    pre-commit install
    @echo "Project ready!"

# Release build
build:
    cargo build --release

# Clean
clean:
    cargo clean
    rm -rf target/
