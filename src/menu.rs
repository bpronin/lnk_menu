use crate::util::{shell_execute, to_w_str};
use crate::{ID_MENU_EXIT, ID_MENU_SHORTCUT_START, util};
use std::collections::HashMap;
use std::fs;
use std::mem::zeroed;
use std::path::{Path, PathBuf};
use util::get_shortcut_bitmap;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::{DeleteObject, HBITMAP, HGDIOBJ};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, HMENU, MENUITEMINFOW, MF_POPUP,
    MF_SEPARATOR, MF_STRING, MIIM_BITMAP, PostQuitMessage, SetForegroundWindow, SetMenuItemInfoW,
    TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD, TrackPopupMenuEx,
};
use windows::core::{PCSTR, PCWSTR, w};

#[derive(Default)]
struct MenuState {
    shortcut_commands: HashMap<u32, PathBuf>,
    icon_bitmaps: Vec<HBITMAP>,
}

impl Drop for MenuState {
    fn drop(&mut self) {
        for bitmap in self.icon_bitmaps.drain(..) {
            unsafe { DeleteObject(HGDIOBJ(bitmap.0)).unwrap() };
        }
    }
}

/// Включает поддержку темной темы для стандартных Win32 контекстных меню в Windows 10/11
pub(crate) fn enable_dark_mode_for_menus() {
    unsafe {
        if let Ok(ux_theme) = LoadLibraryW(w!("uxtheme.dll")) {
            /* Ординал 135 — SetPreferredAppMode(AllowDark = 1) */
            if let Some(proc) = GetProcAddress(ux_theme, PCSTR(135 as *const u8)) {
                let function: extern "system" fn(i32) -> i32 = std::mem::transmute(proc);
                function(1);
            }

            /* Ординал 136 — FlushMenuThemes() */
            if let Some(proc) = GetProcAddress(ux_theme, PCSTR(136 as *const u8)) {
                let function: extern "system" fn() = std::mem::transmute(proc);
                function();
            }
        }
    }
}

pub(crate) fn show_shortcuts_menu(window: HWND, shortcuts_path: &Path, show_icons: bool) {
    let mut state = MenuState::default();

    let menu = build_shortcuts_menu(
        shortcuts_path,
        show_icons,
        &mut state
    );

    let selected_id = show_menu(menu, window);

    if selected_id == ID_MENU_EXIT {
        unsafe { PostQuitMessage(0) };
    } else if let Some(command) = state.shortcut_commands.get(&selected_id) {
        shell_execute(window, "open", command);
    }

    destroy_menu(menu);
}

fn build_shortcuts_menu(
    shortcuts_path: &Path,
    show_icons: bool,
    mut menu_state: &mut MenuState,
) -> HMENU {
    let menu = create_menu();
    let mut next_item_id = ID_MENU_SHORTCUT_START;
    let items_added = populate_menu(
        shortcuts_path,
        menu,
        show_icons,
        &mut next_item_id,
        &mut menu_state,
    );
    if items_added > 0 {
        add_separator(menu);
    }
    add_menu_item(menu, ID_MENU_EXIT, "Exit");

    menu
}

/// Рекурсивно строит HMENU из каталогов и файлов *.lnk
fn populate_menu(
    dir: &Path,
    menu: HMENU,
    show_icons: bool,
    next_id: &mut u32,
    menu_state: &mut MenuState,
) -> usize {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };

    let mut items_added = 0;
    let mut sub_dirs = Vec::new();
    let mut lnk_files = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            sub_dirs.push(path);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("lnk"))
        {
            lnk_files.push(path);
        }
    }

    sub_dirs.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    lnk_files.sort_by(|a, b| a.file_stem().cmp(&b.file_stem()));

    /* 1. Сначала подпапки */
    for sub_dir in sub_dirs {
        let title = sub_dir.file_name().unwrap_or_default().to_string_lossy();
        let sub_menu = create_menu();
        if populate_menu(&sub_dir, sub_menu, show_icons, next_id, menu_state) > 0 {
            add_sub_menu(menu, sub_menu, &title);
            items_added += 1;
        } else {
            destroy_menu(sub_menu);
        }
    }

    /* 2. Затем ярлыки *.lnk */
    for lnk in lnk_files {
        let title = lnk.file_stem().unwrap_or_default().to_string_lossy();
        let current_id = *next_id;
        *next_id += 1;

        add_menu_item(menu, current_id, &title);

        menu_state.shortcut_commands.insert(current_id, lnk.clone());
        items_added += 1;

        if show_icons {
            if let Some(bitmap) = get_shortcut_bitmap(&lnk) {
                set_menu_item_icon(menu, current_id, bitmap);
                menu_state.icon_bitmaps.push(bitmap);
            }
        }
    }

    items_added
}

fn create_menu() -> HMENU {
    unsafe {
        let handle = CreatePopupMenu().unwrap();

        // /* Убираем лишний отступ под чекбоксы в меню, оставляя место только под иконки */
        // let mut mi: MENUINFO = zeroed();
        //
        // mi.cbSize = size_of::<MENUINFO>() as u32;
        // mi.fMask = MIM_STYLE;
        // mi.dwStyle = MNS_CHECKORBMP;
        //
        // SetMenuInfo(handle, &mi).unwrap();

        handle
    }
}

fn destroy_menu(menu: HMENU) {
    unsafe { DestroyMenu(menu) }.unwrap();
}

fn show_menu(menu: HMENU, window: HWND) -> u32 {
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

fn add_menu_item(menu: HMENU, item_id: u32, title: &str) {
    unsafe {
        AppendMenuW(
            menu,
            MF_STRING,
            item_id as usize,
            PCWSTR(to_w_str(title).as_ptr()),
        )
    }
    .unwrap()
}

fn add_separator(menu: HMENU) {
    unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null()) }.unwrap();
}

fn add_sub_menu(menu: HMENU, sub_menu: HMENU, title: &str) {
    unsafe {
        AppendMenuW(
            menu,
            MF_POPUP,
            sub_menu.0 as usize,
            PCWSTR(to_w_str(&title).as_ptr()),
        )
    }
    .unwrap();
}

fn set_menu_item_icon(menu: HMENU, item_id: u32, bitmap: HBITMAP) {
    let mut mii: MENUITEMINFOW = unsafe { zeroed() };

    mii.cbSize = size_of::<MENUITEMINFOW>() as u32;
    mii.fMask = MIIM_BITMAP;
    mii.hbmpItem = bitmap;

    unsafe { SetMenuItemInfoW(menu, item_id, false, &mii) }.unwrap()
}
