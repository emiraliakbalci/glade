//! Plays the sounds of the forest. A thread of its own does the work, and it
//! only runs while the sound is switched on. It also notices when something
//! else plays: it asks Windows how loud other programs are, never what they
//! play.

use std::ffi::c_void;
use std::mem::zeroed;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::Media::Audio::*;
use windows_sys::Win32::System::Com::*;
use windows_sys::Win32::System::Threading::{CreateEventW, SetEvent, WaitForSingleObject};
use windows_sys::core::GUID;

use crate::sound::{Cue, LEVELS, Mixer, RATE, Scene};

/// Pieces of sound that wait for the speakers. Few, so that a click is heard
/// at once.
const PIECES: usize = 4;
const PIECE: usize = RATE as usize / 40;
/// How long the others must be silent before the forest comes back.
const PATIENCE: Duration = Duration::from_secs(6);

/// A bell that wakes the thread.
struct Bell(HANDLE);

// Windows allows ringing and waiting from any thread.
unsafe impl Send for Bell {}
unsafe impl Sync for Bell {}

impl Bell {
    fn ring(&self) {
        unsafe { SetEvent(self.0) };
    }

    fn wait(&self, milliseconds: u32) {
        unsafe { WaitForSingleObject(self.0, milliseconds) };
    }
}

impl Drop for Bell {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

#[derive(Clone, Default, PartialEq)]
struct Wish {
    level: usize,
    /// The forest can be seen.
    visible: bool,
    scene: Scene,
    cues: Vec<Cue>,
    quit: bool,
}

struct Shared {
    wish: Mutex<Wish>,
    bell: Bell,
}

impl Shared {
    fn wish(&self) -> std::sync::MutexGuard<'_, Wish> {
        self.wish.lock().unwrap_or_else(|e| e.into_inner())
    }
}

pub struct Speaker {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl Speaker {
    pub fn new() -> Self {
        let bell = Bell(unsafe { CreateEventW(null(), 0, 0, null()) });
        let wish = Mutex::new(Wish::default());
        Self {
            shared: Arc::new(Shared { wish, bell }),
            thread: None,
        }
    }

