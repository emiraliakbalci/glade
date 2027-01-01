//! Everything that talks to Windows: the wallpaper window, the tray icon, the
//! mouse, and knowing when nobody can see the desktop.

use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::Threading::{
    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CreateMutexW, CreateWaitableTimerExW, SetWaitableTimer,
    TIMER_ALL_ACCESS,
};
use windows_sys::Win32::UI::Accessibility::AccessibleObjectFromWindow;
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetDoubleClickTime, VK_LBUTTON, VK_RBUTTON,
};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::{BOOL, GUID, PCWSTR, w};

const CONTROL_CLASS: PCWSTR = w!("GladeControl");
const WALLPAPER_CLASS: PCWSTR = w!("GladeWallpaper");
const TRAY_MESSAGE: u32 = WM_APP + 1;
const TRAY_ID: u32 = 1;
const MENU_PAUSE: usize = 1;
const MENU_QUIT: usize = 2;
const MENU_AUTOSTART: usize = 3;
const MENU_SETTINGS: usize = 4;
const MENU_VERSION: usize = 5;
/// Opened in the browser of the user. Glade itself never goes online.
const NEW_VERSIONS: PCWSTR = w!("https://github.com/emiraliakbalci/glade/releases");
const MENU_TIMES: usize = 10;
const MENU_WEATHER: usize = 30;
const MENU_SOUND: usize = 50;

/// In the order of `weather::CHOICES`.
const WEATHER: [PCWSTR; 6] = [
    w!("Own weather"),
    w!("Clear"),
    w!("Rain"),
    w!("Storm"),
    w!("Fog"),
    w!("Windy"),
];
/// In the order of `sound::LEVELS`.
const SOUND: [PCWSTR; 4] = [w!("Off"), w!("Quiet"), w!("Normal"), w!("Loud")];
static SOUND_CHOICE: AtomicUsize = AtomicUsize::new(0);
static WEATHER_CHOICE: AtomicUsize = AtomicUsize::new(0);
static SETTINGS_ASKED: AtomicBool = AtomicBool::new(false);

/// True once after the player picked "Settings" in the menu.
pub fn settings_asked() -> bool {
    SETTINGS_ASKED.swap(false, Ordering::Relaxed)
}

pub fn sound_choice() -> usize {
    SOUND_CHOICE.load(Ordering::Relaxed)
}

/// The time of day, the weather and the sound picked in the menu, as numbers.
pub fn menu_choices() -> [usize; 3] {
    [
        TIME_CHOICE.load(Ordering::Relaxed),
        weather_choice(),
        sound_choice(),
    ]
}

pub fn set_menu_choices([time, weather, sound]: [usize; 3]) {
    SOUND_CHOICE.store(sound.min(SOUND.len() - 1), Ordering::Relaxed);
    TIME_CHOICE.store(time.min(TIMES.len() - 1), Ordering::Relaxed);
    WEATHER_CHOICE.store(weather.min(WEATHER.len() - 1), Ordering::Relaxed);
}

/// True when a laptop is not plugged in.
pub fn on_battery() -> bool {
    unsafe {
        let mut power: SYSTEM_POWER_STATUS = zeroed();
        GetSystemPowerStatus(&mut power) != 0 && power.ACLineStatus == 0
    }
}

/// True when the computer is locked or a screen saver runs.
pub fn nobody_there() -> bool {
    unsafe {
        let mut state = 0;
        SHQueryUserNotificationState(&mut state) >= 0 && state == QUNS_NOT_PRESENT
    }
}

/// Puts all windows down, or brings them back, like the taskbar does it.
pub fn put_windows_away(away: bool) {
    const AWAY: usize = 419;
    const BACK: usize = 416;
    unsafe {
        let taskbar = FindWindowW(w!("Shell_TrayWnd"), null());
        if !taskbar.is_null() {
            PostMessageW(taskbar, WM_COMMAND, if away { AWAY } else { BACK }, 0);
        }
    }
}

