use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::Controls::{ICC_WIN95_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyWindow, SW_HIDE, SW_SHOW, SendMessageW, ShowWindow,
};
use windows::core::{PCSTR, w};

pub(crate) fn send_message(
    window: HWND,
    message: u32,
    w_param: Option<usize>,
    l_param: Option<isize>,
) {
    unsafe { SendMessageW(window, message, w_param.map(WPARAM), l_param.map(LPARAM)) };
}

pub(crate) fn is_light_theme() -> bool {
    let mut data: u32 = 0;
    let mut size: u32 = size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut data as *mut _ as *mut _),
            Some(&mut size),
        )
    };
    status.is_ok() && data == 1
}

pub(crate) fn init_common_controls() {
    let icc = INITCOMMONCONTROLSEX {
        dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_WIN95_CLASSES,
    };

    unsafe { InitCommonControlsEx(&icc).unwrap() }
}

pub(crate) fn enable_dark_mode_for_menus() {
    unsafe {
        if let Ok(ux_theme) = LoadLibraryW(w!("uxtheme.dll")) {
            /* 135 = SetPreferredAppMode(AllowDark = 1) */
            if let Some(proc) = GetProcAddress(ux_theme, PCSTR(135 as *const u8)) {
                let function: extern "system" fn(i32) -> i32 = std::mem::transmute(proc);
                function(1);
            }

            /* 136 = FlushMenuThemes() */
            if let Some(proc) = GetProcAddress(ux_theme, PCSTR(136 as *const u8)) {
                let function: extern "system" fn() = std::mem::transmute(proc);
                function();
            }
        }
    }
}

pub(crate) fn show_window(window: HWND) {
    let _ = unsafe { ShowWindow(window, SW_SHOW) };
}

pub(crate) fn hide_window(window: HWND) {
    let _ = unsafe { ShowWindow(window, SW_HIDE) };
}

pub(crate) fn destroy_window(window: HWND) {
    unsafe { DestroyWindow(window) }.unwrap();
}