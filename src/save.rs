//! Keeps the forest in one small text file on this computer.

use std::path::PathBuf;
use std::{env, fs, io};

/// `GLADE_HOME` can name another folder, which is useful for checking.
fn folder() -> Option<PathBuf> {
    env::var_os("GLADE_HOME").map(PathBuf::from).or_else(|| {
        let base = env::var_os("APPDATA").or_else(|| env::var_os("HOME"))?;
        Some(PathBuf::from(base).join("Glade"))
    })
}

pub fn read() -> io::Result<String> {
    let folder = folder().ok_or(io::ErrorKind::NotFound)?;
    fs::read_to_string(folder.join("forest.txt"))
}

/// Writes a new file first and then swaps it in, so that a power cut never
/// leaves half a forest.
pub fn write(text: &str) -> io::Result<()> {
    let folder = folder().ok_or(io::ErrorKind::NotFound)?;
    fs::create_dir_all(&folder)?;
    let fresh = folder.join("forest.new");
    fs::write(&fresh, text)?;
    fs::rename(fresh, folder.join("forest.txt"))
}

/// The forest from before the last new one.
pub fn read_before() -> Option<String> {
    fs::read_to_string(folder()?.join("forest.before")).ok()
}

pub fn write_before(text: &str) -> bool {
    folder().is_some_and(|f| {
        fs::create_dir_all(&f).is_ok() && fs::write(f.join("forest.before"), text).is_ok()
    })
}

pub fn read_settings() -> String {
    let text = folder().and_then(|f| fs::read_to_string(f.join("settings.txt")).ok());
    text.unwrap_or_default()
}

pub fn write_settings(text: &str) {
    if let Some(folder) = folder() {
        let file = folder.join("settings.txt");
        let _ = fs::create_dir_all(&folder).and_then(|()| fs::write(file, text));
    }
}

/// Puts a file that could not be understood aside instead of losing it.
pub fn set_aside() {
    if let Some(folder) = folder() {
        let _ = fs::rename(folder.join("forest.txt"), folder.join("forest.old"));
    }
}

/// Remembers that Glade hid the desktop icons, so that closing Glade can
/// bring them back, and the next start can hide them again.
pub fn note_icons_hidden(hidden: bool) {
    set_note("icons-hidden", hidden);
}

pub fn icons_hidden() -> bool {
    has_note("icons-hidden")
}

/// A note is an empty file: it is there or it is not.
pub fn set_note(name: &str, there: bool) {
    if let Some(folder) = folder() {
        let note = folder.join(name);
        if there {
            let _ = fs::create_dir_all(&folder).and_then(|()| fs::write(note, ""));
        } else {
            let _ = fs::remove_file(note);
        }
    }
}

pub fn has_note(name: &str) -> bool {
    folder().is_some_and(|f| f.join(name).exists())
}

/// Deletes everything that Glade wrote, and nothing else.
pub fn delete_all() {
    let Some(folder) = folder() else { return };
    for name in [
        "forest.txt",
        "forest.new",
        "forest.old",
        "forest.before",
        "settings.txt",
        "icons-hidden",
        "setup-no",
        "sound-told",
    ] {
        let _ = fs::remove_file(folder.join(name));
    }
    // This only works when the folder is empty.
    let _ = fs::remove_dir(folder);
}