pub fn weather_choice() -> usize {
    WEATHER_CHOICE.load(Ordering::Relaxed)
}

static PAUSED: AtomicBool = AtomicBool::new(false);
static TIME_CHOICE: AtomicUsize = AtomicUsize::new(0);
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

/// Pixels of the tray icon, 32 by 32, as 0xAARRGGBB.
pub type Icon = [u32; 32 * 32];

static ICON: std::sync::OnceLock<Icon> = std::sync::OnceLock::new();

pub fn paused() -> bool {
    PAUSED.load(Ordering::Relaxed)
}

/// Which time of day the forest shows.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TimeChoice {
    Clock,
    Morning,
    Day,
    Evening,
    Night,
}

/// The choices in the order of the menu.
const TIMES: [(TimeChoice, PCWSTR); 5] = [
    (TimeChoice::Clock, w!("Follow my clock")),
    (TimeChoice::Morning, w!("Morning")),
    (TimeChoice::Day, w!("Day")),
    (TimeChoice::Evening, w!("Evening")),
    (TimeChoice::Night, w!("Night")),
];

pub fn time_choice() -> TimeChoice {
    TIMES[TIME_CHOICE.load(Ordering::Relaxed)].0
}

/// The local date as year, month and day, and the hour with its fraction.
pub fn now() -> ((i32, i32, i32), f32) {
    unsafe {
        let mut t = zeroed();
        GetLocalTime(&mut t);
        let hour = t.wHour as f32 + t.wMinute as f32 / 60.0 + t.wSecond as f32 / 3600.0;
        ((t.wYear as i32, t.wMonth as i32, t.wDay as i32), hour)
    }
}

/// Uses real screen pixels, whatever the display scaling is.
pub fn use_real_pixels() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

/// Returns false when Glade is already running.
pub fn claim_single_instance() -> bool {
    unsafe {
        // The handle is kept until the program ends, on purpose.
        let mutex = CreateMutexW(null(), 1, w!("Local\\GladeWallpaperRunning"));
        !mutex.is_null() && GetLastError() != ERROR_ALREADY_EXISTS
    }
}

/// Asks a running Glade to close. Returns false when there is none.
pub fn ask_running_to_quit() -> bool {
    unsafe {
        let window = FindWindowW(CONTROL_CLASS, null());
        !window.is_null() && PostMessageW(window, WM_CLOSE, 0, 0) != 0
    }
}

/// The main screen, in real pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Screen {
    x: i32,
    y: i32,
    pub w: i32,
    pub h: i32,
    /// Height hidden by a taskbar at the bottom.
    pub covered: i32,
}

pub fn main_screen() -> Option<Screen> {
    unsafe {
        let monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return None;
        }
        let (all, work) = (info.rcMonitor, info.rcWork);
        Some(Screen {
            x: all.left,
            y: all.top,
            w: all.right - all.left,
            h: all.bottom - all.top,
            covered: all.bottom - work.bottom,
        })
    }
}

/// The hidden window that owns the tray icon and receives its clicks.
pub struct Control {
    window: HWND,
}

impl Control {
    pub fn new(icon: Icon) -> Option<Self> {
        let _ = ICON.set(icon);
        unsafe {
            TASKBAR_CREATED.store(
                RegisterWindowMessageW(w!("TaskbarCreated")),
                Ordering::Relaxed,
            );
            register_class(CONTROL_CLASS, control_proc);
            register_class(WALLPAPER_CLASS, wallpaper_proc);
            let window = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                CONTROL_CLASS,
                w!("Glade"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            );
            if window.is_null() {
                return None;
            }
            add_tray_icon(window);
            Some(Self { window })
        }
    }
}

impl Drop for Control {
    fn drop(&mut self) {
        unsafe {
            let data = tray_data(self.window);
            Shell_NotifyIconW(NIM_DELETE, &data);
            DestroyWindow(self.window);
        }
    }
}

