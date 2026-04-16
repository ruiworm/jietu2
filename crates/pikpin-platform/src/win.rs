//! Windows implementation of `PlatformOps`.

use crate::PlatformOps;
use raw_window_handle::RawWindowHandle;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, HWND_TOPMOST, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
};

pub struct Ops;

impl Ops {
    pub fn new() -> Self { Self }
}

impl Default for Ops {
    fn default() -> Self { Self::new() }
}

fn hwnd_from(handle: RawWindowHandle) -> Option<HWND> {
    if let RawWindowHandle::Win32(h) = handle {
        Some(HWND(h.hwnd.get() as *mut _))
    } else {
        None
    }
}

impl PlatformOps for Ops {
    fn set_click_through(&self, handle: RawWindowHandle, on: bool) {
        let Some(hwnd) = hwnd_from(handle) else { return };
        unsafe {
            let mut style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let flag = (WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0) as isize;
            if on {
                style |= flag;
            } else {
                style &= !flag;
            }
            let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style);
        }
    }

    fn set_always_on_top_extreme(&self, handle: RawWindowHandle) {
        let Some(hwnd) = hwnd_from(handle) else { return };
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0, 0, 0, 0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    fn hide_from_taskbar(&self, handle: RawWindowHandle) {
        let Some(hwnd) = hwnd_from(handle) else { return };
        unsafe {
            let mut style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            style |= WS_EX_TOOLWINDOW.0 as isize;
            let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style);
        }
    }
}
