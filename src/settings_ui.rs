use crate::settings::{AppSettings, TrayClickAction};
use crate::win_api::control::{
    create_button, create_checkbox, create_combobox, create_label, create_textedit,
    get_checkbox_checked, get_combobox_selection, get_control, get_text, set_checkbox_checked,
    set_combobox_items, set_combobox_selection, set_text,
};
use crate::win_api::window::{
    create_window, get_module, get_system_metrics, layout, layout_children,
};
use crate::{
    ID_ACTION_TITLE, ID_CANCEL_EDIT_SETTINGS, ID_PATHS_TITLE, ID_SAVE_SETTINGS,
    ID_SHORTCUT_FOLDERS, ID_SHOW_ICONS, ID_TRAY_LEFT_CLICK_ACTION,
};
use std::path::PathBuf;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::WNDPROC;

const W_WIDTH: u32 = 700;
const W_HEIGHT: u32 = 420;

pub(crate) fn set_settings_window_data(window: HWND, settings: &AppSettings) {
    let paths = settings
        .shortcuts_root_paths
        .iter()
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>()
        .join("\r\n");
    set_text(get_control(window, ID_SHORTCUT_FOLDERS), &paths);

    set_checkbox_checked(
        get_control(window, ID_SHOW_ICONS),
        settings.show_shortcut_icons,
    );

    let action_editor = get_control(window, ID_TRAY_LEFT_CLICK_ACTION);
    set_combobox_items(
        action_editor,
        &["None", "Show menu", "Edit settings", "Explore folder"],
    );
    set_combobox_selection(
        action_editor,
        match settings.tray_left_click_action {
            None => 0,
            Some(TrayClickAction::ShowMenu) => 1,
            Some(TrayClickAction::EditSettings) => 2,
            Some(TrayClickAction::ExploreFolder) => 3,
        },
    );
}

pub(crate) fn get_settings_window_data(window: HWND) -> AppSettings {
    let shortcuts_root_paths = get_text(get_control(window, ID_SHORTCUT_FOLDERS))
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .collect();

    let show_shortcut_icons = get_checkbox_checked(get_control(window, ID_SHOW_ICONS));

    let tray_left_click_action =
        match get_combobox_selection(get_control(window, ID_TRAY_LEFT_CLICK_ACTION)) {
            1 => Some(TrayClickAction::ShowMenu),
            2 => Some(TrayClickAction::EditSettings),
            3 => Some(TrayClickAction::ExploreFolder),
            _ => None,
        };

    AppSettings {
        shortcuts_root_paths,
        show_shortcut_icons,
        tray_left_click_action,
    }
}

pub(crate) fn create_settings_window(wnd_proc: WNDPROC) -> HWND {
    let window = create_window(
        "LnkMenuMain",
        get_module(),
        wnd_proc,
        "Shortcuts menu settings",
        1000,
        500,
        W_WIDTH,
        W_HEIGHT,
    );
    create_controls(window);
    layout_window(window);
    window
}

fn create_controls(window: HWND) {
    create_label(window, ID_PATHS_TITLE, "Shortcut directories:");
    create_textedit(window, ID_SHORTCUT_FOLDERS, "");
    create_checkbox(window, ID_SHOW_ICONS, "Show shortcut icons");
    create_label(window, ID_ACTION_TITLE, "Tray left-click action:");
    create_combobox(window, ID_TRAY_LEFT_CLICK_ACTION);
    create_button(window, ID_SAVE_SETTINGS, "Save");
    create_button(window, ID_CANCEL_EDIT_SETTINGS, "Cancel");
}

fn layout_window(window: HWND) {
    layout_children(10, |bulk| {
        let metrics = get_system_metrics();
        let space: i32 = 4;
        let left: i32 = 12;
        let width: i32 = (W_WIDTH - 48) as i32;
        let height: i32 = metrics.iCaptionHeight;
        let mut top: i32 = 12;

        layout(
            bulk,
            get_control(window, ID_PATHS_TITLE),
            left,
            top,
            width,
            height,
        );
        top += height + space;

        let paths_height = 130;
        layout(
            bulk,
            get_control(window, ID_SHORTCUT_FOLDERS),
            left,
            top,
            width,
            paths_height,
        );
        top += paths_height + space;

        layout(
            bulk,
            get_control(window, ID_SHOW_ICONS),
            left,
            top,
            width,
            height,
        );
        top += height + space;

        layout(
            bulk,
            get_control(window, ID_ACTION_TITLE),
            left,
            top,
            width,
            height,
        );
        top += height + space;

        layout(
            bulk,
            get_control(window, ID_TRAY_LEFT_CLICK_ACTION),
            left,
            top,
            width,
            height,
        );
        top += height + space * 4;

        let b_height = 40;
        let b_width = 100;
        let b2_left = width + left - b_width;
        let b1_left = b2_left - b_width - space;

        layout(
            bulk,
            get_control(window, ID_SAVE_SETTINGS),
            b1_left,
            top,
            b_width,
            b_height,
        );
        layout(
            bulk,
            get_control(window, ID_CANCEL_EDIT_SETTINGS),
            b2_left,
            top,
            b_width,
            b_height,
        );
    });
}
