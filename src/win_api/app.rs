use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GWLP_USERDATA, GetMessageW, MSG, SendMessageW, SetWindowLongPtrW,
    TranslateMessage, WM_APP,
};

pub const WM_APP_START: u32 = WM_APP + 1;

pub fn run_app<T>(main_window: HWND, app_state: T) {
    unsafe {
        SetWindowLongPtrW(
            main_window,
            GWLP_USERDATA,
            Box::into_raw(Box::new(app_state)) as isize,
        );

        SendMessageW(main_window, WM_APP_START, None, None);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
