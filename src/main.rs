#![windows_subsystem = "windows"]

use crate::util::{create_dir_recursively, shell_execute, to_w_str};
use settings::{AppSettings, load_settings};
use std::collections::HashMap;
use std::fs;
use std::mem::{size_of, zeroed};
use std::path::{Path, PathBuf};
use tray::{create_tray_icon, on_destroy_window, replace_tray_icon};
use util::{create_hamburger_icon, enable_dark_mode_for_menus, is_windows_taskbar_light};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{DeleteObject, HBITMAP, HGDIOBJ};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DispatchMessageW,
    GWLP_USERDATA, GetCursorPos, GetMessageW, GetWindowLongPtrW, HICON, HMENU, MENUINFO,
    MENUITEMINFOW, MF_POPUP, MF_SEPARATOR, MF_STRING, MIIM_BITMAP, MIM_STYLE, MNS_CHECKORBMP, MSG,
    PostQuitMessage, RegisterClassW, SetForegroundWindow, SetMenuInfo, SetMenuItemInfoW,
    SetWindowLongPtrW, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD, TrackPopupMenuEx,
    TranslateMessage, WM_APP, WM_DESTROY, WM_LBUTTONUP, WM_RBUTTONUP, WM_SETTINGCHANGE, WNDCLASSW,
};
use windows::core::{PCWSTR, w};

mod settings;
mod tray;
mod util;

const WM_TRAY_ICON: u32 = WM_APP + 1;
const ID_TRAY_ICON: u32 = 1001;
const ID_MENU_EXIT: u32 = 2000;
const ID_MENU_SHORTCUT_START: u32 = 3000;

struct AppState {
    settings: AppSettings,
    app_icon: HICON,
    is_light_theme: bool,
}

fn on_r_button_click(state: &AppState, window: HWND) {
    let path = &state.settings.shortcuts_root_path;
    create_dir_recursively(path);
    create_shortcuts_menu(window, path, state.settings.show_shortcut_icons);
}

fn on_l_button_click(state: &AppState, window: HWND) {
    let path = &state.settings.shortcuts_root_path;
    create_dir_recursively(path);
    shell_execute(window, "explore", path);
}

/// Смена темы оформления Windows на лету
fn on_theme_changed(state: &mut AppState, window: HWND) {
    let new_is_light = is_windows_taskbar_light();
    if new_is_light != state.is_light_theme {
        state.is_light_theme = new_is_light;
        enable_dark_mode_for_menus();

        let old_icon = state.app_icon;
        state.app_icon = create_hamburger_icon(new_is_light);
        replace_tray_icon(window, old_icon, state.app_icon);
    }
}

fn create_shortcuts_menu(window: HWND, root_path: &str, show_icons:bool) {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };

        // Убираем лишний отступ под чекбоксы в меню, оставляя место только под иконки
        let mut mi: MENUINFO = zeroed();
        mi.cbSize = size_of::<u32>() as u32;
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
                        mii.cbSize = size_of::<u32>() as u32;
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

fn create_window(state: AppState) {
    unsafe {
        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let class_name = w!("LnkMenuRustTrayClass");

        let wnd_class = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance.into(),
            lpszClassName: class_name,
            ..zeroed()
        };
        RegisterClassW(&wnd_class);

        let window = CreateWindowExW(
            Default::default(),
            class_name,
            w!("LnkMenu"),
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

        create_tray_icon(window, state.app_icon);

        SetWindowLongPtrW(
            window,
            GWLP_USERDATA,
            Box::into_raw(Box::new(state)) as isize,
        );
    }
}

fn handle_messages() {
    unsafe {
        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

extern "system" fn wnd_proc(window: HWND, msg: u32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    unsafe {
        let state_ptr = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut AppState;
        if state_ptr.is_null() {
            return DefWindowProcW(window, msg, w_param, l_param);
        }

        let state = &mut *state_ptr;

        match msg {
            WM_TRAY_ICON => {
                let event = (l_param.0 & 0xFFFF) as u32;
                if event == WM_RBUTTONUP {
                    on_r_button_click(&state, window);
                } else if event == WM_LBUTTONUP {
                    on_l_button_click(&state, window);
                }
                LRESULT(0)
            }
            WM_SETTINGCHANGE => {
                on_theme_changed(state, window);
                LRESULT(0)
            }
            WM_DESTROY => {
                on_destroy_window(window, state.app_icon);
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(window, msg, w_param, l_param),
        }
    }
}

fn main() {
    /* для корректной работы SHGetFileInfoW и ShellExecuteW */
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };

    enable_dark_mode_for_menus();

    let settings = load_settings();

    create_dir_recursively(&settings.shortcuts_root_path);

    let is_light_theme = is_windows_taskbar_light();
    let app_icon = create_hamburger_icon(is_light_theme);
    let state = AppState {
        settings,
        app_icon,
        is_light_theme,
    };

    create_window(state);
    handle_messages();

    unsafe { CoUninitialize() }
}