unsafe fn register_class(
    name: PCWSTR,
    proc: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
) {
    unsafe {
        let mut class: WNDCLASSW = zeroed();
        class.lpfnWndProc = Some(proc);
        class.hInstance = GetModuleHandleW(null());
        class.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        class.lpszClassName = name;
        RegisterClassW(&class);
    }
}

unsafe fn tray_data(window: HWND) -> NOTIFYICONDATAW {
    unsafe {
        let mut data: NOTIFYICONDATAW = zeroed();
        data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = window;
        data.uID = TRAY_ID;
        data
    }
}

unsafe fn add_tray_icon(window: HWND) {
    unsafe {
        let Some(pixels) = ICON.get() else { return };
        let mask = [0u8; 32 * 32 / 8];
        let icon = CreateIcon(
            GetModuleHandleW(null()),
            32,
            32,
            1,
            32,
            mask.as_ptr(),
            pixels.as_ptr().cast(),
        );
        let mut data = tray_data(window);
        data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        data.uCallbackMessage = TRAY_MESSAGE;
        data.hIcon = icon;
        for (to, from) in data.szTip.iter_mut().zip("Glade".encode_utf16()) {
            *to = from;
        }
        Shell_NotifyIconW(NIM_ADD, &data);
        // Windows keeps its own copy of the picture.
        DestroyIcon(icon);
    }
}

unsafe fn show_menu(window: HWND) {
    unsafe {
        let menu = CreatePopupMenu();
        let pause = if paused() {
            w!("Continue")
        } else {
            w!("Pause")
        };
        let chosen = TIME_CHOICE.load(Ordering::Relaxed);
        for (i, (_, name)) in TIMES.iter().enumerate() {
            let mark = if i == chosen { MF_CHECKED } else { 0 };
            AppendMenuW(menu, MF_STRING | mark, MENU_TIMES + i, *name);
        }
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        let weather = CreatePopupMenu();
        for (i, name) in WEATHER.iter().enumerate() {
            let mark = if i == weather_choice() { MF_CHECKED } else { 0 };
            AppendMenuW(weather, MF_STRING | mark, MENU_WEATHER + i, *name);
        }
        // The menu cleans up the smaller ones inside it.
        AppendMenuW(menu, MF_POPUP, weather as usize, w!("Weather"));
        let sound = CreatePopupMenu();
        for (i, name) in SOUND.iter().enumerate() {
            let mark = if i == sound_choice() { MF_CHECKED } else { 0 };
            AppendMenuW(sound, MF_STRING | mark, MENU_SOUND + i, *name);
        }
        AppendMenuW(menu, MF_POPUP, sound as usize, w!("Sound"));
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(menu, MF_STRING, MENU_SETTINGS, w!("Settings"));
        AppendMenuW(menu, MF_STRING, MENU_PAUSE, pause);
        let autostart = crate::autostart::is_on();
        let mark = if autostart { MF_CHECKED } else { 0 };
        let name = w!("Start with Windows");
        AppendMenuW(menu, MF_STRING | mark, MENU_AUTOSTART, name);
        let name = concat!(
            "Version ",
            env!("CARGO_PKG_VERSION"),
            ": look for a new one"
        );
        let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
        AppendMenuW(menu, MF_STRING, MENU_VERSION, name.as_ptr());
        AppendMenuW(menu, MF_STRING, MENU_QUIT, w!("Close Glade"));
        let mut at = POINT { x: 0, y: 0 };
        GetCursorPos(&mut at);
        // Without this the menu would stay open when clicking elsewhere.
        SetForegroundWindow(window);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
        match TrackPopupMenu(menu, flags, at.x, at.y, 0, window, null()) as usize {
            MENU_PAUSE => {
                PAUSED.fetch_xor(true, Ordering::Relaxed);
            }
            MENU_SETTINGS => SETTINGS_ASKED.store(true, Ordering::Relaxed),
            MENU_VERSION => {
                let open = SW_SHOWNORMAL;
                ShellExecuteW(window, w!("open"), NEW_VERSIONS, null(), null(), open);
            }
            MENU_AUTOSTART => {
                crate::autostart::set(!autostart);
            }
            MENU_QUIT => PostQuitMessage(0),
            id if (MENU_WEATHER..MENU_WEATHER + WEATHER.len()).contains(&id) => {
                WEATHER_CHOICE.store(id - MENU_WEATHER, Ordering::Relaxed);
            }
            id if (MENU_SOUND..MENU_SOUND + SOUND.len()).contains(&id) => {
                SOUND_CHOICE.store(id - MENU_SOUND, Ordering::Relaxed);
            }
            id if (MENU_TIMES..MENU_TIMES + TIMES.len()).contains(&id) => {
                TIME_CHOICE.store(id - MENU_TIMES, Ordering::Relaxed);
            }
            _ => {}
        }
        DestroyMenu(menu);
    }
}

