//! Makes the background of the taskbar see-through. Its buttons, icons and
//! clock stay as they are, because only the background is asked for.

use std::ffi::c_void;
use std::ptr::null;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, PostMessageW, WM_DWMCOMPOSITIONCHANGED,
};
use windows_sys::core::{BOOL, s, w};

#[repr(C)]
struct Look {
    state: u32,
    flags: u32,
    colour: u32,
    animation: u32,
}

#[repr(C)]
struct Attribute {
    kind: u32,
    data: *mut c_void,
    size: usize,
}

type SetAttribute = unsafe extern "system" fn(HWND, *mut Attribute) -> BOOL;

/// Puts the normal taskbar back when it goes away.
#[derive(Default)]
pub struct Taskbar {
    clear: bool,
    last: Option<Instant>,
}

impl Taskbar {
    /// Call this often: Windows puts its own background back now and then,
    /// for example when the Start menu opens. While the choice is off, and
    /// was off before, this leaves the taskbar alone.
    pub fn show(&mut self, clear: bool) {
        if !clear {
            if std::mem::take(&mut self.clear) {
                restore();
            }
            return;
        }
        let soon = Duration::from_millis(90);
        if self.clear && self.last.is_some_and(|l| l.elapsed() < soon) {
            return;
        }
        self.clear = true;
        self.last = Some(Instant::now());
        make_clear();
    }
}

impl Drop for Taskbar {
    fn drop(&mut self) {
        self.show(false);
    }
}

fn make_clear() {
    // Windows has no official way to do this, so the function may be missing
    // one day. Then the taskbar just stays normal.
    const ACCENT: u32 = 19;
    const SEE_THROUGH: u32 = 2;
    unsafe {
        let user = GetModuleHandleW(w!("user32.dll"));
        let Some(found) = GetProcAddress(user, s!("SetWindowCompositionAttribute")) else {
            return;
        };
        let set: SetAttribute = std::mem::transmute(found);
        let taskbar = FindWindowW(w!("Shell_TrayWnd"), null());
        if taskbar.is_null() {
            return;
        }
        let mut look = Look {
            state: SEE_THROUGH,
            flags: 2,
            colour: 0,
            animation: 0,
        };
        let mut attribute = Attribute {
            kind: ACCENT,
            data: (&raw mut look).cast(),
            size: size_of::<Look>(),
        };
        set(taskbar, &mut attribute);
    }
}

/// Asks the taskbar to choose its own background again.
fn restore() {
    unsafe {
        let taskbar = FindWindowW(w!("Shell_TrayWnd"), null());
        if !taskbar.is_null() {
            PostMessageW(taskbar, WM_DWMCOMPOSITIONCHANGED, 1, 0);
        }
    }
}
