#![windows_subsystem = "windows"]

use settings::AppSettings;
use std::collections::HashMap;
use std::fs;
use std::mem::{size_of, zeroed};
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{DeleteObject, HBITMAP, HGDIOBJ};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    Shell_NotifyIconW, ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::{AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyMenu, DispatchMessageW, GetCursorPos, GetMessageW, PostQuitMessage, RegisterClassW, SetForegroundWindow, SetMenuInfo, SetMenuItemInfoW, TrackPopupMenuEx, TranslateMessage, GWLP_USERDATA, HICON, HMENU, MENUINFO, MENUITEMINFOW, MF_POPUP, MF_SEPARATOR, MF_STRING, MIIM_BITMAP, MIM_STYLE, MNS_CHECKORBMP, MSG, SW_SHOWNORMAL, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD, WM_APP, WM_DESTROY, WM_LBUTTONUP, WM_RBUTTONUP, WM_SETTINGCHANGE, WNDCLASSW, GetWindowLongPtrW, SetWindowLongPtrW};
use windows::core::{PCWSTR, w};

mod settings;
mod util;

const WM_TRAY_ICON: u32 = WM_APP + 1;
const ID_TRAY_ICON: u32 = 1001;
const ID_MENU_EXIT: u32 = 2000;
const ID_MENU_SHORTCUT_START: u32 = 3000;

