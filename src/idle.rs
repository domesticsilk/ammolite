//! Seconds since the last OS keyboard or mouse input, best effort.
//!
//! Linux loads Xlib and the XScreenSaver extension at runtime so no X11
//! development package is needed to build. Windows reads `GetLastInputInfo`.
//! Other targets and tests report `None`, which turns idle pause into a no-op.

#[cfg(test)]
pub fn seconds_since_input() -> Option<u64> {
    None
}

#[cfg(all(not(test), target_os = "linux"))]
pub fn seconds_since_input() -> Option<u64> {
    linux::seconds_since_input()
}

#[cfg(all(not(test), target_os = "windows"))]
pub fn seconds_since_input() -> Option<u64> {
    windows::seconds_since_input()
}

#[cfg(all(not(test), not(any(target_os = "linux", target_os = "windows"))))]
pub fn seconds_since_input() -> Option<u64> {
    None
}

#[cfg(all(not(test), target_os = "linux"))]
mod linux {
    use std::ffi::{c_char, c_int, c_ulong, c_void};
    use std::sync::OnceLock;

    #[repr(C)]
    struct Display {
        _private: [u8; 0],
    }

    #[repr(C)]
    struct XScreenSaverInfo {
        window: c_ulong,
        state: c_int,
        kind: c_int,
        til_or_since: c_ulong,
        idle: c_ulong,
        event_mask: c_ulong,
    }

    type XOpenDisplayFn = unsafe extern "C" fn(*const c_char) -> *mut Display;
    type XDefaultScreenFn = unsafe extern "C" fn(*mut Display) -> c_int;
    type XRootWindowFn = unsafe extern "C" fn(*mut Display, c_int) -> c_ulong;
    type XCloseDisplayFn = unsafe extern "C" fn(*mut Display) -> c_int;
    type XScreenSaverAllocInfoFn = unsafe extern "C" fn() -> *mut XScreenSaverInfo;
    type XScreenSaverQueryInfoFn =
        unsafe extern "C" fn(*mut Display, c_ulong, *mut XScreenSaverInfo) -> c_int;

    struct X11 {
        _handles: (*mut c_void, *mut c_void),
        open_display: XOpenDisplayFn,
        default_screen: XDefaultScreenFn,
        root_window: XRootWindowFn,
        close_display: XCloseDisplayFn,
        alloc_info: XScreenSaverAllocInfoFn,
        query_info: XScreenSaverQueryInfoFn,
    }

    // The handles are only read and the Xlib calls are used per call on a
    // display opened and closed inside that call.
    unsafe impl Send for X11 {}
    unsafe impl Sync for X11 {}

    static LIBS: OnceLock<Option<X11>> = OnceLock::new();

    unsafe fn symbol<T: Copy>(handle: *mut c_void, name: &[u8]) -> Option<T> {
        debug_assert_eq!(std::mem::size_of::<T>(), std::mem::size_of::<*mut c_void>());
        let pointer = libc::dlsym(handle, name.as_ptr().cast());
        if pointer.is_null() {
            return None;
        }
        Some(std::mem::transmute_copy::<*mut c_void, T>(&pointer))
    }

    unsafe fn load_once() -> Option<X11> {
        let x11 = libc::dlopen(c"libX11.so.6".as_ptr(), libc::RTLD_LAZY);
        if x11.is_null() {
            return None;
        }
        let xss = libc::dlopen(c"libXss.so.1".as_ptr(), libc::RTLD_LAZY);
        if xss.is_null() {
            libc::dlclose(x11);
            return None;
        }
        let libs = (|| {
            Some(X11 {
                _handles: (x11, xss),
                open_display: symbol(x11, c"XOpenDisplay".to_bytes_with_nul())?,
                default_screen: symbol(x11, c"XDefaultScreen".to_bytes_with_nul())?,
                root_window: symbol(x11, c"XRootWindow".to_bytes_with_nul())?,
                close_display: symbol(x11, c"XCloseDisplay".to_bytes_with_nul())?,
                alloc_info: symbol(xss, c"XScreenSaverAllocInfo".to_bytes_with_nul())?,
                query_info: symbol(xss, c"XScreenSaverQueryInfo".to_bytes_with_nul())?,
            })
        })();
        if libs.is_none() {
            libc::dlclose(xss);
            libc::dlclose(x11);
        }
        libs
    }

    pub fn seconds_since_input() -> Option<u64> {
        std::env::var_os("DISPLAY")?;
        let libs = LIBS.get_or_init(|| unsafe { load_once() }).as_ref()?;
        unsafe {
            let display = (libs.open_display)(std::ptr::null());
            if display.is_null() {
                return None;
            }
            let screen = (libs.default_screen)(display);
            let root = (libs.root_window)(display, screen);
            let info = (libs.alloc_info)();
            let seconds = if info.is_null() {
                None
            } else {
                let answered = (libs.query_info)(display, root, info) != 0;
                let seconds = answered.then(|| (*info).idle / 1000);
                libc::free(info.cast());
                seconds
            };
            (libs.close_display)(display);
            seconds
        }
    }
}

#[cfg(all(not(test), target_os = "windows"))]
mod windows {
    use std::mem::size_of;

    #[repr(C)]
    struct LastInputInfo {
        cb_size: u32,
        dw_time: u32,
    }

    #[link(name = "user32")]
    extern "system" {
        fn GetLastInputInfo(info: *mut LastInputInfo) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetTickCount() -> u32;
    }

    pub fn seconds_since_input() -> Option<u64> {
        let mut info = LastInputInfo {
            cb_size: size_of::<LastInputInfo>() as u32,
            dw_time: 0,
        };
        unsafe {
            if GetLastInputInfo(&mut info) == 0 {
                return None;
            }
            let elapsed = GetTickCount().wrapping_sub(info.dw_time);
            Some((elapsed / 1000) as u64)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tests_and_unsupported_targets_report_none() {
        assert_eq!(seconds_since_input(), None);
    }
}
