# Contributing to DevForge

Thanks for your interest in contributing!

## Getting started

1. Install the stable Rust toolchain.
2. Fork the repository and create a focused branch.
3. Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
4. Open a pull request with a clear description and test notes.

## Contribution guidelines

- Keep changes small and focused.
- Add tests for behavior changes.
- Avoid adding dependencies without a clear reason.
- Preserve streaming and bounded-memory behavior in LogForge.
- Explain user-visible changes in the pull request.
