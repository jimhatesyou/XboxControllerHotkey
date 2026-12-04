# Changelog

## [2.0.43] - 2026-12-03

### Added
- Added a Diagnostics Reports page with local log access and clear explanations of diagnostic contents.
- Added access to controller/shortcut logs, battery diagnostics, updater logs, and the diagnostics folder.
- Clarified that logs remain local and are never automatically uploaded.

### Changed
- Replaced the About-page updater diagnostics button with Diagnostics Reports.


## [2.0.42] - 2026-12-03

### Fixed
- Prefer the matching Windows Gamepad battery report over the RawGameController HID report, retaining the raw report as fallback.
- Log both report sources and identify which source supplies the displayed percentage.


## [2.0.41] - 2026-12-03

### Fixed
- Correct SDL joystick GUID product-ID extraction so Windows Gaming Input can match the active controller to its RawGameController/Gamepad device.
- Preserve existing battery-report lookup and XInput fallback; no UI or controller-input behavior changed.

## [2.0.40] - 2026-12-03

### Added
- Added detailed battery diagnostics for Windows Gaming Input and all four XInput user slots.
- Enumerate RawGameController devices directly as well as Gamepad devices, recording device identity, wireless state, battery-report availability, capacity values, and API exceptions.
- Write diagnostics to `%LOCALAPPDATA%\\XboxControllerHotkey\\battery-diagnostics.log` without changing the main UI.


All notable changes to XboxControllerHotkey are documented here.

## [2.0.39] - 2026-12-02

### Fixed
- Correctly obtain each Windows Gamepad's RawGameController through the documented conversion API before matching its hardware VID/PID.
- Read the matching raw controller's battery report, with a Gamepad-level report fallback.
- Isolate unsupported WinRT devices so one controller cannot prevent battery reads from other connected gamepads.

## [2.0.35] - 2026-11-28

### Fixed
- Preserve the last known controller battery reading across routine background scans instead of resetting it to “Battery pending.”
- Refresh battery status every 60 seconds and shortly after controller connection.

## [2.0.38] - 2026-12-01

### Changed
- Restore the proven pynput Controller sequence for Xbox Game Bar Win+Alt+G.
- Keep the existing tray UI, XInput detection, and background shortcut worker unchanged.
- Log pynput submission or the exact injection exception; do not silently switch to a different keyboard injection backend.
- Clarify that successful input submission does not confirm Game Bar saved a clip.

## [2.0.37] - 2026-11-28

### Changed
- Replace the pynput shortcut path with native Windows SendInput for Win+Alt+G.
- Correct the 64-bit keyboard input structure and explicitly flag the Windows key as extended.
- Log the number of accepted keyboard events and GetLastError when Windows does not accept the complete shortcut chord. This verifies input submission, not Game Bar clip creation.

## [2.0.36] - 2026-11-28

### Changed
- Removed the mandatory first-run controller connection wizard and its connection-method preference selection.
- Launch directly into the system tray after the existing first-launch notice, even when no controller is connected.
- Keep controller detection, automatic connection handling, and controller selection available from the running app.

## [2.0.34] - 2026-11-28

### TL;DR
- Refined home-screen spacing, button sizing/alignment, title/version placement, and About-page typography.
- Updated the About button with the supplied white information icon.
- Added updater download progress and a three-second relaunch countdown.
- Improved executable replacement, rollback, and updater relaunch handling.
- Fixed PyInstaller startup verification by correctly validating the application child process, its bootloader parent, executable path, and version.
- Confirmed the v2.0.32 → v2.0.33 in-app update completed without the duplicate-instance popup.

This release consolidates the changes originally shipped in v2.0.24–v2.0.31. Versions v2.0.32 and v2.0.33 were updater-validation releases.

## [2.0.14] - 2026-11-25

### Improvements
- Controller connection and disconnection notifications remain visible for five seconds.
- Show the current controller connection status at startup.
- Replace a visible notification immediately when connection status changes.

## [2.0.13]

### Added
- Added an option to skip first-run controller setup.
- Added preferred connection method settings to the in-app shortcut configuration flow.
- Added a home-screen button to open the Windows-configured Captures folder.

### Improved
- Remember first-run setup dismissal.
- Keep preferred connection settings accessible from the popover.
- Use the Windows Known Folder API to respect custom Captures locations.

## [2.0.12]

### Initial V2 release
- Rebuilt the original command-line script as a standalone Windows application.
- Added Xbox controller detection, preferred-controller selection, and automatic failover.
- Added configurable controller shortcuts for Xbox Game Bar's Record That feature.
- Added system tray support and optional startup with Windows.
- Added controller connection and battery reporting when available.
- Added automatic update checks and SHA256 verification.
- Added Windows capture-settings access and Xbox Accessories links.
- Added background controller polling, device scanning, caching, synchronization, improved Windows device identification, single-instance protection, and portable PyInstaller packaging through GitHub Actions.
