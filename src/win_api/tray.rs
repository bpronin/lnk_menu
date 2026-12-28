use crate::WM_APP_TRAY_ICON;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::HICON;
use windows::core::{Free, HSTRING};

pub fn create_tray_icon(window: HWND, id: usize, icon: HICON, tip: &str) {
    let mut nid = NOTIFYICONDATAW::default();

    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = window;
    nid.uID = id as u32;
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = WM_APP_TRAY_ICON;
    nid.hIcon = icon;

    let t_text = HSTRING::from(tip);
    let t_len = t_text.len().min(nid.szTip.len());
    nid.szTip[..t_len].copy_from_slice(&t_text[..t_len]);

    unsafe { Shell_NotifyIconW(NIM_ADD, &nid) }.unwrap();
}

pub fn replace_tray_icon(window: HWND, id: usize, mut old_icon: HICON, new_icon: HICON) {
    let mut nid = NOTIFYICONDATAW::default();

    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = window;
    nid.uID = id as u32;
    nid.uFlags = NIF_ICON;
    nid.hIcon = new_icon;

    unsafe {
        Shell_NotifyIconW(NIM_MODIFY, &nid).unwrap();
        old_icon.free();
    }
}

pub fn destroy_tray_icon(window: HWND, id: usize, mut icon: HICON) {
    let mut nid = NOTIFYICONDATAW::default();

    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = window;
    nid.uID = id as u32;

    unsafe {
        Shell_NotifyIconW(NIM_DELETE, &nid).unwrap();
        icon.free()
    }
}
