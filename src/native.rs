use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

static HWND: AtomicIsize = AtomicIsize::new(0);
static IN_TRAY: AtomicBool = AtomicBool::new(false);

pub fn set_hwnd(value: isize) {
    HWND.store(value, Ordering::SeqCst);
}

pub fn set_in_tray(value: bool) {
    IN_TRAY.store(value, Ordering::SeqCst);
}

pub fn is_in_tray() -> bool {
    IN_TRAY.load(Ordering::SeqCst)
}

#[cfg(windows)]
pub fn window_hidden() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible;
    let hwnd = HWND.load(Ordering::SeqCst);
    hwnd != 0 && unsafe { IsWindowVisible(hwnd as _) } == 0
}

#[cfg(not(windows))]
pub fn window_hidden() -> bool {
    false
}

pub fn should_exit_directly() -> bool {
    is_in_tray() || window_hidden()
}

#[cfg(windows)]
pub fn show_window() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindowVisible, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW};
    let hwnd = HWND.load(Ordering::SeqCst);
    if hwnd == 0 {
        return;
    }
    unsafe {
        if IsWindowVisible(hwnd as _) == 0 {
            ShowWindow(hwnd as _, SW_SHOW);
        }
        if IsIconic(hwnd as _) != 0 {
            ShowWindow(hwnd as _, SW_RESTORE);
        }
        SetForegroundWindow(hwnd as _);
    }
}

#[cfg(not(windows))]
pub fn show_window() {}
