#![windows_subsystem = "windows"]

use crate::util::{create_dir_recursively, shell_execute};
use menu::enable_dark_mode_for_menus;
use settings::{AppSettings};
use std::mem::zeroed;
use tray::{create_tray_icon, destroy_tray_icon, replace_tray_icon};
use util::{create_hamburger_icon, is_windows_taskbar_light};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GWLP_USERDATA, GetMessageW,
    GetWindowLongPtrW, HICON, MSG, PostQuitMessage, RegisterClassW, SetWindowLongPtrW,
    TranslateMessage, WM_APP, WM_DESTROY, WM_LBUTTONUP, WM_RBUTTONUP, WM_SETTINGCHANGE, WNDCLASSW,
};
use windows::core::w;

mod menu;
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
    menu::create_shortcuts_menu(window, path, state.settings.show_shortcut_icons);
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

fn run_app(state: AppState) {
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
                destroy_tray_icon(window, state.app_icon);
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(window, msg, w_param, l_param),
        }
    }
}

fn main() {
    /* для корректной работы SHGetFileInfoW и ShellExecuteW */
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.unwrap();

    enable_dark_mode_for_menus();

    let settings = AppSettings::load_or_default();

    create_dir_recursively(&settings.shortcuts_root_path);

    let is_light_theme = is_windows_taskbar_light();
    let app_icon = create_hamburger_icon(is_light_theme);
    let state = AppState {
        settings,
        app_icon,
        is_light_theme,
    };

    run_app(state);

    unsafe { CoUninitialize() }
}