unsafe extern "system" fn control_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            TRAY_MESSAGE if matches!(lp as u32, WM_RBUTTONUP | WM_LBUTTONUP) => show_menu(hwnd),
            WM_CLOSE => PostQuitMessage(0),
            // The taskbar restarted and forgot every tray icon.
            _ if msg == TASKBAR_CREATED.load(Ordering::Relaxed) && msg != 0 => add_tray_icon(hwnd),
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
        0
    }
}

unsafe extern "system" fn wallpaper_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_NCHITTEST => HTTRANSPARENT as LRESULT,
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

/// The window behind the desktop icons.
pub struct Wallpaper {
    window: HWND,
    screen: Screen,
}

impl Wallpaper {
    pub fn new(screen: Screen) -> Option<Self> {
        unsafe {
            let parent = layer_behind_icons()?;
            let mut origin = POINT {
                x: screen.x,
                y: screen.y,
            };
            ScreenToClient(parent, &mut origin);
            let window = CreateWindowExW(
                WS_EX_NOACTIVATE | WS_EX_NOPARENTNOTIFY,
                WALLPAPER_CLASS,
                w!("Glade wallpaper"),
                WS_CHILD | WS_VISIBLE,
                origin.x,
                origin.y,
                screen.w,
                screen.h,
                parent,
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            );
            if window.is_null() {
                return None;
            }
            // When the icons share our parent, stay below them.
            let icons = FindWindowExW(parent, null_mut(), w!("SHELLDLL_DefView"), null());
            if !icons.is_null() {
                let keep = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
                SetWindowPos(window, icons, 0, 0, 0, 0, keep);
            }
            Some(Self { window, screen })
        }
    }

    /// False after the desktop itself restarted or the screen changed.
    pub fn still_fits(&self) -> bool {
        unsafe { IsWindow(self.window) != 0 && main_screen() == Some(self.screen) }
    }

