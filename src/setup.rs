//! Copies Glade to a fixed place on this computer, and removes it again. It
//! only touches the user's own folders and never needs administrator rights.

use std::ffi::{OsStr, c_void};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::null_mut;
use std::time::Duration;
use std::{env, fs, io, thread};

use windows_sys::Win32::System::Com::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::{GUID, PCWSTR, w};

use crate::{autostart, desktop, save};

/// The entry in the Windows list of apps.
const ENTRY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Glade");

fn wide(text: impl AsRef<OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain([0]).collect()
}

fn folder() -> Option<PathBuf> {
    Some(PathBuf::from(env::var_os("LOCALAPPDATA")?).join("Programs\\Glade"))
}

fn start_menu() -> Option<PathBuf> {
    let programs = "Microsoft\\Windows\\Start Menu\\Programs\\Glade.lnk";
    Some(PathBuf::from(env::var_os("APPDATA")?).join(programs))
}

fn same_place(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

fn ask(text: &str, kind: MESSAGEBOX_STYLE) -> i32 {
    desktop::use_real_pixels();
    let flags = kind | MB_SETFOREGROUND | MB_TOPMOST;
    unsafe { MessageBoxW(null_mut(), wide(text).as_ptr(), w!("Glade"), flags) }
}

/// Called at a normal start. Returns true when this program should go on, and
/// false when the copy in the fixed place took over.
pub fn greet() -> bool {
    let (Ok(here), Some(folder)) = (env::current_exe(), folder()) else {
        return true;
    };
    let there = folder.join("glade.exe");
    if same_place(&here, &there) {
        return true;
    }
    let question = if there.exists() {
        if fs::read(&here).ok() == fs::read(&there).ok() {
            return Command::new(&there).spawn().is_err();
        }
        "Glade is already on this computer, in another version.\n\n\
         Replace it with this one? Your forest stays as it is."
    } else if save::has_note("setup-no") {
        return true;
    } else {
        "Welcome to Glade!\n\n\
         Should Glade move in on this computer? It copies itself to your own \
         programs folder and adds itself to the Start menu. You can remove it \
         in the Windows settings like any other app.\n\n\
         Otherwise it just runs from here."
    };
    if ask(question, MB_YESNO | MB_ICONQUESTION) != IDYES {
        if !there.exists() {
            save::set_note("setup-no", true);
        }
        return true;
    }
    match install() {
        Ok(program) => Command::new(program).spawn().is_err(),
        Err(e) => {
            let text = format!("That did not work, so Glade runs from here.\n\n{e}");
            ask(&text, MB_OK | MB_ICONWARNING);
            true
        }
    }
}

/// Copies this program to its place. Returns the path of the copy.
pub fn install() -> io::Result<PathBuf> {
    let here = env::current_exe()?;
    let folder = folder().ok_or(io::ErrorKind::NotFound)?;
    let there = folder.join("glade.exe");
    // Starting with Windows should use the new place, if it was on.
    let autostart = autostart::is_on();
    close_running();
    fs::create_dir_all(&folder)?;
    if !same_place(&here, &there) {
        // A new file first, so that a full disk never leaves half a program.
        let fresh = folder.join("glade.new");
        fs::copy(&here, &fresh)?;
        let mut tries = 0;
        while let Err(e) = fs::rename(&fresh, &there) {
            tries += 1;
            if tries > 20 {
                let _ = fs::remove_file(&fresh);
                return Err(e);
            }
            thread::sleep(Duration::from_millis(150));
        }
    }
    save::set_note("setup-no", false);
    if let Some(link) = start_menu() {
        // Nice to have: Glade also works without it.
        let _ = unsafe { make_link(&there, &link) };
    }
    add_entry(&folder, &there);
    if autostart {
        autostart::set_for(&there);
    }
    Ok(there)
}

/// Asks first, unless it is `quiet`. The forest stays unless the user wants
/// it gone too.
pub fn uninstall(quiet: bool) -> i32 {
    let Some(folder) = folder() else { return 1 };
    let mut forest_too = false;
    if !quiet {
        let text = "Remove Glade from this computer?\n\n\
                    Your own desktop picture comes back.";
        if ask(text, MB_YESNO | MB_ICONQUESTION) != IDYES {
            return 0;
        }
        let text = "Should your forest be deleted too?\n\n\
                    Otherwise it is kept, in case you come back one day.";
        let kind = MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2;
        forest_too = ask(text, kind) == IDYES;
    }
    close_running();
    autostart::set(false);
    if let Some(link) = start_menu() {
        let _ = fs::remove_file(link);
    }
    unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, ENTRY) };
    if forest_too {
        save::delete_all();
    }
    let there = folder.join("glade.exe");
    if fs::remove_file(&there).is_ok() {
        let _ = fs::remove_dir(&folder);
    } else if there.exists()
        && let Some(above) = folder.parent()
    {
        // A running program cannot delete itself. This waits until it ended.
        const NO_WINDOW: u32 = 0x0800_0000;
        let _ = Command::new("cmd")
            .args([
                "/c",
                "ping -n 3 127.0.0.1 >nul & del Glade\\glade.exe & rmdir Glade",
            ])
            .current_dir(above)
            .creation_flags(NO_WINDOW)
            .spawn();
    }
    if !quiet {
        ask("Glade is gone. Goodbye!", MB_OK | MB_ICONINFORMATION);
    }
    0
}

