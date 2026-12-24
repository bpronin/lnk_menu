use std::mem::zeroed;
use std::path::Path;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetStockObject, HBITMAP, HBRUSH, WHITE_BRUSH};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::Controls::{ICC_WIN95_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    Shell_NotifyIconW, ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CS_HREDRAW, CS_VREDRAW, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
    DispatchMessageW, GWLP_USERDATA, GetCursorPos, GetMessageW, GetWindowLongPtrW, HICON, HMENU,
    IDC_ARROW, LoadCursorW, MENUINFO, MENUITEMINFOW, MF_POPUP, MF_SEPARATOR, MF_STRING,
    MFS_DISABLED, MFS_ENABLED, MIIM_BITMAP, MIIM_STATE, MIM_STYLE, MNS_CHECKORBMP, MSG,
    PostQuitMessage, RegisterClassW, SW_SHOWNORMAL, SendMessageW, SetForegroundWindow, SetMenuInfo,
    SetMenuItemInfoW, SetWindowLongPtrW, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD,
    TrackPopupMenuEx, TranslateMessage, WM_APP, WM_NCDESTROY, WM_SETTINGCHANGE, WNDCLASSW,
};
use windows::core::{Free, HSTRING, PCSTR, PCWSTR, w};

pub const WM_APP_CREATE: u32 = WM_APP + 1;
pub const WM_TRAY_ICON: u32 = WM_APP + 2;

const ID_TRAY_ICON: u32 = 1001;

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

/* Application */

pub trait WinMsgHandler {
    fn handle_message(&mut self, h_wnd: HWND, msg: u32, l_param: LPARAM, w_param: WPARAM) -> bool;
}

pub fn run_main<H: WinMsgHandler>(name: &str, handler: H) {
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

/* Menu */

pub fn create_menu() -> HMENU {
    unsafe {
        let handle = CreatePopupMenu().unwrap();

        /* Убираем лишний отступ под чекбоксы в меню, оставляя место только под иконки */
        let mut mi: MENUINFO = zeroed();

        mi.cbSize = size_of::<MENUINFO>() as u32;
        mi.fMask = MIM_STYLE;
        mi.dwStyle = MNS_CHECKORBMP;

        SetMenuInfo(handle, &mi).unwrap();

        handle
    }
}

pub fn destroy_menu(mut menu: HMENU) {
    unsafe { menu.free() }
}

pub fn show_menu(menu: HMENU, window: HWND) -> u32 {
    unsafe {
        let mut pt: POINT = zeroed();
        GetCursorPos(&mut pt).unwrap();

        /* Обязательно выводим окно на передний план, иначе меню не закроется при клике мимо */
        SetForegroundWindow(window).unwrap();

        TrackPopupMenuEx(
            menu,
            (TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD).0,
            pt.x,
            pt.y,
            window,
            None,
        )
        .0 as u32
    }
}

pub fn add_menu_item(menu: HMENU, item_id: u32, title: &str, is_menu: bool) {
    unsafe {
        AppendMenuW(
            menu,
            if is_menu { MF_POPUP } else { MF_STRING },
            item_id as usize,
            &HSTRING::from(title),
        )
    }
    .unwrap();
}

pub fn add_menu_separator(menu: HMENU) {
    unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null()) }.unwrap();
}

pub fn set_menu_item_icon(menu: HMENU, item_id: u32, bitmap: HBITMAP) {
    let mut mii: MENUITEMINFOW = unsafe { zeroed() };

    mii.cbSize = size_of::<MENUITEMINFOW>() as u32;
    mii.fMask = MIIM_BITMAP;
    mii.hbmpItem = bitmap;

    unsafe { SetMenuItemInfoW(menu, item_id, false, &mii) }.unwrap()
}

pub fn set_menu_item_enabled(menu: HMENU, item_id: u32, enabled: bool) {
    let mut mii: MENUITEMINFOW = unsafe { zeroed() };

    mii.cbSize = size_of::<MENUITEMINFOW>() as u32;
    mii.fMask = MIIM_STATE;
    mii.fState = if enabled { MFS_ENABLED } else { MFS_DISABLED };

    unsafe { SetMenuItemInfoW(menu, item_id, false, &mii) }.unwrap()
}

/* Tray */

pub(crate) fn create_tray_icon(window: HWND, icon: HICON, tip: &str) {
    let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };

    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = window;
    nid.uID = ID_TRAY_ICON;
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = WM_TRAY_ICON;
    nid.hIcon = icon;

    let t_text = HSTRING::from(tip);
    let t_len = t_text.len().min(nid.szTip.len());
    nid.szTip[..t_len].copy_from_slice(&t_text[..t_len]);

    unsafe { Shell_NotifyIconW(NIM_ADD, &nid) }.unwrap();
}

pub(crate) fn replace_tray_icon(window: HWND, mut old_icon: HICON, new_icon: HICON) {
    let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };

    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = window;
    nid.uID = ID_TRAY_ICON;
    nid.uFlags = NIF_ICON;
    nid.hIcon = new_icon;

    unsafe {
        Shell_NotifyIconW(NIM_MODIFY, &nid).unwrap();
        old_icon.free();
    }
}

pub(crate) fn destroy_tray_icon(window: HWND, mut icon: HICON) {
    let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };

    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = window;
    nid.uID = ID_TRAY_ICON;

    unsafe {
        Shell_NotifyIconW(NIM_DELETE, &nid).unwrap();
        icon.free()
    }
}

/* Shell */

pub(crate) fn shell_execute(window: HWND, command: &str, file: impl AsRef<Path>) {
    unsafe {
        ShellExecuteW(
            Some(window),
            &HSTRING::from(command),
            &HSTRING::from(file.as_ref()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}