    /// Shows a picture of `w` by `h` colours, each one `scale` screen pixels big.
    pub fn show(&self, colours: &[u32], w: i32, h: i32, scale: i32) {
        assert_eq!(colours.len(), (w * h) as usize);
        unsafe {
            let dc = GetDC(self.window);
            if dc.is_null() {
                return;
            }
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = w;
            info.bmiHeader.biHeight = -h;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            SetStretchBltMode(dc, COLORONCOLOR);
            StretchDIBits(
                dc,
                0,
                0,
                w * scale,
                h * scale,
                0,
                0,
                w,
                h,
                colours.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
            ReleaseDC(self.window, dc);
            ValidateRect(self.window, null());
        }
    }

    /// Where the mouse is on this screen, if it is over the bare desktop.
    pub fn mouse(&self) -> Option<(i32, i32)> {
        unsafe {
            let mut at = POINT { x: 0, y: 0 };
            if GetCursorPos(&mut at) == 0 {
                return None;
            }
            let under = GetAncestor(WindowFromPoint(at), GA_ROOT);
            let (x, y) = (at.x - self.screen.x, at.y - self.screen.y);
            let inside = x >= 0 && y >= 0 && x < self.screen.w && y < self.screen.h;
            (inside && is_desktop(under)).then_some((x, y))
        }
    }

    /// True when no window lies over this part of the picture.
    pub fn is_free(&self, (x, y, w, h): (i32, i32, i32, i32)) -> bool {
        let part = |k: i32| [0, 1, 2].map(move |i| (k * i / 2).min(k - 1));
        part(w).iter().all(|dx| {
            part(h).iter().all(|dy| unsafe {
                let at = POINT {
                    x: self.screen.x + x + dx,
                    y: self.screen.y + y + dy,
                };
                is_desktop(GetAncestor(WindowFromPoint(at), GA_ROOT))
            })
        })
    }

    /// True when a window or a full-screen program hides the whole desktop.
    pub fn is_hidden(&self) -> bool {
        let mut search = Search {
            screen: self.screen,
            found: false,
        };
        unsafe {
            EnumWindows(Some(check_cover), &mut search as *mut Search as LPARAM);
        }
        search.found
    }
}

impl Drop for Wallpaper {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.window);
            // Ask Windows to paint the user's own picture again. This passes
            // back the picture already in use, and saves nothing.
            let mut path = [0u16; 1024];
            let len = path.len() as u32;
            if SystemParametersInfoW(SPI_GETDESKWALLPAPER, len, path.as_mut_ptr().cast(), 0) != 0 {
                SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, path.as_mut_ptr().cast(), 0);
            }
        }
    }
}

struct Search {
    screen: Screen,
    found: bool,
}

unsafe extern "system" fn check_cover(hwnd: HWND, lp: LPARAM) -> BOOL {
    unsafe {
        let search = &mut *(lp as *mut Search);
        if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 || is_desktop(hwnd) {
            return 1;
        }
        // Overlays that let clicks through are usually see-through too.
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        if style & (WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) != 0 {
            return 1;
        }
        let mut cloaked = 0u32;
        let out = (&mut cloaked as *mut u32).cast();
        DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED as _, out, 4);
        let mut r: RECT = zeroed();
        if cloaked != 0 || GetWindowRect(hwnd, &mut r) == 0 {
            return 1;
        }
        let s = search.screen;
        let covers = r.left <= s.x
            && r.top <= s.y
            && r.right >= s.x + s.w
            && r.bottom >= s.y + s.h - s.covered;
        if covers {
            search.found = true;
            return 0;
        }
        1
    }
}

unsafe fn is_desktop(hwnd: HWND) -> bool {
    let mut name = [0u16; 32];
    let len = unsafe { GetClassNameW(hwnd, name.as_mut_ptr(), name.len() as i32) };
    let name = String::from_utf16_lossy(&name[..len.max(0) as usize]);
    name == "Progman" || name == "WorkerW"
}

/// Finds the layer that Windows paints the desktop picture on.
unsafe fn layer_behind_icons() -> Option<HWND> {
    unsafe {
        let progman = FindWindowW(w!("Progman"), null());
        if progman.is_null() {
            return None;
        }
        // This message makes the desktop split the picture from the icons.
        let mut result = 0;
        SendMessageTimeoutW(progman, 0x052C, 0xD, 1, SMTO_NORMAL, 1000, &mut result);

        let mut layer: HWND = null_mut();
        EnumWindows(Some(find_layer), &mut layer as *mut HWND as LPARAM);
        if layer.is_null() {
            // Newer Windows 11 keeps the layer inside the main desktop window.
            layer = FindWindowExW(progman, null_mut(), w!("WorkerW"), null());
        }
        Some(if layer.is_null() { progman } else { layer })
    }
}

