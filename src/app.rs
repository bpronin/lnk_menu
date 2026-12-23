use crate::WM_APP_CREATE;
use crate::util::{enable_dark_mode_for_menus, init_common_controls};
use std::mem::zeroed;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetStockObject, HBRUSH, WHITE_BRUSH};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CS_HREDRAW, CS_VREDRAW, CreateWindowExW, DefWindowProcW, DispatchMessageW, GWLP_USERDATA,
    GetMessageW, GetWindowLongPtrW, IDC_ARROW, LoadCursorW, MSG, RegisterClassW, SendMessageW,
    SetWindowLongPtrW, TranslateMessage, WM_NCDESTROY, WNDCLASSW,
};
use windows::core::{HSTRING, PCWSTR};

pub trait WinApp {
    fn get_name(&self) -> String;
    fn handle_message(&mut self, h_wnd: HWND, msg: u32, l_param: LPARAM, w_param: WPARAM) -> bool;
}

pub fn run_app<T: WinApp>(app: T) {
    /* enable modern GUI features for Win32 app */
    init_common_controls();
    enable_dark_mode_for_menus();

    unsafe {
        let name = app.get_name();
        let window_name = HSTRING::from(&name);
        let class_name = HSTRING::from(format!("{}Class", &name));

        let hinstance = GetModuleHandleW(None).unwrap_or_default();

        let window_class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc::<T>),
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
