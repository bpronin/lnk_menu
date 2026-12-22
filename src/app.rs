use crate::util::enable_modern_render;
use std::mem::zeroed;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, GetWindowLongPtrW, RegisterClassW, SendMessageW, SetWindowLongPtrW, TranslateMessage, GWLP_USERDATA, MSG, WM_NCDESTROY, WNDCLASSW};
use windows::core::PCWSTR;
use crate::WM_APP_CREATE;

pub trait WinApp {
    fn handle_message(&mut self, h_wnd: HWND, msg: u32, l_param: LPARAM, w_param: WPARAM) -> bool;
}

pub fn run_app<T: WinApp>(
    app: T,
    class_name: PCWSTR,
    main_window_name: PCWSTR,
) {
    enable_modern_render();
    unsafe {
        let hinstance = GetModuleHandleW(None).unwrap_or_default();

        let wnd_class = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc::<T>),
            hInstance: hinstance.into(),
            lpszClassName: class_name,
            ..zeroed()
        };
        RegisterClassW(&wnd_class);

        let window = CreateWindowExW(
            Default::default(),
            class_name,
            main_window_name,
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

        SetWindowLongPtrW(window, GWLP_USERDATA, Box::into_raw(Box::new(app)) as isize);
        SendMessageW(window, WM_APP_CREATE, None, None);
        
        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

extern "system" fn wnd_proc<T: WinApp>(
    window: HWND,
    msg: u32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    unsafe {
        let app_ptr = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut T;
        if !app_ptr.is_null() {
            let app = &mut *app_ptr;
            let handled = app.handle_message(window, msg, l_param, w_param);

            if msg == WM_NCDESTROY {
                SetWindowLongPtrW(window, GWLP_USERDATA, 0);
                drop(Box::from_raw(app_ptr));
            }

            if handled {
                return LRESULT(0);
            }
        }

        DefWindowProcW(window, msg, w_param, l_param)
    }
}