/// The picture layer is the window right behind the one holding the icons.
unsafe extern "system" fn find_layer(hwnd: HWND, lp: LPARAM) -> BOOL {
    unsafe {
        let icons = FindWindowExW(hwnd, null_mut(), w!("SHELLDLL_DefView"), null());
        if icons.is_null() {
            return 1;
        }
        *(lp as *mut HWND) = FindWindowExW(null_mut(), hwnd, w!("WorkerW"), null());
        0
    }
}

/// Handles waiting messages, then sleeps until `ms` passed or a new one came.
/// Returns false when it is time to close.
pub fn wait(ms: u32) -> bool {
    unsafe {
        let mut msg: MSG = zeroed();
        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
            if msg.message == WM_QUIT {
                return false;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        // Normal waiting is only exact to about 16 milliseconds.
        static TIMER: AtomicUsize = AtomicUsize::new(0);
        if TIMER.load(Ordering::Relaxed) == 0 {
            let exact = CREATE_WAITABLE_TIMER_HIGH_RESOLUTION;
            let made = CreateWaitableTimerExW(null(), null(), exact, TIMER_ALL_ACCESS);
            TIMER.store(made as usize, Ordering::Relaxed);
        }
        let timer = TIMER.load(Ordering::Relaxed) as HANDLE;
        let due = -i64::from(ms) * 10_000;
        if !timer.is_null() && SetWaitableTimer(timer, &due, 0, None, null(), 0) != 0 {
            MsgWaitForMultipleObjects(1, &timer, 0, ms + 50, QS_ALLINPUT);
        } else {
            MsgWaitForMultipleObjects(0, null(), 0, ms, QS_ALLINPUT);
        }
        true
    }
}

/// What the player did with the left mouse button on the bare desktop.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Press {
    Click(i32, i32),
    /// Held still for a moment.
    Hold(i32, i32),
    /// Let go after holding.
    LetGo(i32, i32),
}

/// Notices clicks and holding. Dragging does not count, and neither does
/// anything that starts on an icon.
pub struct Button {
    /// Milliseconds until holding counts.
    pub hold: u128,
    pressed: Option<(std::time::Instant, (i32, i32))>,
    holding: bool,
    /// The mouse was already over the desktop at the last look.
    over: bool,
}

impl Button {
    pub fn new(hold: u128) -> Self {
        Self {
            hold,
            pressed: None,
            holding: false,
            over: false,
        }
    }

    /// `mouse` is the place over the bare desktop, if it is there.
    pub fn look(&mut self, mouse: Option<(i32, i32)>) -> Option<Press> {
        let state = unsafe {
            let swapped = GetSystemMetrics(SM_SWAPBUTTON) != 0;
            GetAsyncKeyState(i32::from(if swapped { VK_RBUTTON } else { VK_LBUTTON }))
        };
        self.next(state < 0, state & 1 != 0, mouse, is_on_icon)
    }

    /// `between` tells that it was pressed since the last look.
    fn next(
        &mut self,
        down: bool,
        between: bool,
        mouse: Option<(i32, i32)>,
        on_icon: impl Fn() -> bool,
    ) -> Option<Press> {
        let Some(at) = mouse else {
            *self = Self::new(self.hold);
            return None;
        };
        let was_over = std::mem::replace(&mut self.over, true);
        if self.holding {
            if down {
                return None;
            }
            *self = Self::new(self.hold);
            return Some(Press::LetGo(at.0, at.1));
        }
        let Some((since, from)) = self.pressed else {
            if down && between {
                if !on_icon() {
                    self.pressed = Some((std::time::Instant::now(), at));
                }
            } else if between && was_over && !on_icon() {
                // Pressed and let go between two looks.
                return Some(Press::Click(at.0, at.1));
            }
            return None;
        };
        let still = (at.0 - from.0).abs() < 8 && (at.1 - from.1).abs() < 8;
        let long = since.elapsed().as_millis();
        if !down {
            self.pressed = None;
            return (still && long < self.hold).then_some(Press::Click(at.0, at.1));
        }
        if !still {
            // A drag. Wait for the next press.
            self.pressed = None;
        } else if long >= self.hold {
            self.pressed = None;
            self.holding = true;
            end_desktop_press();
            return Some(Press::Hold(at.0, at.1));
        }
        None
    }
}

