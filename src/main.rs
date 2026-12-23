#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use crate::app::{WinApp, run_app};
use crate::tray::create_tray_icon;
use crate::util::{create_dir_recursively, exit_application, shell_execute};
use settings::AppSettings;
use tray::{destroy_tray_icon, replace_tray_icon};
use util::enable_dark_mode_for_menus;
use util::{create_hamburger_icon, is_windows_taskbar_light};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::UI::WindowsAndMessaging::{
    HICON, WM_APP, WM_CREATE, WM_DESTROY, WM_LBUTTONUP, WM_RBUTTONUP, WM_SETTINGCHANGE,
};
use windows::core::w;

mod app;
mod menu;
mod settings;
mod tray;
mod util;

const WM_APP_CREATE: u32 = WM_APP + 1;
const WM_TRAY_ICON: u32 = WM_APP + 2;

struct App {
    settings: AppSettings,
    app_icon: HICON,
    is_light_theme: bool,
}

impl Drop for App {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}

impl WinApp for App {
    fn get_name(&self) -> String {
        "LnkMenu".to_string()
    }

    fn handle_message(&mut self, window: HWND, msg: u32, l_param: LPARAM, _: WPARAM) -> bool {
        match msg {
            WM_APP_CREATE => {
                create_tray_icon(window, self.app_icon, "Shortcuts menu");
                true
            }
            WM_TRAY_ICON => {
                let event = (l_param.0 & 0xFFFF) as u32;
                if event == WM_RBUTTONUP {
                    self.on_r_button_click(window);
                } else if event == WM_LBUTTONUP {
                    self.on_l_button_click(window);
                }
                true
            }
            WM_SETTINGCHANGE => {
                self.on_theme_changed(window);
                true
            }
            WM_DESTROY => {
                destroy_tray_icon(window, self.app_icon);
                exit_application();
                true
            }
            _ => false,
        }
    }
}

impl App {
    fn new() -> Self {

        /* для корректной работы SHGetFileInfoW и ShellExecuteW */
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.unwrap();

        let settings = AppSettings::load_or_default();

        create_dir_recursively(&settings.shortcuts_root_path);

        let is_light_theme = is_windows_taskbar_light();
        let app_icon = create_hamburger_icon(is_light_theme);
        Self {
            settings,
            app_icon,
            is_light_theme,
        }
    }

    fn on_r_button_click(&self, window: HWND) {
        let path = &self.settings.shortcuts_root_path;
        create_dir_recursively(path);
        menu::show_shortcuts_menu(window, path, self.settings.show_shortcut_icons);
    }

    fn on_l_button_click(&self, window: HWND) {
        let path = &self.settings.shortcuts_root_path;
        create_dir_recursively(path);
        shell_execute(window, "explore", path);
    }

    fn on_theme_changed(&mut self, window: HWND) {
        /* Смена темы оформления Windows на лету */
        let new_is_light = is_windows_taskbar_light();
        if new_is_light != self.is_light_theme {
            self.is_light_theme = new_is_light;
            enable_dark_mode_for_menus();

            let old_icon = self.app_icon;
            self.app_icon = create_hamburger_icon(new_is_light);
            replace_tray_icon(window, old_icon, self.app_icon);
        }
    }
}

fn main() {
    let app = App::new();
    run_app(app);
}
