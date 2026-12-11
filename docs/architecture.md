# Architecture

This document records the structural decisions behind Sonora. It describes the
current codebase and the constraints the next milestones should preserve. It is
not a roadmap or a promise of specific libraries.

## Status

The interactive terminal shell, TOML configuration, command-line bootstrap, CI,
and licensing are implemented. Audio playback, lyrics, visualization, and
provider integrations are not.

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
  ui/
    render.rs    Stateless frame rendering and responsive layout
    theme.rs     Semantic color palettes
    terminal.rs  Terminal setup, restoration, and drawing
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

### Current dependencies

Dependencies were introduced with the shell and configuration milestones. All
are actively maintained, allow commercial and open-source use, and are recent
releases compatible with the project's MSRV:

| Dependency | Version | License | MSRV | Role |
|---|---|---|---|---|
| Ratatui | 0.30.2 | MIT | 1.88 | Interface rendering and layout |
| Crossterm | 0.29.0 | MIT | 1.63 | Terminal events and control |
| Serde | 1.0.230 | MIT OR Apache-2.0 | 1.71 | Configuration deserialization |
| TOML | 1.2.3 | MIT OR Apache-2.0 | 1.85 | Configuration format parsing |
| Thiserror | 2.0.21 | MIT OR Apache-2.0 | 1.77 | Error types with visible causes |

Ratatui 0.30 sets the project MSRV at Rust 1.88. It is built without optional
widget and macro features that Sonora does not use. Serde and TOML produce a
declarative configuration that rejects unknown keys, so typos are not silently
ignored. Rodio and Symphonia remain candidates for the playback milestone and
will be evaluated for licensing, maintenance, MSRV, and Linux audio
compatibility before adoption.

### Terminal lifecycle

The shell refuses to start unless standard input and standard output are both
terminals. Ratatui's
`try_init` installs a panic hook and enters the alternate screen; a
`TerminalSession` guard owns restoration so normal errors, early returns, and
unwinding all leave the terminal usable. Rendering is separated from the event
loop and covered with `TestBackend` tests at multiple terminal sizes.

### Honest bootstrap behavior

`--help` and `--version` work. Interactive mode opens the shell; there is no
audio playback yet. The shell's empty states, help overlay, README, and module
documentation state the same status; no placeholder feature is presented as
complete.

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
- **Lyrics sources:** local `.lrc` first, then provider-backed sources where
  their terms permit caching and display.
- **Event loop:** the shell currently blocks on terminal events, which is ideal
  for an idle UI. Playback progress and animations will require a bounded tick
  alongside input, with a single deterministic ordering strategy in `app`.
- **Configuration growth:** the file currently contains only the theme. Audio,
  key-binding, and provider settings will need validation that reports every
  problem clearly rather than failing on the first unknown field.

## Non-goals

- A web, desktop GUI, or server interface in the near term.
- Unauthorized stream extraction or DRM circumvention.
- Supporting every platform before Linux x86_64 is polished.
- Sharing mutable state between the renderer, audio device, and providers.

## Related documents

- [README](../README.md) — project vision, status, and development commands.
- [CONTRIBUTING](../CONTRIBUTING.md) — workflow and dependency expectations.