/// Knows when a click is the second half of a double-click.
#[derive(Default)]
pub struct DoubleClick {
    last: Option<(std::time::Instant, (i32, i32))>,
}

impl DoubleClick {
    pub fn is_second(&mut self, x: i32, y: i32) -> bool {
        let limit = unsafe { GetDoubleClickTime() };
        let second = self.last.take().is_some_and(|(since, (ax, ay))| {
            let near = (x - ax).abs() < 12 && (y - ay).abs() < 12;
            near && since.elapsed().as_millis() <= u128::from(limit)
        });
        if !second {
            self.last = Some((std::time::Instant::now(), (x, y)));
        }
        second
    }

    pub fn forget(&mut self) {
        self.last = None;
    }
}

/// Whether the desktop icons can be seen, if there is a desktop.
pub fn icons_shown() -> Option<bool> {
    unsafe { icon_list().map(|list| IsWindowVisible(list) != 0) }
}

/// Shows or hides the icons the way the desktop menu does it, so that "Show
/// desktop icons" there stays right.
pub fn show_icons(show: bool) {
    const SWITCH_ICONS: usize = 0x7402;
    if icons_shown() != Some(!show) {
        return;
    }
    unsafe {
        let Some(list) = icon_list() else { return };
        let mut result = 0;
        SendMessageTimeoutW(
            GetParent(list),
            WM_COMMAND,
            SWITCH_ICONS,
            0,
            SMTO_ABORTIFHUNG,
            1000,
            &mut result,
        );
    }
}

/// The list that holds the desktop icons.
unsafe fn icon_list() -> Option<HWND> {
    unsafe extern "system" fn find(hwnd: HWND, lp: LPARAM) -> BOOL {
        unsafe {
            let view = FindWindowExW(hwnd, null_mut(), w!("SHELLDLL_DefView"), null());
            if view.is_null() {
                return 1;
            }
            *(lp as *mut HWND) = FindWindowExW(view, null_mut(), w!("SysListView32"), null());
            0
        }
    }
    let mut list: HWND = null_mut();
    unsafe { EnumWindows(Some(find), &mut list as *mut HWND as LPARAM) };
    (!list.is_null()).then_some(list)
}

/// True when the mouse is on a desktop icon. This asks the same part of
/// Windows that screen readers use, because it does not depend on which icons
/// were selected before.
fn is_on_icon() -> bool {
    unsafe {
        let mut at = POINT { x: 0, y: 0 };
        GetCursorPos(&mut at);
        // The list stays there when the user hides the icons.
        icon_list().is_some_and(|list| IsWindowVisible(list) != 0 && icon_at(list, at) != 0)
    }
}

/// The number of the icon at this place on the screen, or 0.
unsafe fn icon_at(list: HWND, at: POINT) -> usize {
    const IACCESSIBLE: GUID = GUID::from_u128(0x618736e0_3c3d_11cf_810c_00aa00389b71);
    /// Places in the function table of `IAccessible`.
    const RELEASE: usize = 2;
    const HIT_TEST: usize = 24;
    const NUMBER: u16 = 3;
    const OBJECT: u16 = 9;
    #[repr(C)]
    struct Variant {
        kind: u16,
        unused: [u16; 3],
        value: [usize; 2],
    }
    type Object = *mut *const [*const c_void; 28];
    type Release = unsafe extern "system" fn(Object) -> u32;
    type HitTest = unsafe extern "system" fn(Object, i32, i32, *mut Variant) -> i32;
    unsafe {
        let mut object: *mut c_void = null_mut();
        let client = OBJID_CLIENT as u32;
        if AccessibleObjectFromWindow(list, client, &IACCESSIBLE, &mut object) < 0
            || object.is_null()
        {
            return 0;
        }
        let object = object as Object;
        let mut hit: Variant = zeroed();
        let hit_test: HitTest = std::mem::transmute((&**object)[HIT_TEST]);
        let answer = hit_test(object, at.x, at.y, &mut hit);
        let release: Release = std::mem::transmute((&**object)[RELEASE]);
        release(object);
        match hit.kind {
            NUMBER if answer == 0 => hit.value[0] as u32 as usize,
            OBJECT if answer == 0 && hit.value[0] != 0 => {
                let child = hit.value[0] as Object;
                let release: Release = std::mem::transmute((&**child)[RELEASE]);
                release(child);
                1
            }
            _ => 0,
        }
    }
}

