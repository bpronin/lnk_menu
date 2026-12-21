use crate::util::{shell_execute, to_w_str};
use crate::{ID_MENU_EXIT, ID_MENU_SHORTCUT_START, util};
use std::collections::HashMap;
use std::fs;
use std::mem::zeroed;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::{DeleteObject, HBITMAP, HGDIOBJ};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::UI::WindowsAndMessaging::{AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, HMENU, MENUINFO, MENUITEMINFOW, MF_POPUP, MF_SEPARATOR, MF_STRING, MIIM_BITMAP, MIM_STYLE, MNS_CHECKORBMP, PostQuitMessage, SetForegroundWindow, SetMenuInfo, SetMenuItemInfoW, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD, TrackPopupMenuEx};
use windows::core::{PCSTR, PCWSTR, w};

/// Включает поддержку темной темы для стандартных Win32 контекстных меню в Windows 10/11
pub(crate) fn enable_dark_mode_for_menus() {
    unsafe {
        if let Ok(ux_theme) = LoadLibraryW(w!("uxtheme.dll")) {
            // Ординал 135 — SetPreferredAppMode(AllowDark = 1)
            if let Some(proc) = GetProcAddress(ux_theme, PCSTR(135 as *const u8)) {
                let set_preferred_app_mode: extern "system" fn(i32) -> i32 =
                    std::mem::transmute(proc);
                set_preferred_app_mode(1);
            }
            // Ординал 136 — FlushMenuThemes()
            if let Some(proc) = GetProcAddress(ux_theme, PCSTR(136 as *const u8)) {
                let flush_menu_themes: extern "system" fn() = std::mem::transmute(proc);
                flush_menu_themes();
            }
        }
    }
}

pub(crate) fn create_shortcuts_menu(window: HWND, root_path: &str, show_icons:bool) {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };

        // Убираем лишний отступ под чекбоксы в меню, оставляя место только под иконки
        let mut mi: MENUINFO = zeroed();

        mi.cbSize = size_of::<MENUINFO>() as u32;
        mi.fMask = MIM_STYLE;
        mi.dwStyle = MNS_CHECKORBMP;

        let _ = SetMenuInfo(menu, &mi);
        let mut next_id = ID_MENU_SHORTCUT_START;
        let mut id_to_path = HashMap::new();
        let mut bitmaps_to_free = Vec::new();
        let count = build_menu_from_dir(
            Path::new(&root_path),
            menu,
            &mut next_id,
            &mut id_to_path,
            &mut bitmaps_to_free,
            show_icons,
        );
        if count > 0 {
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        }
        let _ = AppendMenuW(
            menu,
            MF_STRING,
            ID_MENU_EXIT as usize,
            PCWSTR(to_w_str("Выход").as_ptr()),
        );
        let mut pt: POINT = zeroed();
        let _ = GetCursorPos(&mut pt);

        // Обязательно выводим окно на передний план, иначе меню не закроется при клике мимо
        let _ = SetForegroundWindow(window);
        let cmd = TrackPopupMenuEx(
            menu,
            (TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD).0,
            pt.x,
            pt.y,
            window,
            None,
        );

        let selected_id = cmd.0 as u32;
        if selected_id == ID_MENU_EXIT {
            PostQuitMessage(0);
        } else if let Some(shortcut_path) = id_to_path.get(&selected_id) {
            if let Some(path_str) = shortcut_path.to_str() {
                shell_execute(window, "open", path_str);
            }
        }

        // Освобождаем меню и все созданные битмапы иконок
        let _ = DestroyMenu(menu);
        for hbm in bitmaps_to_free {
            let _ = DeleteObject(HGDIOBJ(hbm.0));
        }
    };
}

/// Рекурсивно строит HMENU из каталогов и файлов *.lnk
fn build_menu_from_dir(
    dir: &Path,
    menu: HMENU,
    next_id: &mut u32,
    id_to_path: &mut HashMap<u32, PathBuf>,
    bitmaps_to_free: &mut Vec<HBITMAP>,
    show_icons: bool,
) -> usize {
    let mut added_count = 0;
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };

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

    // 1. Сначала подпапки
    for sub_dir in sub_dirs {
        unsafe {
            if let Ok(sub_menu) = CreatePopupMenu() {
                let sub_count = build_menu_from_dir(
                    &sub_dir,
                    sub_menu,
                    next_id,
                    id_to_path,
                    bitmaps_to_free,
                    show_icons,
                );
                if sub_count > 0 {
                    let title = sub_dir.file_name().unwrap_or_default().to_string_lossy();
                    let _ = AppendMenuW(
                        menu,
                        MF_POPUP,
                        sub_menu.0 as usize,
                        PCWSTR(to_w_str(&title).as_ptr()),
                    );
                    added_count += 1;
                } else {
                    let _ = DestroyMenu(sub_menu);
                }
            }
        }
    }

    // 2. Затем ярлыки *.lnk
    for lnk in lnk_files {
        let title = lnk.file_stem().unwrap_or_default().to_string_lossy();
        let current_id = *next_id;
        *next_id += 1;
        unsafe {
            if AppendMenuW(
                menu,
                MF_STRING,
                current_id as usize,
                PCWSTR(to_w_str(&title).as_ptr()),
            )
            .is_ok()
            {
                id_to_path.insert(current_id, lnk.clone());
                added_count += 1;
                if show_icons {
                    if let Some(hbm) = util::get_shortcut_bitmap(&lnk) {
                        let mut mii: MENUITEMINFOW = zeroed();

                        mii.cbSize = size_of::<MENUITEMINFOW>() as u32;
                        mii.fMask = MIIM_BITMAP;
                        mii.hbmpItem = hbm;

                        let _ = SetMenuItemInfoW(menu, current_id, false, &mii);
                        bitmaps_to_free.push(hbm);
                    }
                }
            }
        }
    }
    added_count
}