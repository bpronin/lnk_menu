#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use crate::settings::TrayClickAction;
use crate::settings_ui::{get_settings_window_data, set_settings_window_data};
use crate::tray::{create_tray_icon, destroy_tray_icon};
use crate::util::{ComGuard, create_dir_recursively};
use crate::window::{
    create_system_font, destroy_window, hide_window, init_common_controls, set_window_font,
    show_warning, show_window,
};
use TrayClickAction::{EditSettings, ExploreFolder, ShowMenu};
use menu::{show_explore_roots_menu, show_shortcuts_menu};
use res::create_hamburger_icon;
use settings::AppSettings;
use settings_ui::create_settings_window;
use std::mem::zeroed;
use tray::replace_tray_icon;
use util::shell_execute;
use window::{enable_dark_mode_for_menus, is_light_theme};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::HFONT;
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, DispatchMessageW, GWLP_USERDATA, GetMessageW, GetWindowLongPtrW, HICON, MSG,
    PostQuitMessage, SendMessageW, SetWindowLongPtrW, TranslateMessage, WM_APP, WM_CLOSE,
    WM_COMMAND, WM_DESTROY, WM_LBUTTONUP, WM_NCDESTROY, WM_RBUTTONUP, WM_SETTINGCHANGE,
};
use windows::core::Free;

mod menu;
mod res;
mod settings;
mod settings_ui;
mod shortcut;
mod tray;
mod util;
mod window;

pub(crate) const WM_APP_CREATE: u32 = WM_APP + 1;
pub(crate) const WM_APP_TRAY_ICON: u32 = WM_APP + 2;

const ID_QUIT: usize = 1000;
const ID_EDIT_SETTINGS: usize = 1001;
const ID_SHORTCUT_FOLDERS: usize = 1002;
const ID_SHOW_ICONS: usize = 1003;
const ID_TRAY_LEFT_CLICK_ACTION: usize = 1004;
const ID_SAVE_SETTINGS: usize = 1005;
const ID_CANCEL_EDIT_SETTINGS: usize = 1006;
const ID_PATHS_TITLE: usize = 1007;
const ID_ACTION_TITLE: usize = 1008;

struct App {
    settings: AppSettings,
    icon: HICON,
    font: HFONT,
    is_light_theme: bool,
}

impl Drop for App {
    fn drop(&mut self) {
        unsafe { self.font.free() }
    }
}

impl App {
    fn new() -> Self {
        let settings = AppSettings::load_or_default();
        let is_light_theme = is_light_theme();

        for path in &settings.shortcuts_root_paths {
            create_dir_recursively(path);
        }

        Self {
            font: create_system_font(),
            icon: create_hamburger_icon(is_light_theme),
            settings,
            is_light_theme,
        }
    }

    fn on_app_create(&mut self, window: HWND) {
        /* enable modern GUI features for Win32 app */
        init_common_controls();
        // enable_dark_mode_for_menus();

        create_tray_icon(window, self.icon, "Shortcuts menu");
        set_window_font(window, self.font);
    }

    fn on_app_destroy(&mut self, window: HWND) {
        destroy_tray_icon(window, self.icon);
    }

    fn on_tray_r_button_click(&mut self, window: HWND) {
        self.settings = AppSettings::load_or_default();

        let paths = &self.settings.shortcuts_root_paths;
        for path in paths {
            create_dir_recursively(path);
        }
        show_shortcuts_menu(window, paths, self.settings.show_shortcut_icons);
    }

    fn on_tray_l_button_click(&mut self, window: HWND) {
        self.settings = AppSettings::load_or_default();

        if let Some(action) = &self.settings.tray_left_click_action {
            match action {
                ShowMenu => self.on_tray_r_button_click(window),
                EditSettings => self.edit_settings(window),
                ExploreFolder => self.explore_shortcut_folder(window),
            }
        }
    }

    fn on_theme_changed(&mut self, window: HWND) {
        self.update_font(window);
        self.update_icon(window);
        // enable_dark_mode_for_menus();
    }

    fn edit_settings(&mut self, window: HWND) {
        let settings = AppSettings::load_or_default();
        set_settings_window_data(window, &settings);
        show_window(window);
    }

    fn end_edit_settings(&mut self, window: HWND, commit: bool) {
        if commit {
            self.settings = get_settings_window_data(window);
            self.settings.save().unwrap_or_else(|e| {
                show_warning(window, e.to_string().as_str());
            });
        }
        hide_window(window);
    }

    fn explore_shortcut_folder(&self, window: HWND) {
        let paths = &self.settings.shortcuts_root_paths;
        for path in paths {
            create_dir_recursively(path);
        }
        match paths.as_slice() {
            [] => {}
            [path] => shell_execute(window, "explore", path),
            _ => show_explore_roots_menu(window, paths),
        }
    }

    fn update_font(&mut self, window: HWND) {
        self.font = create_system_font();
        set_window_font(window, self.font);
    }

    fn update_icon(&mut self, window: HWND) {
        let is_light_theme = is_light_theme();
        if is_light_theme != self.is_light_theme {
            self.is_light_theme = is_light_theme;
            let old_icon = self.icon;
            self.icon = create_hamburger_icon(is_light_theme);
            replace_tray_icon(window, old_icon, self.icon);
        }
    }
}

extern "system" fn wnd_proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        let app_ptr = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut App;
        if !app_ptr.is_null() {
            let app = &mut *app_ptr;
            match msg {
                WM_COMMAND => match wp.0 {
                    ID_QUIT => {
                        destroy_window(window);
                        return LRESULT(0);
                    }
                    ID_EDIT_SETTINGS => {
                        app.edit_settings(window);
                        return LRESULT(0);
                    }
                    ID_CANCEL_EDIT_SETTINGS => {
                        app.end_edit_settings(window, false);
                        return LRESULT(0);
                    }
                    ID_SAVE_SETTINGS => {
                        app.end_edit_settings(window, true);
                        return LRESULT(0);
                    }
                    _ => {}
                },
                WM_APP_CREATE => {
                    app.on_app_create(window);

                    return LRESULT(0);
                }
                WM_APP_TRAY_ICON => {
                    let event = (lp.0 & 0xFFFF) as u32;
                    if event == WM_RBUTTONUP {
                        app.on_tray_r_button_click(window);
                    } else if event == WM_LBUTTONUP {
                        app.on_tray_l_button_click(window);
                    }

                    return LRESULT(0);
                }
                WM_SETTINGCHANGE => {
                    app.on_theme_changed(window);

                    return LRESULT(0);
                }
                WM_CLOSE => {
                    hide_window(window);

                    return LRESULT(0);
                }
                WM_DESTROY => {
                    app.on_app_destroy(window);
                    PostQuitMessage(0);

                    return LRESULT(0);
                }
                WM_NCDESTROY => {
                    SetWindowLongPtrW(window, GWLP_USERDATA, 0);
                    drop(Box::from_raw(app_ptr));

                    return LRESULT(0);
                }
                _ => {}
            }
        }
        DefWindowProcW(window, msg, wp, lp)
    }
}

fn main() {
    let _com = ComGuard::init();

    unsafe {
        let window = create_settings_window(Some(wnd_proc));

        SetWindowLongPtrW(
            window,
            GWLP_USERDATA,
            Box::into_raw(Box::new(App::new())) as isize,
        );

        SendMessageW(window, WM_APP_CREATE, None, None);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
