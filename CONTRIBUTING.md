# Contributing to Sonora

Sonora is in early development. Focused bug fixes, tests, documentation
improvements, and well-scoped features are welcome. For substantial changes,
open an issue first so the design and external-provider constraints can be
discussed before a large patch is written.

## Development setup

1. Install a Rust toolchain. `rustup` reads `rust-toolchain.toml` and will
   install the pinned channel and required components.
2. Clone the repository and build it:

   ```bash
   git clone https://github.com/roland-yegon/sonora.git
   cd sonora
   cargo build
   ```

3. Run the test suite:

   ```bash
   cargo test --all-targets --all-features
   ```

## Checks

CI must pass before a pull request is merged. Run the checks locally:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
```

If you change the minimum supported Rust version, update `rust-version` in
`Cargo.toml`, the MSRV job in `.github/workflows/ci.yml`, and the README.

## Code expectations

- Keep changes small and reviewable.
- Preserve the separation between audio, lyrics, providers, UI, and
  configuration. Provider-specific types must not leak into the audio engine or
  renderer.
- Document public library items; the crate enables `missing_docs`.
- Prefer explicit errors over silent fallbacks or `unwrap` in application code.
- Add tests for parsing, state transitions, and other logic that can run without
  a terminal or audio device.
- Do not introduce a dependency without explaining why it is needed, what it
  replaces, and whether its license and MSRV are compatible.
- Keep formatting at rustfmt defaults and leave Clippy with no warnings.

## Provider and secret policy

- Integrate only with official or otherwise sanctioned interfaces.
- Do not add workarounds for DRM, authentication, rate limits, or regional
  restrictions.
- Do not commit API keys, tokens, cookies, or credentials. Use environment
  variables or local, ignored configuration files for development.
- Provider behavior must remain subject to each service's terms of use.

## Licensing

Sonora is dual-licensed under MIT OR Apache-2.0. By contributing, you agree
that your contribution may be distributed under those terms. See
[LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
