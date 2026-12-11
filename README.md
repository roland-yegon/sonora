# Sonora

[![CI](https://github.com/roland-yegon/sonora/actions/workflows/ci.yml/badge.svg)](https://github.com/roland-yegon/sonora/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

**A beautiful, Linux-first terminal music player with synchronized lyrics and real-time audio visualization.**

Sonora is an open-source music player written in Rust. It aims to make the
terminal feel like a deliberate place to listen to music: dark, quiet,
responsive, and keyboard-driven rather than a collection of text boxes.

> **Project status: pre-alpha.**
> Sonora is at the repository-foundation stage. The current binary supports
> `--help` and `--version`; there is no terminal UI, audio playback, lyrics, or
> provider integration yet.

## Vision

- **Local first.** Play local music reliably, with a fast library and queue.
- **Lyrics that follow the music.** Display timed lyrics with the active line
  clearly highlighted.
- **Sound you can see.** Render a real-time spectrum beneath the lyrics without
  competing with them for attention.
- **More than local files.** Add internet media, YouTube, and Spotify through
  official or otherwise sanctioned interfaces, within each service's terms.
- **A distinctive interface.** Responsive layouts, considered color, smooth
  progress, and keyboard navigation designed for the terminal first.

## Current status

Implemented in the current tree:

- A library/binary split so application behavior can be tested without
  spawning a terminal.
- Module boundaries for the application, audio, configuration, lyrics,
  providers, and UI.
- Minimal command-line handling for `--help` and `--version`.
- Dual licensing, contributor documentation, and a changelog.
- Formatting, Clippy, unit and integration tests, and a CI workflow that
  encodes the same checks.

The tree builds on stable Rust and the declared 1.85 MSRV, is formatted, passes
Clippy with warnings denied, and its tests pass locally. The GitHub Actions
workflow has not yet been exercised on the remote repository.

Not implemented yet:

- Terminal UI and event loop.
- Configuration loading and themes.
- Audio decoding, playback, queue, and seeking.
- Lyrics parsing and synchronization.
- Spectrum analysis and visualization.
- Local library scanning and provider integrations.

## Features and roadmap

| Milestone | Scope | Status |
|---|---|---|
| Foundation | Project structure, CLI bootstrap, licensing, CI, tests | Complete |
| TUI shell | Ratatui/Crossterm shell, theme tokens, config loading, clean shutdown | Next |
| Playback | Local decoding, output device, transport controls, progress | Planned |
| Library | Track metadata, queue management, local library discovery | Planned |
| Lyrics | `.lrc` parsing, active-line synchronization, lyrics panel | Planned |
| Visualization | Spectrum analysis with smooth, terminal-friendly rendering | Planned |
| Providers | YouTube, internet media, and Spotify where permitted | Planned |
| Release | Packaging, documentation, performance and accessibility polish | Planned |

Features are listed to communicate direction, not to promise a release date.
External providers may be constrained or unavailable because of API, licensing,
or regional restrictions.

## Requirements

Currently:

- Linux x86_64 (the primary development target).
- Rust stable. The repository pins the toolchain channel in
  `rust-toolchain.toml`; edition 2024 requires Rust 1.85 or newer.
- Git.

Audio and UI system requirements will be documented when those subsystems are
implemented. A terminal with Unicode and 24-bit color support is recommended for
the eventual interface, but is not needed to build the current tree.

## Build from source

```bash
git clone https://github.com/roland-yegon/sonora.git
cd sonora
cargo build
cargo run -- --version
cargo run -- --help
```

Running `sonora` without arguments currently reports that the interactive
player is not implemented and exits with a failure code.

Release builds:

```bash
cargo build --release
./target/release/sonora --version
```

## Development

Run the same checks as CI before opening a pull request:

```bash
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
```

The minimum supported Rust version (MSRV) is 1.85. CI also checks the MSRV
toolchain; `cargo +1.85.0 check --all-targets` can be used locally after
installing it with `rustup toolchain install 1.85.0`.

`Cargo.lock` is committed because Sonora is an application, not a library.

## Architecture

```text
src/
  main.rs        Process entry point; argument forwarding only
  lib.rs         Crate API, architecture notes, module declarations
  app.rs         Startup, application state, and future event loop
  cli.rs         Dependency-free command-line parsing
  audio/         Decoding, playback, transport, and spectrum analysis
  config/        Settings, validation, and XDG-aware paths
  lyrics/        Timed lyrics model, parsing, and synchronization
  providers/     Local, YouTube, internet, and Spotify integrations
  ui/            Ratatui rendering, themes, input mapping, and widgets
tests/           End-to-end checks for the binary
```

The binary stays small and delegates to the library crate. Subsystems exchange
normalized data instead of provider- or device-specific types. Render code will
consume playback and lyrics snapshots, never audio internals. Parsing,
synchronization, and state transitions should remain testable without a
terminal or sound device.

Dependencies are added only when a milestone needs them. Candidate libraries
such as Ratatui, Crossterm, Rodio, and Symphonia are named in module
documentation but are not yet dependencies; each will be evaluated for
licensing, maintenance, MSRV, and Linux audio compatibility before adoption.

See [docs/architecture.md](docs/architecture.md) for the dependency direction,
recorded decisions, and open questions for upcoming milestones.

## Provider policy

Sonora will integrate only with APIs and interfaces that permit the intended
use. It will not bypass DRM, circumvent service restrictions, scrape
authentication tokens, or extract streams in violation of a provider's terms.
Spotify playback in particular depends on the official API and may be limited
or unavailable. Provider availability is not guaranteed.

Never commit API keys, tokens, or other credentials. Credentials will be stored
outside the repository and documented when an integration is added.

## Contributing

Contributions, bug reports, and design discussion are welcome. See
[CONTRIBUTING.md](CONTRIBUTING.md) for setup, checks, and contribution
expectations. For substantial features, open an issue before writing a large
patch so the architecture and provider constraints can be discussed first.

## License

Sonora is dual-licensed under either of:

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

at your option. This matches the Rust ecosystem's common dual-license
convention and lets downstream users choose the license that fits their needs.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in Sonora by you, as defined in the Apache-2.0 license, shall be
dual-licensed as above, without any additional terms or conditions.
