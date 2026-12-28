use crate::settings::{AppSettings, TrayClickAction};
use crate::win_api::control::{
    create_button, create_checkbox, create_combobox, create_label, create_textedit,
    get_checkbox_checked, get_combobox_selection, get_control, get_text, set_checkbox_checked,
    set_combobox_items, set_combobox_selection, set_text,
};
use crate::win_api::layout::{center_window, layout_children, place, resize_window_client};
use crate::win_api::window::{create_window, get_system_metrics};
use crate::{
    ID_ACTION_TITLE, ID_CANCEL_EDIT_SETTINGS, ID_PATHS_TITLE, ID_SAVE_SETTINGS,
    ID_SHORTCUT_FOLDERS, ID_SHOW_EMPTY_FOLDERS, ID_SHOW_ICONS, ID_TRAY_LEFT_CLICK_ACTION,
};
use std::path::PathBuf;
use windows::Win32::Foundation::{HMODULE, HWND};

pub(crate) fn create_settings_window(module: HMODULE, class: &str) -> HWND {
    let window = create_window(module, class, "Shortcuts menu settings");
    create_controls(window);
    layout_window(window);
    center_window(window);

    window
}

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
        settings.show_icons,
    );

    set_checkbox_checked(
        get_control(window, ID_SHOW_EMPTY_FOLDERS),
        settings.show_empty_folders,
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
    let show_empty_folders = get_checkbox_checked(get_control(window, ID_SHOW_EMPTY_FOLDERS));

    let tray_left_click_action =
        match get_combobox_selection(get_control(window, ID_TRAY_LEFT_CLICK_ACTION)) {
            1 => Some(TrayClickAction::ShowMenu),
            2 => Some(TrayClickAction::EditSettings),
            3 => Some(TrayClickAction::ExploreFolder),
            _ => None,
        };

    AppSettings {
        shortcuts_root_paths,
        show_icons: show_shortcut_icons,
        tray_left_click_action,
        show_empty_folders,
    }
}

fn create_controls(window: HWND) {
    create_label(window, ID_PATHS_TITLE, "Shortcut directories:");
    create_textedit(window, ID_SHORTCUT_FOLDERS, "");
    create_checkbox(window, ID_SHOW_ICONS, "Show shortcut icons");
    create_checkbox(window, ID_SHOW_EMPTY_FOLDERS, "Show empty folders");
    create_label(window, ID_ACTION_TITLE, "Tray left-click action:");
    create_combobox(window, ID_TRAY_LEFT_CLICK_ACTION);
    create_button(window, ID_SAVE_SETTINGS, "Save");
    create_button(window, ID_CANCEL_EDIT_SETTINGS, "Cancel");
}

fn layout_window(window: HWND) {
    let metrics = get_system_metrics();
    let width = 600;
    let h_border = 12;
    let v_border = 12;
    let left = h_border;
    let height = metrics.iCaptionHeight;
    let space = 4;
    let mut top = v_border;

    layout_children(10, |bulk| {
        place(
            bulk,
            get_control(window, ID_PATHS_TITLE),
            left,
            top,
            width,
            height,
        );
        top += height + space;

        let paths_height = 130;
        place(
            bulk,
            get_control(window, ID_SHORTCUT_FOLDERS),
            left,
            top,
            width,
            paths_height,
        );
        top += paths_height + space;

        place(
            bulk,
            get_control(window, ID_SHOW_ICONS),
            left,
            top,
            width,
            height,
        );
        top += height + space;

        place(
            bulk,
            get_control(window, ID_SHOW_EMPTY_FOLDERS),
            left,
            top,
            width,
            height,
        );
        top += height + space;

        place(
            bulk,
            get_control(window, ID_ACTION_TITLE),
            left,
            top,
            width,
            height,
        );
        top += height + space;

        place(
            bulk,
            get_control(window, ID_TRAY_LEFT_CLICK_ACTION),
            left,
            top,
            width,
            height,
        );

        let b_space = space * 3;
        top += height + b_space;

        let b_height = 40;
        let b_width = 100;
        let b2_left = width + left - b_width;
        let b1_left = b2_left - b_width - space;

        place(
            bulk,
            get_control(window, ID_SAVE_SETTINGS),
            b1_left,
            top,
            b_width,
            b_height,
        );

        place(
            bulk,
            get_control(window, ID_CANCEL_EDIT_SETTINGS),
            b2_left,
            top,
            b_width,
            b_height,
        );
        top += b_height + b_space;
    });

    resize_window_client(window, width + h_border * 2, top).unwrap();
}
