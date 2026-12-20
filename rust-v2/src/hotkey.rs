//! Windows Game Bar "Record That" keyboard shortcut injection.

#[cfg(windows)]
pub fn trigger_record_that() {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        KEYEVENTF_KEYUP, VK_LWIN, VK_MENU, keybd_event,
    };

    const VK_G: u8 = b'G';
    unsafe {
        keybd_event(VK_LWIN as u8, 0, 0, 0);
        keybd_event(VK_MENU as u8, 0, 0, 0);
        keybd_event(VK_G, 0, 0, 0);
        keybd_event(VK_G, 0, KEYEVENTF_KEYUP, 0);
        keybd_event(VK_MENU as u8, 0, KEYEVENTF_KEYUP, 0);
        keybd_event(VK_LWIN as u8, 0, KEYEVENTF_KEYUP, 0);
    }
}

#[cfg(not(windows))]
pub fn trigger_record_that() {}
