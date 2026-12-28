use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::HBITMAP;
use windows::Win32::UI::WindowsAndMessaging::{AppendMenuW, CreatePopupMenu, GetCursorPos, HMENU, MENUINFO, MENUITEMINFOW, MFS_DISABLED, MFS_ENABLED, MF_POPUP, MF_SEPARATOR, MF_STRING, MIIM_BITMAP, MIIM_STATE, MIM_STYLE, MNS_CHECKORBMP, SetForegroundWindow, SetMenuInfo, SetMenuItemInfoW, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD, TrackPopupMenuEx};
use windows::core::{Free, HSTRING, PCWSTR};

pub(crate) fn create_menu() -> HMENU {
    unsafe {
        let h_menu = CreatePopupMenu().unwrap();

        let mut mi = MENUINFO::default();
        mi.cbSize = size_of::<MENUINFO>() as u32;
        mi.fMask = MIM_STYLE;
        mi.dwStyle = MNS_CHECKORBMP;

        SetMenuInfo(h_menu, &mi).unwrap();

        h_menu
    }
}

pub(crate) fn destroy_menu(mut menu: HMENU) {
    unsafe { menu.free() }
}

pub(crate) fn show_menu(menu: HMENU, window: HWND) -> u32 {
    unsafe {
        let mut pt = POINT::default();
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

pub(crate) fn add_menu_item(menu: HMENU, item_id: u32, title: &str, is_menu: bool) {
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

pub(crate) fn add_menu_separator(menu: HMENU) {
    unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null()) }.unwrap();
}

pub(crate) fn set_menu_item_icon(menu: HMENU, item_id: u32, bitmap: HBITMAP) {
    let mut mii = MENUITEMINFOW::default();
    mii.cbSize = size_of::<MENUITEMINFOW>() as u32;
    mii.fMask = MIIM_BITMAP;
    mii.hbmpItem = bitmap;

    unsafe { SetMenuItemInfoW(menu, item_id, false, &mii) }.unwrap()
}

pub(crate) fn set_menu_item_enabled(menu: HMENU, item_id: u32, enabled: bool) {
    let mut mii = MENUITEMINFOW::default();
    mii.cbSize = size_of::<MENUITEMINFOW>() as u32;
    mii.fMask = MIIM_STATE;
    mii.fState = if enabled { MFS_ENABLED } else { MFS_DISABLED };

    unsafe { SetMenuItemInfoW(menu, item_id, false, &mii) }.unwrap()
}