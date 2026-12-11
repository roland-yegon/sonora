# Architecture

This document records the structural decisions behind Sonora. It describes the
current foundation and the constraints the next milestones should preserve. It
is not a roadmap or a promise of specific libraries.

## Status

Sonora is in the foundation stage. The crate layout, command-line bootstrap,
CI, and licensing exist. Audio playback, configuration, lyrics, visualization,
and provider integrations do not.

## Goals

- Linux x86_64 first, with portability considered where it does not compromise
  the Linux experience.
- A keyboard-driven terminal interface that remains responsive during playback
  and network work.
- Local playback that does not depend on an external service.
- Strict boundaries between audio, lyrics, providers, UI, and configuration.
- Testable logic outside the terminal and audio device.

## Crate layout

```text
src/
  main.rs        Process entry point; forwards arguments to the library
  lib.rs         Public crate surface and module declarations
  app.rs         Startup, application state, and event loop
  cli.rs         Command-line parsing
  audio/         Output, decoding, transport state, and spectrum analysis
  config/        Settings, validation, and filesystem locations
  lyrics/        Timed lyrics, parsing, and active-line synchronization
  providers/     Local library, YouTube, internet, and Spotify integrations
  ui/            Rendering, themes, input mapping, and widgets
```

The binary is deliberately thin. Keeping application logic in the library
crate makes unit and integration testing possible without a pseudo-terminal or
a sound device, and leaves room for future front ends without duplicating core
behavior.

## Dependency direction

The intended dependency flow is:

```text
main -> app -> { audio, config, lyrics, providers, ui }
providers -> normalized Sonora models
ui -> read-only playback and lyrics snapshots
audio -/-> ui
lyrics -/-> ui
```

Rules:

- Provider response types stay inside `providers`.
- The audio engine does not know which provider supplied a track.
- The UI renders state; it does not own the playback clock or queue.
- Lyrics synchronization is pure logic driven by a playback position.
- Configuration is passed into subsystems explicitly rather than read from the
  environment at arbitrary call sites.

## Current decisions

### Library crate plus thin binary

Application logic lives in `sonora` (the library). `main.rs` only forwards
arguments and returns an exit code. This supports fast tests and keeps terminal
setup out of the core.

### Dependency-free foundation

No runtime dependencies have been adopted yet. The command-line bootstrap uses
the standard library. Candidate libraries such as Ratatui, Crossterm, Rodio,
and Symphonia will be added only when a milestone needs them, after checking
license, maintenance, MSRV, and Linux audio compatibility.

### Honest bootstrap behavior

`--help` and `--version` work. Any other invocation currently reports that the
interactive player is not implemented and exits with a failure code. The
README and module documentation state the same status; no placeholder feature
is presented as complete.

### Provider policy

Only official or otherwise sanctioned interfaces will be integrated. Sonora
will not bypass DRM, authentication, rate limits, or regional restrictions.
Spotify playback depends on the official API and may be limited or unavailable.

## Planned decisions to validate

These questions are intentionally left open until their milestones:

- **Async runtime:** Tokio is the likely default for network and provider work,
  but the audio thread should not be coupled to an async executor.
- **Audio backend:** Rodio is a candidate for output; Symphonia for decoding.
  ALSA behavior, device loss, seek accuracy, and testability must be evaluated
  before adoption.
- **Playback-to-UI communication:** prefer bounded channels or immutable
  snapshots over shared mutable state. The UI should never block the audio
  thread.
- **Spectrum analysis:** decide where FFT work runs, how samples are reduced,
  and how to smooth results without adding frame-rate-dependent artifacts.
- **Configuration:** TOML with `serde`, XDG-aware paths, explicit validation,
  and environment overrides for tests.
- **Lyrics sources:** local `.lrc` first, then provider-backed sources where
  their terms permit caching and display.
- **Event loop:** keyboard input, playback events, provider results, and timers
  need a single deterministic ordering strategy in `app`.

## Non-goals

- A web, desktop GUI, or server interface in the near term.
- Unauthorized stream extraction or DRM circumvention.
- Supporting every platform before Linux x86_64 is polished.
- Sharing mutable state between the renderer, audio device, and providers.

## Related documents

- [README](../README.md) — project vision, status, and development commands.
- [CONTRIBUTING](../CONTRIBUTING.md) — workflow and dependency expectations.
