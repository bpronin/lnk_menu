use crate::{ID_TRAY_ICON, WM_TRAY_ICON, util};
use std::mem::zeroed;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Shell::{NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW, Shell_NotifyIconW};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, HICON};

pub(crate) fn create_tray_icon(h_wnd: HWND, h_icon: HICON) {
    let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };
    nid.cbSize = size_of::<u32>() as u32;
    nid.hWnd = h_wnd;
    nid.uID = ID_TRAY_ICON;
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = WM_TRAY_ICON;
    nid.hIcon = h_icon;

    let tip = util::to_w_string("Меню ярлыков (ЛКМ — открыть папку)");
    let len = tip.len().min(nid.szTip.len());
    nid.szTip[..len].copy_from_slice(&tip[..len]);

    let _ = unsafe { Shell_NotifyIconW(NIM_ADD, &nid) };
}

pub(crate) fn replace_tray_icon(h_wnd: HWND, old_h_icon: HICON, h_icon: HICON) {
    let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };
    nid.cbSize = size_of::<u32>() as u32;
    nid.hWnd = h_wnd;
    nid.uID = ID_TRAY_ICON;
    nid.uFlags = NIF_ICON;
    nid.hIcon = h_icon;
    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
        let _ = DestroyIcon(old_h_icon);
    }
}

pub(crate) fn destroy_tray_icon(h_wnd: HWND, h_icon: HICON) {
    let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };
    nid.cbSize = size_of::<u32>() as u32;
    nid.hWnd = h_wnd;
    nid.uID = ID_TRAY_ICON;

    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
        let _ = DestroyIcon(h_icon);
    }
}