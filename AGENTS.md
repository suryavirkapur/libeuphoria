# Repository Guidelines

## Project Structure & Module Organization

Libeuphoria combines a Rust SQLite memory engine with PyO3 bindings and a Python CLI. `libeuphoria-core/src/` contains storage, search, embeddings, schema migrations, and shared types. `libeuphoria-python/src/lib.rs` exposes the Python API; `libeuphoria-python/python/libeuphoria_cli/` implements commands and bundles shared agent skills in `data/`. Rust integration tests live in `libeuphoria-core/tests/`, Python and CLI tests in `libeuphoria-python/tests/`, and Criterion benchmarks in `libeuphoria-core/benches/`. See `docs/` for architecture diagrams and packaging notes, and `CLAUDE.md` for detailed implementation constraints.

## Build, Test, and Development Commands

Run Rust commands from the repository root:

- `cargo build --workspace` builds all crates.
- `cargo fmt --all -- --check` checks Rust formatting.
- `cargo clippy --workspace --all-targets -- -D warnings` runs the CI lint checks.
- `cargo test -p libeuphoria-core --release` runs core tests.
- `cargo test -p libeuphoria-recall --all-features --release` tests the storage-free ranking and the Jev requests.
- `cargo bench -p libeuphoria-core --bench vector_ops_bench` runs vector microbenchmarks.

For Python development, activate a virtual environment, install `maturin` and `pytest`, then run `maturin develop --release` from `libeuphoria-python/`. From the root, run `pytest libeuphoria-python/tests/test_libeuphoria.py libeuphoria-python/tests/test_cli.py -v`. Ensure the environment's `libeuphoria` executable is first on `PATH` so CLI tests exercise your source build.

## Coding Style & Naming Conventions

Follow existing four-space indentation in Rust and Python; use rustfmt for Rust layout. Use `snake_case` for functions and modules and `PascalCase` for Rust types and Python classes. CLI handlers follow `cmd_<name>` and are registered with argparse. Keep database logic in the Rust core and update Python conversions when shared types change. No Python formatter or linter is currently configured.

## Testing Guidelines

Use Rust's built-in test framework and pytest. Name Python files and functions `test_*`; use descriptive Rust test names. Prefer real SQLite databases: in-memory helpers for Rust and pytest `tmp_path` for Python. Add regression coverage for changed behavior, including CLI output and exit codes. No numeric coverage threshold is configured. Embedding tests may download model files.

When a verified incident exposes a reusable integration gotcha, record the symptom, failing boundary, and verification command in the relevant troubleshooting guide. If an existing check can reproduce the failure with synthetic data, extend it and run it through the affected entry point. For executable discovery problems, [check the failing process's environment](docs/install.md#libeuphoria-works-in-a-terminal-but-is-unavailable-to-an-agent).

## Commit & Pull Request Guidelines

History commonly uses Conventional Commits, such as `docs(readme): ...`, `ci(release): ...`, and `chore(release): ...`. Keep commits focused. PRs should explain the behavior or documentation change, link relevant issues, and report validation results. Include screenshots for dashboard changes and compatibility notes for API or schema changes. Run the applicable CI checks before requesting review.
