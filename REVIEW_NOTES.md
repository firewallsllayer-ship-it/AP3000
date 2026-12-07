# Review notes — 0.2.0

## Scope

The uploaded project was a Rust/Ratatui serial-port TUI named `universal-controller`.
The updated build is a read-only serial telemetry monitor. Outbound serial writes,
manual command entry, and scheduled command dispatch were removed; the app now
only lists ports, connects, reads incoming data, and disconnects.

## Changes

- Fixed the connection state so a port is not shown as connected until the worker
  confirms that the serial port opened successfully.
- Propagated port enumeration and thread-start failures into the UI instead of
  silently hiding them or panicking.
- Added worker shutdown and join handling to avoid leaving a reader thread behind.
- Prevented baud-rate changes while a connection is active.
- Sanitized terminal control characters in incoming serial data to prevent
  device output from injecting terminal control sequences.
- Kept the log buffer bounded and added regression tests for log limits and
  incoming-data handling.
- Reworked the TUI around a clearer port list and telemetry log, including a
  visible read-only indicator and connection-in-progress state.
- Updated documentation, desktop metadata, AppImage packaging, and CI checks.

## Verification

- TOML syntax validation: passed.
- GitHub Actions workflow YAML syntax validation: passed.
- Linux packaging shell syntax validation: passed.
- Rust compilation/tests: not run in this environment because `cargo`, `rustc`,
  and `rustfmt` are not installed. The CI workflow now runs formatting, tests,
  Clippy, and release builds on its target matrix.
- Added keyboard scrolling for the telemetry panel, with bounded scroll offsets.

## Cross-platform onboarding update

- Added dedicated Windows, macOS, and Linux installation guides.
- Rewrote README for end users and developers, including Rust/Git checks,
  platform prerequisites, clone/build/run steps, permissions, and troubleshooting.
- Added PowerShell and POSIX shell setup checks. They do not silently install
  toolchains; they report missing prerequisites and then fetch/build/run.
- CI now stages uniquely named binaries and publishes all matrix artifacts as
  GitHub Release assets when a `v*` tag is pushed.
- Cargo compilation and tests remain unverified locally because this environment
  does not have Rust/Cargo installed. GitHub Actions must pass before declaring
  the release build verified.
