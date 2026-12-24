#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use crate::app::{WM_APP_CREATE, WM_APP_EDIT_SETTINGS, WM_APP_TRAY_ICON, WinMsgHandler, run_app};
use crate::settings::SETTINGS_FILE_NAME;
use crate::util::create_dir_recursively;
use app::{is_light_theme, post_quit_message};
use res::create_hamburger_icon;
use settings::AppSettings;
use std::cell::RefCell;
use tray::{create_tray_icon, destroy_tray_icon, replace_tray_icon};
use util::shell_execute;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    HICON, WM_DESTROY, WM_LBUTTONUP, WM_RBUTTONUP, WM_SETTINGCHANGE,
};

mod app;
mod menu;
mod res;
mod settings;
mod shortcut;
mod tray;
mod util;

struct App {
    settings: RefCell<AppSettings>,
    app_icon: HICON,
    is_light_theme: bool,
}

impl WinMsgHandler for App {
    fn handle_message(&mut self, window: HWND, msg: u32, l_param: LPARAM, _: WPARAM) -> bool {
        match msg {
            WM_APP_CREATE => {
                create_tray_icon(window, self.app_icon, "Shortcuts menu");
                true
            }
            WM_APP_EDIT_SETTINGS => {
                self.on_edit_settings(window);
                true
            }
            WM_APP_TRAY_ICON => {
                let event = (l_param.0 & 0xFFFF) as u32;
                if event == WM_RBUTTONUP {
                    self.on_tray_r_button_click(window);
                } else if event == WM_LBUTTONUP {
                    self.on_tray_l_button_click(window);
                }
                true
            }
            WM_SETTINGCHANGE => {
                self.on_theme_changed(window);
                true
            }
            WM_DESTROY => {
                destroy_tray_icon(window, self.app_icon);
                post_quit_message();
                true
            }
            _ => false,
        }
    }
}

impl App {
    fn new() -> Self {
        let settings = AppSettings::load_or_default();
        let is_light_theme = is_light_theme();
        let app_icon = create_hamburger_icon(is_light_theme);

        for path in &settings.shortcuts_root_paths {
            create_dir_recursively(path);
        }
        Self {
            settings: RefCell::new(settings),
            app_icon,
            is_light_theme,
        }
    }

    fn on_tray_r_button_click(&self, window: HWND) {
        let settings = &self.settings.replace(AppSettings::load_or_default());

        let paths = &settings.shortcuts_root_paths;
        for path in paths {
            create_dir_recursively(path);
        }
        menu::show_shortcuts_menu(window, paths, settings.show_shortcut_icons);
    }

    fn on_tray_l_button_click(&self, window: HWND) {
        let settings = &self.settings.replace(AppSettings::load_or_default());

        if settings.tray_left_click_explore {
            let paths = &settings.shortcuts_root_paths;
            for path in paths {
                create_dir_recursively(path);
            }
            match paths.as_slice() {
                [] => {}
                [path] => shell_execute(window, "explore", path),
                _ => menu::show_explore_roots_menu(window, paths),
            }
        } else {
            self.on_tray_r_button_click(window);
        }
    }

    fn on_theme_changed(&mut self, window: HWND) {
        let is_light_theme = is_light_theme();
        if is_light_theme != self.is_light_theme {
            self.is_light_theme = is_light_theme;
            let old_icon = self.app_icon;
            self.app_icon = create_hamburger_icon(is_light_theme);
            replace_tray_icon(window, old_icon, self.app_icon);
        }
    }

    fn on_edit_settings(&self, window: HWND) {
        // unsafe { let _ = ShowWindow(window, SW_SHOW); }
        shell_execute(window, "open", SETTINGS_FILE_NAME);
    }
}

fn main() {
    let app = App::new();
    run_app("LnkMenu", app);
}
