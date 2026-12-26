#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use crate::settings::TrayClickAction;
use crate::tray::{create_tray_icon, destroy_tray_icon};
use crate::util::{ComGuard, create_dir_recursively};
use crate::window::{destroy_window, hide_window};
use TrayClickAction::{ExploreFolder, ShowMenu, EditSettings};
use menu::{show_explore_roots_menu, show_shortcuts_menu};
use res::create_hamburger_icon;
use settings::AppSettings;
use std::mem::zeroed;
use tray::replace_tray_icon;
use util::shell_execute;
use window::{enable_dark_mode_for_menus, is_light_theme};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetStockObject, HBRUSH, WHITE_BRUSH};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GWLP_USERDATA, GetMessageW,
    GetWindowLongPtrW, HICON, MSG, PostQuitMessage, RegisterClassW, SendMessageW,
    SetWindowLongPtrW, TranslateMessage, WM_APP, WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_LBUTTONUP,
    WM_NCDESTROY, WM_RBUTTONUP, WM_SETTINGCHANGE, WNDCLASSW, WS_CAPTION, WS_SYSMENU,
};
use windows::core::{HSTRING, PCWSTR};

mod menu;
mod res;
mod settings;
mod shortcut;
mod tray;
mod util;
mod window;

pub(crate) const WM_APP_CREATE: u32 = WM_APP + 1;
pub(crate) const WM_APP_TRAY_ICON: u32 = WM_APP + 2;

pub(crate) const CMD_QUIT: usize = 1;
pub(crate) const CMD_EDIT_SETTINGS: usize = 2;

struct AppState {
    settings: AppSettings,
    app_icon: HICON,
    is_light_theme: bool,
}

impl AppState {
    fn new() -> Self {
        let settings = AppSettings::load_or_default();
        let is_light_theme = is_light_theme();
        let app_icon = create_hamburger_icon(is_light_theme);

        for path in &settings.shortcuts_root_paths {
            create_dir_recursively(path);
        }

        Self {
            settings,
            app_icon,
            is_light_theme,
        }
    }
}

fn on_app_create(window: HWND, state: &mut AppState) {
    create_tray_icon(window, state.app_icon, "Shortcuts menu");
}

fn on_app_destroy(window: HWND, state: &mut AppState) {
    destroy_tray_icon(window, state.app_icon);
}

fn on_tray_r_button_click(window: HWND, state: &mut AppState) {
    state.settings = AppSettings::load_or_default();

    let paths = &state.settings.shortcuts_root_paths;
    for path in paths {
        create_dir_recursively(path);
    }
    show_shortcuts_menu(window, paths, state.settings.show_shortcut_icons);
}

fn on_tray_l_button_click(window: HWND, state: &mut AppState) {
    state.settings = AppSettings::load_or_default();

    if let Some(action) = &state.settings.tray_left_click_action {
        match action {
            ShowMenu => on_tray_r_button_click(window, state),
            EditSettings => edit_settings(window),
            ExploreFolder => explore_shortcut_folder(window, &state),
        }
    }
}

fn on_theme_changed(window: HWND, state: &mut AppState) {
    enable_dark_mode_for_menus();

    let is_light_theme = is_light_theme();
    if is_light_theme != state.is_light_theme {
        state.is_light_theme = is_light_theme;
        let old_icon = state.app_icon;
        state.app_icon = create_hamburger_icon(is_light_theme);
        replace_tray_icon(window, old_icon, state.app_icon);
    }
}

fn edit_settings(window: HWND) {
    // show_window(window);
    use crate::settings::SETTINGS_FILE_NAME;
    shell_execute(window, "open", SETTINGS_FILE_NAME);
}

fn explore_shortcut_folder(window: HWND, state: &AppState) {
    let paths = &state.settings.shortcuts_root_paths;
    for path in paths {
        create_dir_recursively(path);
    }
    match paths.as_slice() {
        [] => {}
        [path] => shell_execute(window, "explore", path),
        _ => show_explore_roots_menu(window, paths),
    }
}

extern "system" fn wnd_proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        let state_ptr = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut AppState;
        if !state_ptr.is_null() {
            let state = &mut *state_ptr;
            match msg {
                WM_COMMAND => {
                    match wp.0 {
                        CMD_QUIT => {
                            destroy_window(window);
                        }
                        CMD_EDIT_SETTINGS => {
                            edit_settings(window);
                        }
                        _ => {}
                    }

                    return LRESULT(0);
                }
                WM_APP_CREATE => {
                    on_app_create(window, state);

                    return LRESULT(0);
                }
                WM_APP_TRAY_ICON => {
                    let event = (lp.0 & 0xFFFF) as u32;
                    if event == WM_RBUTTONUP {
                        on_tray_r_button_click(window, state);
                    } else if event == WM_LBUTTONUP {
                        on_tray_l_button_click(window, state);
                    }

                    return LRESULT(0);
                }
                WM_SETTINGCHANGE => {
                    on_theme_changed(window, state);

                    return LRESULT(0);
                }
                WM_CLOSE => {
                    hide_window(window);

                    return LRESULT(0);
                }
                WM_DESTROY => {
                    on_app_destroy(window, state);
                    PostQuitMessage(0);

                    return LRESULT(0);
                }
                WM_NCDESTROY => {
                    SetWindowLongPtrW(window, GWLP_USERDATA, 0);
                    drop(Box::from_raw(state_ptr));

                    return LRESULT(0);
                }
                _ => {}
            }
        }
        DefWindowProcW(window, msg, wp, lp)
    }
}

fn main() {
    /* enable modern GUI features for Win32 app */
    window::init_common_controls();
    enable_dark_mode_for_menus();

    let _com = ComGuard::init();

    unsafe {
        let name = "LnkMenu";
        let window_name = HSTRING::from(name);
        let class_name = HSTRING::from(format!("{}Class", name));

        let hinstance = GetModuleHandleW(None).unwrap_or_default();

        let window_class = WNDCLASSW {
            hInstance: hinstance.into(),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            lpfnWndProc: Some(wnd_proc),
            // style: CS_HREDRAW | CS_VREDRAW,
            // hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: HBRUSH(GetStockObject(WHITE_BRUSH).0),
            ..Default::default()
        };

        RegisterClassW(&window_class);

        let window = CreateWindowExW(
            Default::default(),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(window_name.as_ptr()),
            WS_CAPTION | WS_SYSMENU,
            100,
            100,
            1000,
            500,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
        .unwrap();

        SetWindowLongPtrW(
            window,
            GWLP_USERDATA,
            Box::into_raw(Box::new(AppState::new())) as isize,
        );

        SendMessageW(window, WM_APP_CREATE, None, None);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
