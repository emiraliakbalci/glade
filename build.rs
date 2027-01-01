//! Puts the icon and the version into glade.exe, without extra tools: this
//! writes the small resource file that the linker understands.

use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=assets/glade.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let icon = fs::read("assets/glade.ico").expect("the icon is missing");
    let mut file = Vec::new();
    resource(&mut file, 0, 0, &[]);

    // An icon file is a list of pictures. Windows wants each one on its own.
    let count = u16::from_le_bytes([icon[4], icon[5]]);
    let mut group = icon[..6].to_vec();
    for i in 0..count {
        let entry = &icon[6 + i as usize * 16..][..16];
        let number = |at: usize| u32::from_le_bytes(entry[at..at + 4].try_into().unwrap()) as usize;
        resource(&mut file, 3, i + 1, &icon[number(12)..][..number(8)]);
        group.extend(&entry[..12]);
        group.extend((i + 1).to_le_bytes());
    }
    resource(&mut file, 14, 1, &group);
    resource(&mut file, 16, 1, &version());

    let path = Path::new(&env::var("OUT_DIR").unwrap()).join("glade.res");
    fs::write(&path, file).unwrap();
    println!("cargo:rustc-link-arg-bins={}", path.display());
}

fn resource(file: &mut Vec<u8>, kind: u16, name: u16, data: &[u8]) {
    file.extend((data.len() as u32).to_le_bytes());
    file.extend(32u32.to_le_bytes());
    for id in [kind, name] {
        file.extend([0xFF, 0xFF]);
        file.extend(id.to_le_bytes());
    }
    // Version, flags, language (English), version, characteristics.
    file.extend(0u32.to_le_bytes());
    file.extend(0x1030u16.to_le_bytes());
    file.extend(if kind == 0 { 0u16 } else { 0x0409 }.to_le_bytes());
    file.extend([0; 8]);
    file.extend(data);
    file.resize(file.len().next_multiple_of(4), 0);
}

fn wide(text: &str) -> Vec<u8> {
    let all = text.encode_utf16().chain([0]);
    all.flat_map(u16::to_le_bytes).collect()
}

/// One block of the version information, with smaller blocks inside.
fn block(key: &str, value: &[u8], is_text: bool, inside: &[Vec<u8>]) -> Vec<u8> {
    let length = if is_text {
        value.len() / 2
    } else {
        value.len()
    };
    let mut all = vec![0; 2];
    all.extend((length as u16).to_le_bytes());
    all.extend(u16::from(is_text).to_le_bytes());
    all.extend(wide(key));
    all.resize(all.len().next_multiple_of(4), 0);
    all.extend(value);
    for part in inside {
        all.resize(all.len().next_multiple_of(4), 0);
        all.extend(part);
    }
    let size = (all.len() as u16).to_le_bytes();
    all[..2].copy_from_slice(&size);
    all
}

fn version() -> Vec<u8> {
    let part = |name: &str| env::var(name).unwrap().parse::<u32>().unwrap();
    let high = part("CARGO_PKG_VERSION_MAJOR") << 16 | part("CARGO_PKG_VERSION_MINOR");
    let low = part("CARGO_PKG_VERSION_PATCH") << 16;
    let numbers = [
        0xFEEF_04BD,
        0x1_0000,
        high,
        low,
        high,
        low,
        0x3F,
        0,
        0x4_0004,
        1,
        0,
        0,
        0,
    ];
    let numbers: Vec<u8> = numbers.into_iter().flat_map(u32::to_le_bytes).collect();
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let strings = [
        ("CompanyName", "Glade contributors"),
        ("FileDescription", "Glade"),
        ("FileVersion", &version),
        ("LegalCopyright", "MIT licence"),
        ("OriginalFilename", "glade.exe"),
        ("ProductName", "Glade"),
        ("ProductVersion", &version),
    ]
    .map(|(key, text)| block(key, &wide(text), true, &[]));
    let table = block("040904B0", &[], true, &strings);
    let strings = block("StringFileInfo", &[], true, &[table]);
    let language = block("Translation", &[0x09, 0x04, 0xB0, 0x04], false, &[]);
    let languages = block("VarFileInfo", &[], true, &[language]);
    block("VS_VERSION_INFO", &numbers, false, &[strings, languages])
}
