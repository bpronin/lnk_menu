use std::mem::zeroed;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetStockObject, HBRUSH, WHITE_BRUSH};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::Controls::{ICC_WIN95_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx};
use windows::Win32::UI::WindowsAndMessaging::{CS_HREDRAW, CS_VREDRAW, CreateWindowExW, DefWindowProcW, DispatchMessageW, GWLP_USERDATA, GetMessageW, GetWindowLongPtrW, IDC_ARROW, LoadCursorW, MSG, PostQuitMessage, RegisterClassW, SendMessageW, SetWindowLongPtrW, TranslateMessage, WM_APP, WM_NCDESTROY, WM_SETTINGCHANGE, WNDCLASSW};
use windows::core::{HSTRING, PCSTR, PCWSTR, w};

pub(crate) const WM_APP_CREATE: u32 = WM_APP + 1;
pub(crate) const WM_APP_TRAY_ICON: u32 = WM_APP + 2;
pub(crate) const WM_APP_EDIT_SETTINGS: u32 = WM_APP + 3;

pub(crate) trait WinMsgHandler {
    fn handle_message(&mut self, h_wnd: HWND, msg: u32, l_param: LPARAM, w_param: WPARAM) -> bool;
}

pub(crate) fn run_app<H: WinMsgHandler>(name: &str, handler: H) {
    
    /* enable modern GUI features for Win32 app */
    init_common_controls();
    enable_dark_mode_for_menus();

    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).unwrap();

        let window_name = HSTRING::from(name);
        let class_name = HSTRING::from(format!("{}Class", name));

        let hinstance = GetModuleHandleW(None).unwrap_or_default();

        let window_class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc::<H>),
            hInstance: hinstance.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: HBRUSH(GetStockObject(WHITE_BRUSH).0),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };

        RegisterClassW(&window_class);

        let window = CreateWindowExW(
            Default::default(),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(window_name.as_ptr()),
            Default::default(),
            0,
            0,
            0,
            0,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
        .unwrap();

        /* Attach handler as user data */
        SetWindowLongPtrW(
            window,
            GWLP_USERDATA,
            Box::into_raw(Box::new(handler)) as isize,
        );
        
        SendMessageW(window, WM_APP_CREATE, None, None);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        CoUninitialize()
    }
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

pub(crate) fn send_message(
    window: HWND,
    message: u32,
    w_param: Option<WPARAM>,
    l_param: Option<LPARAM>,
) {
    unsafe { SendMessageW(window, message, w_param, l_param) };
}

pub(crate) fn post_quit_message() {
    unsafe { PostQuitMessage(0) };
}

extern "system" fn wnd_proc<T: WinMsgHandler>(
    window: HWND,
    msg: u32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    unsafe {
        let handler_ptr = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut T;
        if !handler_ptr.is_null() {
            let handler = &mut *handler_ptr;
            let handled = handler.handle_message(window, msg, l_param, w_param);

            if msg == WM_SETTINGCHANGE {
                enable_dark_mode_for_menus();
            } else if msg == WM_NCDESTROY {
                /* Release handler */
                SetWindowLongPtrW(window, GWLP_USERDATA, 0);
                drop(Box::from_raw(handler_ptr));
            }

            if handled {
                return LRESULT(0);
            }
        }

        DefWindowProcW(window, msg, w_param, l_param)
    }
}

fn init_common_controls() {
    let icc = INITCOMMONCONTROLSEX {
        dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_WIN95_CLASSES,
    };

    unsafe { InitCommonControlsEx(&icc).unwrap() }
}

fn enable_dark_mode_for_menus() {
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