/// Tells the desktop that the button is up, so that it does not draw its blue
/// selection frame while the wheel is open.
fn end_desktop_press() {
    unsafe {
        let Some(list) = icon_list() else { return };
        let mut at = POINT { x: 0, y: 0 };
        GetCursorPos(&mut at);
        ScreenToClient(list, &mut at);
        let place = ((at.y & 0xFFFF) << 16 | (at.x & 0xFFFF)) as LPARAM;
        PostMessageW(list, WM_LBUTTONUP, 0, place);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    const AT: Option<(i32, i32)> = Some((500, 400));

    fn press(long: u64, to: (i32, i32), icon: bool) -> (Option<Press>, Option<Press>) {
        let mut b = Button::new(400);
        assert_eq!(b.next(true, true, AT, || icon), None);
        std::thread::sleep(Duration::from_millis(long));
        let during = b.next(true, false, Some(to), || icon);
        (during, b.next(false, false, Some(to), || icon))
    }

    #[test]
    fn short_presses_are_clicks_but_not_on_icons_or_when_dragging() {
        assert_eq!(press(5, (502, 400), false).1, Some(Press::Click(502, 400)));
        assert_eq!(press(5, (502, 400), true), (None, None));
        assert_eq!(press(5, (590, 400), false), (None, None));
        // So quick that the button is already up.
        let mut b = Button::new(400);
        // The first one closed a window that was in front.
        assert_eq!(b.next(false, true, AT, || false), None);
        let quick = b.next(false, true, AT, || false);
        assert_eq!(quick, Some(Press::Click(500, 400)));
    }

    /// Needs a real desktop: `cargo test desktop_icons -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn desktop_icons_are_found() {
        use_real_pixels();
        let list = unsafe { icon_list() }.expect("no desktop");
        let mut slowest = 0;
        for y in (40..1040).step_by(100) {
            for x in (40..1900).step_by(115) {
                let start = std::time::Instant::now();
                let icon = unsafe { icon_at(list, POINT { x, y }) };
                slowest = slowest.max(start.elapsed().as_micros());
                print!("{icon:4}");
            }
            println!();
        }
        println!("slowest answer: {slowest} microseconds");
    }

    #[test]
    fn two_quick_clicks_in_one_place_are_a_double_click() {
        let mut d = DoubleClick::default();
        assert!(!d.is_second(100, 100));
        assert!(d.is_second(103, 99));
        // A third click starts again.
        assert!(!d.is_second(103, 99));
        assert!(!d.is_second(300, 99));
        d.forget();
        assert!(!d.is_second(300, 99));
        let wait = unsafe { GetDoubleClickTime() } + 60;
        std::thread::sleep(Duration::from_millis(wait.into()));
        assert!(!d.is_second(300, 99));
    }

    /// Needs a real desktop, and blinks its icons once.
    #[test]
    #[ignore]
    fn icons_hide_and_come_back() {
        let before = icons_shown().expect("no desktop");
        show_icons(!before);
        let changed = icons_shown();
        show_icons(before);
        assert_eq!((changed, icons_shown()), (Some(!before), Some(before)));
    }

    #[test]
    fn holding_an_icon_opens_nothing() {
        assert_eq!(press(420, (500, 400), true), (None, None));
    }
}
