# XboxControllerHotkey — Rust V2 Rewrite

This directory contains an independent Rust rewrite of the Windows XboxControllerHotkey desktop application. It is developed alongside, but does not modify or replace, the existing Python V2 application.

## Development status

**Foundation milestone — in progress.**

Currently included:

- Rust stable toolchain configuration.
- Native desktop UI shell using egui/eframe.
- Separate Rust configuration directory under the Windows user's local application data.
- TOML configuration with validation and temporary-file replacement.
- Structured application logging.
- Initial configuration tests.

Not yet implemented:

- XInput and SDL controller backends.
- Controller identity, selection, and failover.
- Shortcut polling and simultaneous-button detection.
- Win+Alt+G keyboard injection.
- Battery and transport detection.
- System tray and notifications.
- Windows startup integration.
- Update checks and verified updater.

## Compatibility and safety

The Rust development build uses its own configuration directory named XboxControllerHotkeyRust under the Windows user's local application data.

It does not read, overwrite, or delete the Python application's QSettings data at this stage. Migration will be implemented and tested separately before any compatibility behavior is enabled.

The Rust build currently has a development version identity and must not be distributed as a production replacement.

## Build

Requires the stable Rust toolchain and a Windows 10/11 x64 development environment.

    cargo fmt --check
    cargo check --all-targets
    cargo test
    cargo run

## Architecture direction

The controller engine will remain independent of the UI. Controller backends will publish normalized state to a dedicated input/shortcut layer. The UI will consume application state and must never own or block controller polling.
