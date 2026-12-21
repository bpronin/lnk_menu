use crate::{ID_TRAY_ICON, WM_TRAY_ICON, util};
use std::mem::zeroed;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, HICON};

pub(crate) fn create_tray_icon(window: HWND, icon: HICON) {
    let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };

    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = window;
    nid.uID = ID_TRAY_ICON;
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = WM_TRAY_ICON;
    nid.hIcon = icon;

    let tip = util::to_w_str("Меню ярлыков (ЛКМ — открыть папку)");
    let len = tip.len().min(nid.szTip.len());
    nid.szTip[..len].copy_from_slice(&tip[..len]);

    unsafe {
        let _ = Shell_NotifyIconW(NIM_ADD, &nid);
    }
}

pub(crate) fn replace_tray_icon(window: HWND, old_icon: HICON, new_icon: HICON) {
    let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };

    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = window;
    nid.uID = ID_TRAY_ICON;
    nid.uFlags = NIF_ICON;
    nid.hIcon = new_icon;

    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
        let _ = DestroyIcon(old_icon);
    }
}

pub(crate) fn destroy_tray_icon(window: HWND, icon: HICON) {
    let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };

    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = window;
    nid.uID = ID_TRAY_ICON;

    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
        let _ = DestroyIcon(icon);
    }
}
