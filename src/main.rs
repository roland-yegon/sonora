//! Sonora's executable entry point.
//!
//! Application logic lives in the library crate so it can be tested without
//! spawning a process. This file only forwards the process arguments and return
//! code.

fn main() -> std::process::ExitCode {
    sonora::app::run(std::env::args_os().skip(1))
}