    /// Call this with every picture. `level` is a place in `LEVELS`.
    pub fn tell(&mut self, level: usize, visible: bool, scene: Scene, cues: Vec<Cue>) {
        let level = level.min(LEVELS.len() - 1);
        let gone = self.thread.as_ref().is_none_or(|t| t.is_finished());
        if level == 0 && gone {
            self.thread = None;
            return;
        }
        {
            let mut wish = self.shared.wish();
            let wake = wish.level != level || wish.visible != visible || !cues.is_empty();
            wish.level = level;
            wish.visible = visible;
            wish.scene = scene;
            // Nobody should hear old clicks later.
            if visible && wish.cues.len() < 20 {
                wish.cues.extend(cues);
            }
            if wake {
                self.shared.bell.ring();
            }
        }
        if gone {
            let shared = self.shared.clone();
            let name = thread::Builder::new().name("sound".into());
            self.thread = name.spawn(move || play(&shared)).ok();
        }
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        self.shared.wish().quit = true;
        self.shared.bell.ring();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The work of the thread. It ends when the sound is off.
fn play(shared: &Shared) {
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let mut mixer = Mixer::new(seed.map_or(1, |d| d.as_millis() as u32));
    let listener = Listener::new();
    let mut out: Option<Output> = None;
    let mut retry = Instant::now();
    loop {
        let mut wish = shared.wish();
        let cues = std::mem::take(&mut wish.cues);
        let Wish {
            level,
            visible,
            scene,
            quit,
            ..
        } = *wish;
        drop(wish);

        let wanted = level > 0 && visible && !quit;
        // Nobody needs to listen for others while nothing should play.
        let open = listener.is_quiet(wanted);
        mixer.set_scene(scene);
        match (open, quit) {
            (true, _) => mixer.fade(LEVELS[level], if out.is_some() { 1.2 } else { 3.0 }),
            (false, true) => mixer.fade(0.0, 0.15),
            (false, false) => mixer.fade(0.0, 1.2),
        }

        if out.is_none() {
            if quit || level == 0 {
                return;
            }
            if open && Instant::now() >= retry {
                mixer.forget();
                out = Output::new(&shared.bell);
                // No speakers now, but maybe later.
                retry = Instant::now() + Duration::from_secs(5);
            }
        }
        let Some(speakers) = &mut out else {
            shared.bell.wait(if wanted { 100 } else { u32::MAX });
            continue;
        };
        for cue in cues {
            mixer.cue(cue);
        }
        if !speakers.feed(&mut mixer) || mixer.is_silent() {
            out = None;
            continue;
        }
        shared.bell.wait(100);
    }
}

struct Piece {
    head: WAVEHDR,
    sound: Vec<[i16; 2]>,
}

/// The open speakers.
struct Output {
    handle: HWAVEOUT,
    /// Windows keeps their addresses, so this list never grows or shrinks.
    pieces: Vec<Piece>,
    mixed: Vec<[f32; 2]>,
}

const HEAD: u32 = size_of::<WAVEHDR>() as u32;

impl Output {
    fn new(bell: &Bell) -> Option<Self> {
        let format = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 2,
            nSamplesPerSec: RATE,
            nAvgBytesPerSec: RATE * 4,
            nBlockAlign: 4,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        unsafe {
            let mut handle: HWAVEOUT = zeroed();
            let call = bell.0 as usize;
            if waveOutOpen(&mut handle, WAVE_MAPPER, &format, call, 0, CALLBACK_EVENT) != 0 {
                return None;
            }
            let mut all = Self {
                handle,
                pieces: (0..PIECES)
                    .map(|_| Piece {
                        head: zeroed(),
                        sound: vec![[0; 2]; PIECE],
                    })
                    .collect(),
                mixed: vec![[0.0; 2]; PIECE],
            };
            for piece in &mut all.pieces {
                piece.head.lpData = piece.sound.as_mut_ptr().cast();
                piece.head.dwBufferLength = (PIECE * 4) as u32;
                if waveOutPrepareHeader(handle, &mut piece.head, HEAD) != 0 {
                    return None;
                }
                // Ready to be filled.
                piece.head.dwFlags |= WHDR_DONE;
            }
            Some(all)
        }
    }

    /// Fills every piece that was played. Returns false when the speakers are
    /// gone.
    fn feed(&mut self, mixer: &mut Mixer) -> bool {
        for piece in &mut self.pieces {
            // Windows changes this from its own thread.
            let flags = unsafe { (&raw const piece.head.dwFlags).read_volatile() };
            if flags & WHDR_DONE == 0 {
                continue;
            }
            mixer.fill(&mut self.mixed);
            for (to, from) in piece.sound.iter_mut().zip(&self.mixed) {
                *to = from.map(|v| (v * 32_767.0) as i16);
            }
            if unsafe { waveOutWrite(self.handle, &mut piece.head, HEAD) } != 0 {
                return false;
            }
        }
        true
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        unsafe {
            waveOutReset(self.handle);
            for piece in &mut self.pieces {
                waveOutUnprepareHeader(self.handle, &mut piece.head, HEAD);
            }
            waveOutClose(self.handle);
        }
    }
}

/// An object of Windows, given back when it is no longer needed.
struct Object(*mut c_void);

impl Object {
    /// The function at this place in the table of the object.
    unsafe fn at<F: Copy>(&self, place: usize) -> F {
        const { assert!(size_of::<F>() == size_of::<usize>()) };
        unsafe {
            let table = *self.0.cast::<*const usize>();
            std::mem::transmute_copy(&*table.add(place))
        }
    }

    /// Calls a function that hands out another object.
    unsafe fn get(call: impl FnOnce(*mut *mut c_void) -> i32) -> Option<Self> {
        let mut found = null_mut();
        (call(&mut found) >= 0 && !found.is_null()).then_some(Self(found))
    }

    /// Another side of the same object.
    unsafe fn side(&self, id: &GUID) -> Option<Self> {
        type Query = unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> i32;
        unsafe {
            let query: Query = self.at(0);
            Self::get(|out| query(self.0, id, out))
        }
    }
}

impl Drop for Object {
    fn drop(&mut self) {
        type Release = unsafe extern "system" fn(*mut c_void) -> u32;
        unsafe {
            let release: Release = self.at(2);
            release(self.0);
        }
    }
}

const UNKNOWN: u8 = 0;
const QUIET: u8 = 1;
const BUSY: u8 = 2;

#[derive(Default)]
struct Notes {
    wanted: AtomicBool,
    quit: AtomicBool,
    found: AtomicU8,
}

/// Asks the ears from a thread of its own. Windows takes its time to answer,
/// and the forest would stutter while waiting for it.
struct Listener {
    notes: Arc<Notes>,
    thread: Option<JoinHandle<()>>,
}

impl Listener {
    fn new() -> Self {
        let notes = Arc::new(Notes::default());
        let shared = notes.clone();
        let name = thread::Builder::new().name("listener".into());
        let thread = name.spawn(move || listen(&shared)).ok();
        Self { notes, thread }
    }

    /// True when the forest may play. Nothing is checked while it is not
    /// `wanted`.
    fn is_quiet(&self, wanted: bool) -> bool {
        if self.notes.wanted.swap(wanted, Ordering::Relaxed) != wanted {
            self.notes.found.store(UNKNOWN, Ordering::Relaxed);
            self.wake();
        }
        wanted && (self.thread.is_none() || self.notes.found.load(Ordering::Relaxed) == QUIET)
    }

    fn wake(&self) {
        if let Some(thread) = &self.thread {
            thread.thread().unpark();
        }
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.notes.quit.store(true, Ordering::Relaxed);
        self.wake();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn listen(notes: &Notes) {
    let mut ears = Ears::new();
    while !notes.quit.load(Ordering::Relaxed) {
        if !notes.wanted.load(Ordering::Relaxed) {
            ears.rest();
            thread::park();
            continue;
        }
        let found = if ears.others_play() { BUSY } else { QUIET };
        // The forest may have gone out of sight meanwhile.
        if notes.wanted.load(Ordering::Relaxed) {
            notes.found.store(found, Ordering::Relaxed);
        }
        thread::park_timeout(Duration::from_millis(600));
    }
}

/// Listens for how loud other programs are.
struct Ears {
    devices: Option<Object>,
    /// Looks in a row that found another sound.
    heard: u32,
    last: Option<Instant>,
    /// The forest was silent, so the first sound already counts.
    fresh: bool,
}

impl Ears {
    fn new() -> Self {
        const DEVICES: GUID = GUID::from_u128(0xbcde0395_e52f_467c_8e3d_c4579291692e);
        const I_DEVICES: GUID = GUID::from_u128(0xa95664d2_9614_4f35_a746_de8db63617e6);
        let devices = unsafe {
            CoInitializeEx(null(), COINIT_MULTITHREADED as u32);
            Object::get(|out| CoCreateInstance(&DEVICES, null_mut(), CLSCTX_ALL, &I_DEVICES, out))
        };
        Self {
            devices,
            heard: 0,
            last: None,
            fresh: true,
        }
    }

    /// Forgets what was heard.
    fn rest(&mut self) {
        (self.heard, self.last, self.fresh) = (0, None, true);
    }

    /// True while music, a video or a call plays, and for a moment after it.
    /// Short sounds, such as a new message, do not count. Call this about twice
    /// a second.
    fn others_play(&mut self) -> bool {
        let now = Instant::now();
        let waiting = self.last.is_some_and(|l| now - l < PATIENCE);
        if self.loudest() > 0.001 {
            self.heard += 1;
            // While it waits, every sound keeps it waiting.
            if self.heard >= 3 || waiting || self.fresh {
                self.last = Some(now);
            }
        } else {
            self.heard = 0;
        }
        self.fresh = false;
        self.last.is_some_and(|l| now - l < PATIENCE)
    }

    fn loudest(&self) -> f32 {
        let Some(devices) = &self.devices else {
            return 0.0;
        };
        // Calls may use other speakers than music.
        [eMultimedia, eCommunications]
            .into_iter()
            .filter_map(|role| unsafe { loudest_on(devices, role) })
            .fold(0.0, f32::max)
    }
}

/// The loudest other program on the speakers for this use.
unsafe fn loudest_on(devices: &Object, role: ERole) -> Option<f32> {
    const MANAGER: GUID = GUID::from_u128(0x77aa99a0_1bd6_484f_8bc7_2c654c9a9b6f);
    const CONTROL: GUID = GUID::from_u128(0xbfb7ff88_7239_4fc9_8fa2_07c950be9c6d);
    const METER: GUID = GUID::from_u128(0xc02216f6_8c67_4b5b_9d00_d008e73e0064);
    type This = *mut c_void;
    type Out = *mut *mut c_void;
    type GetDevice = unsafe extern "system" fn(This, EDataFlow, ERole, Out) -> i32;
    type Activate = unsafe extern "system" fn(This, *const GUID, u32, *const c_void, Out) -> i32;
    type GetList = unsafe extern "system" fn(This, Out) -> i32;
    type GetNumber = unsafe extern "system" fn(This, *mut i32) -> i32;
    type GetSession = unsafe extern "system" fn(This, i32, Out) -> i32;
    type IsSystem = unsafe extern "system" fn(This) -> i32;
    type GetPeak = unsafe extern "system" fn(This, *mut f32) -> i32;
    unsafe {
        let get: GetDevice = devices.at(4);
        let device = Object::get(|out| get(devices.0, eRender, role, out))?;
        let activate: Activate = device.at(3);
        let manager = Object::get(|out| activate(device.0, &MANAGER, CLSCTX_ALL, null(), out))?;
        let get: GetList = manager.at(5);
        let list = Object::get(|out| get(manager.0, out))?;
        let count: GetNumber = list.at(3);
        let session: GetSession = list.at(4);
        let mut many = 0;
        count(list.0, &mut many);
        let mut loudest = 0.0f32;
        for i in 0..many {
            let Some(one) = Object::get(|out| session(list.0, i, out)) else {
                continue;
            };
            let (Some(control), Some(meter)) = (one.side(&CONTROL), one.side(&METER)) else {
                continue;
            };
            let state: GetNumber = control.at(3);
            let process: GetNumber = control.at(14);
            let is_system: IsSystem = control.at(15);
            let (mut active, mut owner) = (0, 0);
            state(control.0, &mut active);
            process(control.0, &mut owner);
            let own = owner as u32 == std::process::id();
            if active != AudioSessionStateActive || own || is_system(control.0) == 0 {
                continue;
            }
            let peak: GetPeak = meter.at(3);
            let mut loud = 0.0;
            if peak(meter.0, &mut loud) >= 0 {
                loudest = loudest.max(loud);
            }
        }
        Some(loudest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Says how loud other programs are right now:
    /// `cargo test --release what_others_play -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn what_others_play() {
        let ears = Ears::new();
        let start = Instant::now();
        let first = ears.loudest();
        println!("one look takes {:?}, {first:.5}", start.elapsed());
        for _ in 0..16 {
            thread::sleep(Duration::from_millis(500));
            let look = Instant::now();
            let loud = ears.loudest();
            let took = look.elapsed().as_millis();
            println!("{:.1}s {loud:.5} {took}ms", start.elapsed().as_secs_f32());
        }
    }
}
