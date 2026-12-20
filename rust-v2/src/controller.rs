//! Native XInput polling primitives.
//!
//! XInput is intentionally read-only and does not require foreground-window
//! focus, so it remains usable while a game owns input focus. The public
//! mapping mirrors the stable control IDs used by Python V2.

use std::fmt;

pub const XINPUT_BUTTONS: [(u16, &str); 10] = [
    (0x1000, "button:0"), // A
    (0x2000, "button:1"), // B
    (0x4000, "button:2"), // X
    (0x8000, "button:3"), // Y
    (0x0100, "button:4"), // Left shoulder
    (0x0200, "button:5"), // Right shoulder
    (0x0020, "back"),     // Back / View
    (0x0010, "start"),    // Start / Menu
    (0x0040, "button:8"), // Left stick click
    (0x0080, "button:9"), // Right stick click
];

pub const XINPUT_DPAD: [(u16, &str); 4] = [
    (0x0001, "hat:0:up"),
    (0x0002, "hat:0:down"),
    (0x0004, "hat:0:left"),
    (0x0008, "hat:0:right"),
];

/// Translate the XInput digital button bitfield into V2-compatible IDs.
pub fn controls_from_xinput_flags(flags: u16) -> Vec<&'static str> {
    XINPUT_BUTTONS
        .iter()
        .chain(XINPUT_DPAD.iter())
        .filter_map(|(mask, control)| (flags & mask != 0).then_some(*control))
        .collect()
}

/// Result of probing one XInput user slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotState {
    Connected { button_flags: u16 },
    Disconnected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControllerState {
    pub user_index: u32,
    pub button_flags: u16,
}

impl ControllerState {
    pub fn pressed_controls(&self) -> Vec<&'static str> {
        controls_from_xinput_flags(self.button_flags)
    }
}

/// XInput's native state layout. Kept here so the ABI can be tested and
/// reviewed independently from DLL loading and polling.
#[repr(C)]
#[derive(Debug, Default, Clone, Copy)]
pub struct XInputGamepad {
    pub buttons: u16,
    pub left_trigger: u8,
    pub right_trigger: u8,
    pub thumb_lx: i16,
    pub thumb_ly: i16,
    pub thumb_rx: i16,
    pub thumb_ry: i16,
}

#[repr(C)]
#[derive(Debug, Default, Clone, Copy)]
pub struct XInputState {
    pub packet_number: u32,
    pub gamepad: XInputGamepad,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XInputLoadError {
    pub message: String,
}

impl fmt::Display for XInputLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for XInputLoadError {}

#[cfg(windows)]
mod platform {
    use super::{ControllerState, XInputGamepad, XInputLoadError, XInputState};
    use std::{ffi::OsStr, os::windows::ffi::OsStrExt};
    use windows_sys::Win32::Foundation::HMODULE;
    use windows_sys::Win32::System::LibraryLoader::{
        FreeLibrary, GetProcAddress, LoadLibraryW,
    };

    type XInputGetStateFn = unsafe extern "system" fn(u32, *mut XInputState) -> u32;

    pub struct XInput {
        module: HMODULE,
        get_state: XInputGetStateFn,
        loaded_name: &'static str,
    }

    // The module is intentionally retained for the lifetime of the function
    // pointer. XInputGetState itself is safe to call concurrently.
    unsafe impl Send for XInput {}
    unsafe impl Sync for XInput {}

    impl XInput {
        pub fn load() -> Result<Self, XInputLoadError> {
            for name in ["xinput1_4.dll", "xinput1_3.dll", "xinput9_1_0.dll"] {
                let wide: Vec<u16> = OsStr::new(name).encode_wide().chain(Some(0)).collect();
                let module = unsafe { LoadLibraryW(wide.as_ptr()) };
                if module.is_null() {
                    continue;
                }

                let symbol = unsafe { GetProcAddress(module, b"XInputGetState\0".as_ptr()) };
                if let Some(address) = symbol {
                    let get_state = unsafe {
                        std::mem::transmute::<
                            unsafe extern "system" fn() -> isize,
                            XInputGetStateFn,
                        >(address)
                    };
                    return Ok(Self {
                        module,
                        get_state,
                        loaded_name: match name {
                            "xinput1_4.dll" => "xinput1_4.dll",
                            "xinput1_3.dll" => "xinput1_3.dll",
                            _ => "xinput9_1_0.dll",
                        },
                    });
                }

                // A DLL without the required export is not usable. Release it
                // before trying the next candidate to avoid leaking handles.
                unsafe {
                    FreeLibrary(module);
                }
            }

            Err(XInputLoadError {
                message: "None of xinput1_4.dll, xinput1_3.dll, or xinput9_1_0.dll could provide XInputGetState".into(),
            })
        }

        pub fn loaded_name(&self) -> &'static str {
            self.loaded_name
        }

        /// Returns the first connected controller, matching Python V2.
        pub fn first_connected(&self) -> Option<ControllerState> {
            (0..4).find_map(|user_index| {
                let mut state = XInputState {
                    packet_number: 0,
                    gamepad: XInputGamepad::default(),
                };
                let result = unsafe { (self.get_state)(user_index, &mut state) };
                (result == 0).then_some(ControllerState {
                    user_index,
                    button_flags: state.gamepad.buttons,
                })
            })
        }
    }

    impl Drop for XInput {
        fn drop(&mut self) {
            // The function pointer must never outlive its loaded module.
            unsafe {
                FreeLibrary(self.module);
            }
        }
    }
}

#[cfg(windows)]
pub use platform::XInput;

#[cfg(not(windows))]
pub struct XInput;

#[cfg(not(windows))]
impl XInput {
    pub fn load() -> Result<Self, XInputLoadError> {
        Err(XInputLoadError {
            message: "XInput is only available on Windows".into(),
        })
    }

    pub fn loaded_name(&self) -> &'static str {
        "unavailable"
    }

    pub fn first_connected(&self) -> Option<ControllerState> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_default_back_and_start_chord() {
        let controls = controls_from_xinput_flags(0x0020 | 0x0010);
        assert_eq!(controls, ["back", "start"]);
    }

    #[test]
    fn maps_face_buttons_and_shoulders() {
        let controls = controls_from_xinput_flags(0x1000 | 0x2000 | 0x0100 | 0x0200);
        assert_eq!(controls, ["button:0", "button:1", "button:4", "button:5"]);
    }

    #[test]
    fn maps_each_dpad_direction() {
        let controls = controls_from_xinput_flags(0x0001 | 0x0002 | 0x0004 | 0x0008);
        assert_eq!(
            controls,
            ["hat:0:up", "hat:0:down", "hat:0:left", "hat:0:right"]
        );
    }

    #[test]
    fn ignores_unknown_bits() {
        assert!(controls_from_xinput_flags(0x0400).is_empty());
    }

    #[test]
    fn native_struct_layout_matches_xinput_contract() {
        assert_eq!(std::mem::size_of::<XInputGamepad>(), 12);
        assert_eq!(std::mem::size_of::<XInputState>(), 16);
    }
}
