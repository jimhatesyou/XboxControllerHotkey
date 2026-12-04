## V2.0.43 — Local diagnostics access

- Replaced the updater-only diagnostics button with a Diagnostics Reports page.
- Added buttons to open the diagnostics folder, controller/shortcut log, battery log, and updater log folder.
- Explained what diagnostic logs may contain and what the app does not collect.
- Reports remain local. No telemetry, automatic uploads, or background reporting were added.
- Added a GitHub support link and warned that issue attachments may be publicly visible.

## V2.0.42 — Prefer the Windows Gamepad battery report

- Query the matching Gamepad battery report even when RawGameController already returns a report.
- Prefer the Gamepad report and retain RawGameController as a fallback.
- Log both capacity reports and identify the selected source.

This targets the V2.0.41 finding where RawGameController reported 100/1000 (10%) while Xbox Game Bar displayed 78%. The Gamepad report has not yet been verified on the user's controller.

## V2.0.41 — Fix SDL controller identity matching

- Correct the SDL GUID product-ID byte offset used when extracting USB VID/PID.
- This allows the battery lookup to match the active SDL controller against Windows Gaming Input device identities and proceed to inspect battery reports.
- Keep V2.0.40 diagnostic logging so the next run can confirm whether matching succeeds and whether Windows returns a battery report.

This fixes a confirmed parsing failure from the V2.0.40 diagnostic log. Battery reporting still depends on Windows exposing a usable battery report for the matching controller.

## V2.0.40 — Battery diagnostics

- Enumerate Windows RawGameController devices directly, in addition to Gamepad devices.
- Record controller VID/PID, display name, wireless state, battery-report availability, capacity fields, and WinRT exceptions.
- Record all four XInput battery-slot results rather than silently returning the first available response.
- Write a diagnostic log to `%LOCALAPPDATA%\\XboxControllerHotkey\\battery-diagnostics.log`.

This is an instrumented troubleshooting build. It is intended to identify why Windows' battery data is not reaching the app; it does not claim the battery display is fixed.

## V2.0.39 — Fix Windows gamepad battery lookup

- Corrected Windows Gaming Input battery detection by converting Gamepad objects to RawGameController objects using the supported API before matching controller hardware IDs.
- Read battery reports from the matching raw controller, with a Gamepad-level fallback for compatible drivers.
- Keep the existing XInput coarse battery fallback and controller-selection behavior.

Battery percentages are shown only when Windows exposes a valid remaining/full capacity report for an unambiguous matching controller.

## V2.0.38 — Restore the proven Record That keyboard path

- Restored the same pynput Controller press/release sequence used by the known-working V1.25 / V2.0.34 implementation.
- Kept the current V2 tray interface, XInput controller detection, and background shortcut worker.
- Added explicit logging for successful pynput submission and injection exceptions.
- Removed the silent native SendInput fallback so diagnostic testing clearly identifies the active injection method.

A successful pynput submission confirms that the key sequence was issued, not that Xbox Game Bar saved a clip.

## V2.0.37 — Xbox Mode shortcut diagnostics

- Replaced the opaque `pynput` shortcut path with native Windows `SendInput`.
- Corrected the native keyboard input structure for 64-bit Windows and explicitly marks the Windows key as an extended key.
- Logs how many of the six shortcut events Windows accepted, along with the Windows error code when the complete chord is not accepted.
- This confirms Windows input submission only; it does not prove Game Bar saved a clip.

This is a compatibility improvement and diagnostic step for Windows 11 Xbox Mode. It does not introduce the native Game Bar companion widget planned for a future V3.

## TL;DR — What’s new since v2.0.23

- **Simpler first launch:** Removed the mandatory controller-connection wizard. After the first-launch notice, the app starts in the system tray and continues monitoring for controllers, even when none is connected.
- **Cleaner interface:** Refined home-screen spacing, action-button sizing and alignment, title/version placement, About-page typography, and the About information icon.
- **Better update experience:** Added download progress and a three-second relaunch countdown.
- **More reliable updates:** Improved executable replacement, rollback handling, and updater relaunch detection.
- **Fixed the duplicate-instance popup:** Corrected startup verification for PyInstaller’s bootloader and application child process. The v2.0.32 → v2.0.33 in-app update was confirmed to complete without the extra popup.

This release consolidates the improvements originally shipped across v2.0.24–v2.0.31. Versions v2.0.32 and v2.0.33 were used to validate the updater fix.
