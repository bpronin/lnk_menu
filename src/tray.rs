use crate::{WM_TRAY_ICON, util};
use std::mem::zeroed;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, HICON};
use util::to_w_str;

const ID_TRAY_ICON: u32 = 1001;

pub(crate) fn create_tray_icon(window: HWND, icon: HICON, tip: &str) {
    let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };

    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = window;
    nid.uID = ID_TRAY_ICON;
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = WM_TRAY_ICON;
    nid.hIcon = icon;

    let t_text = to_w_str(tip);
    let t_len = t_text.len().min(nid.szTip.len());
    nid.szTip[..t_len].copy_from_slice(&t_text[..t_len]);

    unsafe { Shell_NotifyIconW(NIM_ADD, &nid) }.unwrap();
}

pub(crate) fn replace_tray_icon(window: HWND, old_icon: HICON, new_icon: HICON) {
    let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };

    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = window;
    nid.uID = ID_TRAY_ICON;
    nid.uFlags = NIF_ICON;
    nid.hIcon = new_icon;

    unsafe {
        Shell_NotifyIconW(NIM_MODIFY, &nid).unwrap();
        DestroyIcon(old_icon).unwrap();
    }
}

pub(crate) fn destroy_tray_icon(window: HWND, icon: HICON) {
    let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };

    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = window;
    nid.uID = ID_TRAY_ICON;

    unsafe {
        Shell_NotifyIconW(NIM_DELETE, &nid).unwrap();
        DestroyIcon(icon).unwrap();
    }
}
