use crate::shortcut::{get_folder_bitmap, get_shortcut_bitmap};
use crate::win_api::menu;
use crate::win_api::window::send_message;
use crate::win_api::window::shell_execute;
use crate::{ID_EDIT_SETTINGS, ID_QUIT};
use menu::{
    add_menu_item, add_menu_separator, create_menu, destroy_menu, set_menu_item_enabled,
    set_menu_item_icon, show_menu,
};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::HBITMAP;
use windows::Win32::UI::WindowsAndMessaging::{HMENU, WM_COMMAND};
use windows::core::Free;

const ID_MENU_EXIT: u32 = 2000;
const ID_MENU_EDIT_SETTINGS: u32 = 2001;
const ID_MENU_SHORTCUT_START: u32 = 3000;

#[derive(Default)]
struct MenuState {
    shortcut_commands: HashMap<u32, PathBuf>,
    icon_bitmaps: Vec<HBITMAP>,
}

impl Drop for MenuState {
    fn drop(&mut self) {
        for mut bitmap in self.icon_bitmaps.drain(..) {
            unsafe { bitmap.free() }
        }
    }
}

pub(crate) fn show_shortcuts_menu(window: HWND, shortcuts_paths: &[PathBuf], show_icons: bool) {
    let mut state = MenuState::default();
    let menu = create_shortcuts_menu(shortcuts_paths, show_icons, &mut state);

    let selected_id = show_menu(menu, window);
    destroy_menu(menu);

    if selected_id == ID_MENU_EDIT_SETTINGS {
        send_message(window, WM_COMMAND, Some(ID_EDIT_SETTINGS), None);
    } else if selected_id == ID_MENU_EXIT {
        send_message(window, WM_COMMAND, Some(ID_QUIT), None);
    } else if let Some(command) = state.shortcut_commands.get(&selected_id) {
        shell_execute(window, "open", command);
    }
}

pub(crate) fn show_explore_roots_menu(window: HWND, shortcuts_paths: &[PathBuf]) {
    let mut folders: HashMap<u32, PathBuf> = HashMap::new();
    let menu = create_explore_menu(shortcuts_paths, &mut folders);

    let selected_id = show_menu(menu, window);
    destroy_menu(menu);

    if selected_id == ID_MENU_EDIT_SETTINGS {
        send_message(window, WM_COMMAND, Some(ID_EDIT_SETTINGS), None);
    } else if selected_id == ID_MENU_EXIT {
        send_message(window, WM_COMMAND, Some(ID_QUIT), None);
    } else if let Some(folder) = folders.get(&selected_id) {
        shell_execute(window, "explore", folder);
    }
}

fn create_explore_menu(paths: &[PathBuf], folders: &mut HashMap<u32, PathBuf>) -> HMENU {
    let menu = create_menu();

    for (ix, path) in paths.iter().enumerate() {
        let id = ID_MENU_SHORTCUT_START + ix as u32;
        let title = format!("Explore: {}", path.display());
        add_menu_item(menu, id, &title, false);

        folders.insert(id, path.clone());
    }

    add_menu_separator(menu);
    add_menu_item(menu, ID_MENU_EDIT_SETTINGS, "Settings", false);
    add_menu_item(menu, ID_MENU_EXIT, "Exit", false);

    menu
}

fn create_shortcuts_menu(paths: &[PathBuf], show_icons: bool, state: &mut MenuState) -> HMENU {
    let menu = create_menu();

    let mut next_id = ID_MENU_SHORTCUT_START;
    for path in paths {
        add_shortcut_items(menu, path, show_icons, state, &mut next_id);
        add_menu_separator(menu);
    }
    add_menu_item(menu, ID_MENU_EDIT_SETTINGS, "Settings", false);
    add_menu_item(menu, ID_MENU_EXIT, "Exit", false);

    menu
}

fn add_shortcut_items(
    menu: HMENU,
    path: &Path,
    show_icons: bool,
    state: &mut MenuState,
    next_id: &mut u32,
) -> usize {
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };

    let mut added_count = 0;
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

    /* Folders first */
    for sub_dir in sub_dirs {
        let sub_menu = create_menu();
        let sub_item_id = sub_menu.0 as u32;
        let title = sub_dir.file_name().unwrap_or_default().to_string_lossy();

        if add_shortcut_items(sub_menu, &sub_dir, show_icons, state, next_id) > 0 {
            add_menu_item(menu, sub_item_id, &title, true);
        } else {
            destroy_menu(sub_menu);
            add_menu_item(menu, sub_item_id, &title, false);
            set_menu_item_enabled(menu, sub_item_id, false);
        }

        if show_icons {
            if let Some(bitmap) = get_folder_bitmap(&sub_dir) {
                set_menu_item_icon(menu, sub_item_id, bitmap);
                state.icon_bitmaps.push(bitmap);
            }
        }

        added_count += 1;
    }

    /* Then *.lnk shortcuts */
    for lnk in lnk_files {
        let title = lnk.file_stem().unwrap_or_default().to_string_lossy();

        let current_id = *next_id;
        *next_id += 1;

        add_menu_item(menu, current_id, &title, false);

        state.shortcut_commands.insert(current_id, lnk.clone());
        added_count += 1;

        if show_icons {
            if let Some(bitmap) = get_shortcut_bitmap(&lnk) {
                set_menu_item_icon(menu, current_id, bitmap);
                state.icon_bitmaps.push(bitmap);
            }
        }
    }

    added_count
}