struct AppState {
    settings_path: PathBuf,
    settings: AppSettings,
    current_icon: HICON,
    is_light_theme: bool,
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
                    let wide_title = util::to_w_string(&title);
                    let _ = AppendMenuW(
                        menu,
                        MF_POPUP,
                        sub_menu.0 as usize,
                        PCWSTR(wide_title.as_ptr()),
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
        let wide_title = util::to_w_string(&title);
        let current_id = *next_id;
        *next_id += 1;
        unsafe {
            if AppendMenuW(
                menu,
                MF_STRING,
                current_id as usize,
                PCWSTR(wide_title.as_ptr()),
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

fn show_context_menu(h_wnd: HWND, state: &mut AppState) {
    unsafe {
        state.settings = settings::load_settings(&state.settings_path);
        let root_path = Path::new(&state.settings.shortcuts_root_path);
        let _ = fs::create_dir_all(root_path);
        let Ok(hmenu) = CreatePopupMenu() else { return };
        // Убираем лишний отступ под чекбоксы в меню, оставляя место только под иконки
        let mut mi: MENUINFO = zeroed();
        mi.cbSize = size_of::<u32>() as u32;
        mi.fMask = MIM_STYLE;
        mi.dwStyle = MNS_CHECKORBMP;
        let _ = SetMenuInfo(hmenu, &mi);
        let mut next_id = ID_MENU_SHORTCUT_START;
        let mut id_to_path = HashMap::new();
        let mut bitmaps_to_free = Vec::new();
        let count = build_menu_from_dir(
            root_path,
            hmenu,
            &mut next_id,
            &mut id_to_path,
            &mut bitmaps_to_free,
            state.settings.show_shortcut_icons,
        );
        if count > 0 {
            let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
        }
        let exit_text = util::to_w_string("Выход");
        let _ = AppendMenuW(
            hmenu,
            MF_STRING,
            ID_MENU_EXIT as usize,
            PCWSTR(exit_text.as_ptr()),
        );
        let mut pt: POINT = zeroed();
        let _ = GetCursorPos(&mut pt);
        // Обязательно выводим окно на передний план, иначе меню не закроется при клике мимо
        let _ = SetForegroundWindow(h_wnd);
        let cmd = TrackPopupMenuEx(
            hmenu,
            (TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD).0,
            pt.x,
            pt.y,
            h_wnd,
            None,
        );
        let selected_id = cmd.0 as u32;
        if selected_id == ID_MENU_EXIT {
            PostQuitMessage(0);
        } else if let Some(shortcut_path) = id_to_path.get(&selected_id) {
            if let Some(path_str) = shortcut_path.to_str() {
                let wide_path = util::to_w_string(path_str);
                ShellExecuteW(
                    Some(h_wnd),
                    w!("open"),
                    PCWSTR(wide_path.as_ptr()),
                    PCWSTR::null(),
                    PCWSTR::null(),
                    SW_SHOWNORMAL,
                );
            }
        }
        // Освобождаем меню и все созданные битмапы иконок
        let _ = DestroyMenu(hmenu);
        for hbm in bitmaps_to_free {
            let _ = DeleteObject(HGDIOBJ(hbm.0));
        }
    }
}

fn open_root_folder(hwnd: HWND, state: &mut AppState) {
    state.settings = settings::load_settings(&state.settings_path);
    let root_path = Path::new(&state.settings.shortcuts_root_path);
    let _ = fs::create_dir_all(root_path);
    let wide_path = util::to_w_string(&state.settings.shortcuts_root_path);
    unsafe {
        ShellExecuteW(
            Some(hwnd),
            w!("explore"),
            PCWSTR(wide_path.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

extern "system" fn wnd_proc(h_wnd: HWND, msg: u32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    unsafe {
        let state_ptr = GetWindowLongPtrW(
            h_wnd,
            GWLP_USERDATA,
        ) as *mut AppState;
        match msg {
            WM_TRAY_ICON => {
                let event = (l_param.0 & 0xFFFF) as u32;
                if !state_ptr.is_null() {
                    let state = &mut *state_ptr;
                    if event == WM_RBUTTONUP {
                        show_context_menu(h_wnd, state);
                    } else if event == WM_LBUTTONUP {
                        open_root_folder(h_wnd, state);
                    }
                }
                LRESULT(0)
            }
            WM_SETTINGCHANGE => {
                // Смена темы оформления Windows на лету
                if !state_ptr.is_null() {
                    let state = &mut *state_ptr;
                    let new_is_light = util::is_windows_taskbar_light();
                    if new_is_light != state.is_light_theme {
                        state.is_light_theme = new_is_light;
                        util::enable_dark_mode_for_menus();
                        let old_icon = state.current_icon;
                        state.current_icon = util::create_hamburger_icon(new_is_light);
                        let mut nid: NOTIFYICONDATAW = zeroed();
                        nid.cbSize = size_of::<u32>() as u32;
                        nid.hWnd = h_wnd;
                        nid.uID = ID_TRAY_ICON;
                        nid.uFlags = NIF_ICON;
                        nid.hIcon = state.current_icon;
                        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
                        let _ = DestroyIcon(old_icon);
                    }
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                if !state_ptr.is_null() {
                    let state = Box::from_raw(state_ptr);
                    let mut nid: NOTIFYICONDATAW = zeroed();
                    nid.cbSize = size_of::<u32>() as u32;
                    nid.hWnd = h_wnd;
                    nid.uID = ID_TRAY_ICON;
                    let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
                    let _ = DestroyIcon(state.current_icon);
                }
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(h_wnd, msg, w_param, l_param),
        }
    }
}

fn main() {
    unsafe {
        // Инициализация COM обязательна для корректной работы SHGetFileInfoW и ShellExecuteW
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        util::enable_dark_mode_for_menus();

        let settings_path = settings::get_settings_path();
        let settings = settings::load_settings(&settings_path);

        let _ = fs::create_dir_all(&settings.shortcuts_root_path);
        let is_light_theme = util::is_windows_taskbar_light();
        let current_icon = util::create_hamburger_icon(is_light_theme);
        let state = Box::new(AppState {
            settings_path,
            settings,
            current_icon,
            is_light_theme,
        });
        let hinstance = GetModuleHandleW(None).unwrap_or_default();

        let class_name = w!("LnkMenuRustTrayClass");
        let wnd_class = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance.into(),
            lpszClassName: class_name,
            ..zeroed()
        };
        RegisterClassW(&wnd_class);

        let h_wnd = CreateWindowExW(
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

        SetWindowLongPtrW(
            h_wnd,
            GWLP_USERDATA,
            Box::into_raw(state) as isize,
        );

        let mut nid: NOTIFYICONDATAW = zeroed();
        nid.cbSize = size_of::<u32>() as u32;
        nid.hWnd = h_wnd;
        nid.uID = ID_TRAY_ICON;
        nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        nid.uCallbackMessage = WM_TRAY_ICON;
        nid.hIcon = current_icon;

        let tip = util::to_w_string("Меню ярлыков (ЛКМ — открыть папку)");
        let len = tip.len().min(nid.szTip.len());
        nid.szTip[..len].copy_from_slice(&tip[..len]);
        
        let _ = Shell_NotifyIconW(NIM_ADD, &nid);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        CoUninitialize();
    }
}