fn close_running() {
    for _ in 0..50 {
        if !desktop::ask_running_to_quit() {
            return;
        }
        thread::sleep(Duration::from_millis(100));
    }
}

fn add_entry(folder: &Path, program: &Path) {
    let size = fs::metadata(program).map_or(0, |m| m.len() / 1024) as u32;
    let program = program.display();
    let texts = [
        (w!("DisplayName"), "Glade".to_string()),
        (w!("DisplayVersion"), env!("CARGO_PKG_VERSION").to_string()),
        (w!("Publisher"), "Glade contributors".to_string()),
        (w!("DisplayIcon"), program.to_string()),
        (w!("InstallLocation"), folder.display().to_string()),
        (w!("UninstallString"), format!("\"{program}\" --uninstall")),
        (
            w!("QuietUninstallString"),
            format!("\"{program}\" --uninstall --quiet"),
        ),
    ];
    unsafe {
        for (name, text) in texts {
            let text = wide(text);
            let size = (text.len() * 2) as u32;
            let data = text.as_ptr().cast();
            RegSetKeyValueW(HKEY_CURRENT_USER, ENTRY, name, REG_SZ, data, size);
        }
        for (name, number) in [
            (w!("NoModify"), 1),
            (w!("NoRepair"), 1),
            (w!("EstimatedSize"), size),
        ] {
            let data = (&raw const number).cast();
            RegSetKeyValueW(HKEY_CURRENT_USER, ENTRY, name, REG_DWORD, data, 4);
        }
    }
}

/// Makes a shortcut in the Start menu.
unsafe fn make_link(program: &Path, link: &Path) -> Result<(), i32> {
    const SHELL_LINK: GUID = GUID::from_u128(0x00021401_0000_0000_c000_000000000046);
    const I_SHELL_LINK: GUID = GUID::from_u128(0x000214f9_0000_0000_c000_000000000046);
    const I_PERSIST_FILE: GUID = GUID::from_u128(0x0000010b_0000_0000_c000_000000000046);
    // Places in the function tables of the two interfaces.
    const QUERY: usize = 0;
    const RELEASE: usize = 2;
    const SET_DESCRIPTION: usize = 7;
    const SET_PATH: usize = 20;
    const SAVE: usize = 6;
    type Object = *mut *const [*const c_void; 21];
    type Query = unsafe extern "system" fn(Object, *const GUID, *mut *mut c_void) -> i32;
    type Release = unsafe extern "system" fn(Object) -> u32;
    type SetText = unsafe extern "system" fn(Object, PCWSTR) -> i32;
    type Save = unsafe extern "system" fn(Object, PCWSTR, i32) -> i32;
    let check = |code: i32| if code < 0 { Err(code) } else { Ok(()) };
    unsafe {
        CoInitializeEx(null_mut(), COINIT_APARTMENTTHREADED as u32);
        let mut made = null_mut();
        let kind = CLSCTX_INPROC_SERVER;
        check(CoCreateInstance(
            &SHELL_LINK,
            null_mut(),
            kind,
            &I_SHELL_LINK,
            &mut made,
        ))?;
        let object = made as Object;
        let entry = |object: Object, at: usize| *(*object).cast::<*const c_void>().add(at);
        let query: Query = std::mem::transmute(entry(object, QUERY));
        let release: Release = std::mem::transmute(entry(object, RELEASE));
        let set_path: SetText = std::mem::transmute(entry(object, SET_PATH));
        let describe: SetText = std::mem::transmute(entry(object, SET_DESCRIPTION));
        let mut done = check(set_path(object, wide(program).as_ptr()));
        describe(object, w!("A living forest behind your desktop icons"));
        let mut file = null_mut();
        if done.is_ok() {
            done = check(query(object, &I_PERSIST_FILE, &mut file));
        }
        if done.is_ok() {
            let file = file as Object;
            let save: Save = std::mem::transmute(entry(file, SAVE));
            let release: Release = std::mem::transmute(entry(file, RELEASE));
            done = check(save(file, wide(link).as_ptr(), 1));
            release(file);
        }
        release(object);
        done
    }
}
