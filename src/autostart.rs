//! Starting Glade when the user signs in to Windows.

use std::ptr::null_mut;

use windows_sys::Win32::System::Registry::*;
use windows_sys::core::{PCWSTR, w};

const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
/// Where the Task Manager notes which of them the user switched off.
const SWITCHED: PCWSTR =
    w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");
const NAME: PCWSTR = w!("Glade");

pub fn is_on() -> bool {
    unsafe {
        let found = RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            NAME,
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            null_mut(),
        );
        let mut state = [0u8; 64];
        let mut size = state.len() as u32;
        let noted = RegGetValueW(
            HKEY_CURRENT_USER,
            SWITCHED,
            NAME,
            RRF_RT_REG_BINARY,
            null_mut(),
            state.as_mut_ptr().cast(),
            &mut size,
        );
        // An odd first number means switched off.
        found == 0 && !(noted == 0 && state[0] & 1 == 1)
    }
}

/// Returns false when Windows did not accept the change.
pub fn set(on: bool) -> bool {
    unsafe {
        if !on {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME);
            return !is_on();
        }
        let Ok(program) = std::env::current_exe() else {
            return false;
        };
        use std::os::windows::ffi::OsStrExt;
        let quote = u16::from(b'"');
        let mut line = vec![quote];
        line.extend(program.as_os_str().encode_wide());
        line.extend([quote, 0]);
        let size = (line.len() * 2) as u32;
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            RUN,
            NAME,
            REG_SZ,
            line.as_ptr().cast(),
            size,
        );
        // The newest choice counts, also over an older one in Task Manager.
        RegDeleteKeyValueW(HKEY_CURRENT_USER, SWITCHED, NAME);
        is_on()
    }
}
