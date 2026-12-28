use crate::shortcut::{get_folder_bitmap, get_shortcut_bitmap};
use crate::util::shell_execute;
use crate::window::send_message;
use crate::{ID_EDIT_SETTINGS, ID_QUIT};
use std::collections::HashMap;
use std::fs;
use std::mem::zeroed;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::{HBITMAP, HGDIOBJ};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, GetCursorPos, HMENU, MENUINFO, MENUITEMINFOW, MF_POPUP,
    MF_SEPARATOR, MF_STRING, MFS_DISABLED, MFS_ENABLED, MIIM_BITMAP, MIIM_STATE, MIM_STYLE,
    MNS_CHECKORBMP, SetForegroundWindow, SetMenuInfo, SetMenuItemInfoW, TPM_BOTTOMALIGN,
    TPM_LEFTALIGN, TPM_RETURNCMD, TrackPopupMenuEx, WM_COMMAND,
};
use windows::core::{Free, HSTRING, PCWSTR};

const ID_MENU_EXIT: u32 = 2000;
const ID_MENU_EDIT_SETTINGS: u32 = 2001;
const ID_MENU_EXPLORE: u32 = 2002;

const ID_MENU_SHORTCUT_START: u32 = 3000;

#[derive(Default)]
struct ShortcutData {
    shortcut_commands: HashMap<u32, PathBuf>,
    icon_bitmaps: Vec<HBITMAP>,
}

impl Drop for ShortcutData {
    fn drop(&mut self) {
        for bitmap in self.icon_bitmaps.drain(..) {
            unsafe { HGDIOBJ(bitmap.0).free() }
        }
    }
}

pub(crate) fn show_shortcuts_menu(window: HWND, shortcuts_paths: &[PathBuf], show_icons: bool) {
    let mut state = ShortcutData::default();

    let menu = create_shortcuts_menu(shortcuts_paths, show_icons, &mut state);

    let selected_id = show_menu(menu, window);

    if selected_id == ID_MENU_EDIT_SETTINGS {
        send_message(window, WM_COMMAND, Some(ID_EDIT_SETTINGS), None);
    } else if selected_id == ID_MENU_EXIT {
        send_message(window, WM_COMMAND, Some(ID_QUIT), None);
    } else if let Some(command) = state.shortcut_commands.get(&selected_id) {
        shell_execute(window, "open", command);
    }

    destroy_menu(menu);
}

pub(crate) fn show_explore_roots_menu(window: HWND, shortcuts_paths: &[PathBuf]) {
    let menu = create_menu();

    add_menu_item(menu, ID_MENU_EXPLORE, "Folder to explore", false);
    set_menu_item_enabled(menu, ID_MENU_EXPLORE, false);

    add_menu_separator(menu);

    let mut roots = HashMap::new();

    for (index, path) in shortcuts_paths.iter().enumerate() {
        let id = ID_MENU_SHORTCUT_START + index as u32;
        let title = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| path.display().to_string());
        add_menu_item(menu, id, &title, false);
        roots.insert(id, path.clone());
    }

    let selected_id = show_menu(menu, window);
    if let Some(path) = roots.get(&selected_id) {
        shell_execute(window, "explore", path);
    }

    destroy_menu(menu);
}

fn create_shortcuts_menu(paths: &[PathBuf], show_icons: bool, data: &mut ShortcutData) -> HMENU {
    let menu = create_menu();

    let mut next_id = ID_MENU_SHORTCUT_START;
    for path in paths {
        add_shortcut_items(menu, path, show_icons, data, &mut next_id);
        add_menu_separator(menu);
    }
    add_menu_item(menu, ID_MENU_EDIT_SETTINGS, "Settings", false);
    add_menu_item(menu, ID_MENU_EXIT, "Exit", false);

    menu
}

fn add_shortcut_items(
    menu: HMENU,
    path: &Path,
    show_icons: bool,
    data: &mut ShortcutData,
    next_id: &mut u32,
) -> usize {
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };

    let mut added_count = 0;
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

    /* Folders first */
    for sub_dir in sub_dirs {
        let sub_menu = create_menu();
        let sub_item_id = sub_menu.0 as u32;
        let title = sub_dir.file_name().unwrap_or_default().to_string_lossy();

        if add_shortcut_items(sub_menu, &sub_dir, show_icons, data, next_id) > 0 {
            add_menu_item(menu, sub_item_id, &title, true);
        } else {
            destroy_menu(sub_menu);
            add_menu_item(menu, sub_item_id, &title, false);
            set_menu_item_enabled(menu, sub_item_id, false);
        }

        if show_icons {
            if let Some(bitmap) = get_folder_bitmap(&sub_dir) {
                set_menu_item_icon(menu, sub_item_id, bitmap);
                data.icon_bitmaps.push(bitmap);
            }
        }

        added_count += 1;
    }

    /* Then *.lnk shortcuts */
    for lnk in lnk_files {
        let title = lnk.file_stem().unwrap_or_default().to_string_lossy();

        let current_id = *next_id;
        *next_id += 1;

        add_menu_item(menu, current_id, &title, false);

        data.shortcut_commands.insert(current_id, lnk.clone());
        added_count += 1;

        if show_icons {
            if let Some(bitmap) = get_shortcut_bitmap(&lnk) {
                set_menu_item_icon(menu, current_id, bitmap);
                data.icon_bitmaps.push(bitmap);
            }
        }
    }

    added_count
}

pub(crate) fn create_menu() -> HMENU {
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

pub(crate) fn destroy_menu(mut menu: HMENU) {
    unsafe { menu.free() }
}

pub(crate) fn show_menu(menu: HMENU, window: HWND) -> u32 {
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
    let mut mii: MENUITEMINFOW = unsafe { zeroed() };

    mii.cbSize = size_of::<MENUITEMINFOW>() as u32;
    mii.fMask = MIIM_BITMAP;
    mii.hbmpItem = bitmap;

    unsafe { SetMenuItemInfoW(menu, item_id, false, &mii) }.unwrap()
}

pub(crate) fn set_menu_item_enabled(menu: HMENU, item_id: u32, enabled: bool) {
    let mut mii: MENUITEMINFOW = unsafe { zeroed() };

    mii.cbSize = size_of::<MENUITEMINFOW>() as u32;
    mii.fMask = MIIM_STATE;
    mii.fState = if enabled { MFS_ENABLED } else { MFS_DISABLED };

    unsafe { SetMenuItemInfoW(menu, item_id, false, &mii) }.unwrap()
}
