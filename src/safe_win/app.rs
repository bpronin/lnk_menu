use crate::safe_win::window::get_module;
use windows::Win32::Foundation::{HMODULE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{COLOR_WINDOW, HBRUSH};
use windows::Win32::UI::WindowsAndMessaging::{
    CS_HREDRAW, CS_VREDRAW, DefWindowProcW, DispatchMessageW, GWLP_USERDATA, GetMessageW,
    GetWindowLongPtrW, MB_ICONWARNING, MB_OK, MSG, MessageBoxExW, PostQuitMessage, RegisterClassW,
    SendMessageW, SetWindowLongPtrW, TranslateMessage, WM_APP, WM_DESTROY, WM_NCDESTROY, WNDCLASSW,
};
use windows::core::{HSTRING, PCWSTR, w};

pub const WM_APP_START: u32 = WM_APP + 1;

pub trait Application {
    fn create_main_window(&self, hmodule: HMODULE, class: &str) -> HWND;
    fn handle_message(&mut self, window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> bool;
}

pub fn run_app<A: Application>(app: A, name: &str) {
    let module = get_module();
    let class = format!("{}Class", name);
    register_window_class::<A>(module, &class);
    let main_window = app.create_main_window(module, &class);

    unsafe {
        SetWindowLongPtrW(
            main_window,
            GWLP_USERDATA,
            Box::into_raw(Box::new(app)) as isize,
        );

        SendMessageW(main_window, WM_APP_START, None, None);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

fn register_window_class<A: Application>(module: HMODULE, name: &str) {
    unsafe {
        let h_name = HSTRING::from(name);
        let class = WNDCLASSW {
            hInstance: module.into(),
            lpszClassName: PCWSTR(h_name.as_ptr()),
            lpfnWndProc: Some(wnd_proc::<A>),
            style: CS_HREDRAW | CS_VREDRAW,
            hbrBackground: HBRUSH(COLOR_WINDOW.0 as _),
            ..Default::default()
        };

        RegisterClassW(&class);
    }
}

extern "system" fn wnd_proc<A: Application>(
    window: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
) -> LRESULT {
    unsafe {
        let app_ptr = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut A;
        if !app_ptr.is_null() {
            let app = &mut *app_ptr;

            let handled = app.handle_message(window, msg, wp, lp);

            match msg {
                WM_NCDESTROY => {
                    SetWindowLongPtrW(window, GWLP_USERDATA, 0);
                    drop(Box::from_raw(app_ptr));
                }
                WM_DESTROY => {
                    PostQuitMessage(0);
                }
                _ => {}
            }

            if handled {
                return LRESULT(0);
            }
        }
        DefWindowProcW(window, msg, wp, lp)
    }
}

pub fn show_warning(window: Option<HWND>, text: &str) {
    unsafe {
        MessageBoxExW(
            window,
            &HSTRING::from(text),
            w!("Waring"),
            MB_OK | MB_ICONWARNING,
            0,
        );
    }
}
