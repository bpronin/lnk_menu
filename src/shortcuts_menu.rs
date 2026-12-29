use crate::shortcut::{get_folder_bitmap, get_shortcut_bitmap};
use crate::safe_win::menu;
use crate::safe_win::menu::set_menu_item_enabled;
use crate::safe_win::window::{send_message, shell_execute};
use crate::{ID_EDIT_SETTINGS, ID_QUIT};
use menu::{
    add_menu_item, add_menu_separator, create_menu, destroy_menu, set_menu_item_icon, show_menu,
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

struct MenuState {
    shortcut_commands: HashMap<u32, PathBuf>,
    icon_bitmaps: Vec<HBITMAP>,
    show_icons: bool,
    show_empty_folders: bool,
}

impl Drop for MenuState {
    fn drop(&mut self) {
        for mut bitmap in self.icon_bitmaps.drain(..) {
            unsafe { bitmap.free() }
        }
    }
}

pub(crate) fn show_shortcuts_menu(
    window: HWND,
    shortcuts_paths: &[PathBuf],
    show_icons: bool,
    show_empty_folders: bool,
) {
    let mut state = MenuState {
        shortcut_commands: Default::default(),
        icon_bitmaps: Default::default(),
        show_icons,
        show_empty_folders,
    };
    let menu = create_shortcuts_menu(shortcuts_paths, &mut state);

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

fn create_shortcuts_menu(paths: &[PathBuf], state: &mut MenuState) -> HMENU {
    let menu = create_menu();

    let mut next_id = ID_MENU_SHORTCUT_START;
    for path in paths {
        add_shortcut_items(menu, path, state, &mut next_id);
        add_menu_separator(menu);
    }
    add_menu_item(menu, ID_MENU_EDIT_SETTINGS, "Settings", false);
    add_menu_item(menu, ID_MENU_EXIT, "Exit", false);

    menu
}

fn add_shortcut_items(menu: HMENU, path: &Path, state: &mut MenuState, next_id: &mut u32) -> usize {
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

        if add_shortcut_items(sub_menu, &sub_dir, state, next_id) > 0 {
            add_menu_item(menu, sub_item_id, &title, true);
            set_folder_item_icon(menu, sub_item_id, sub_dir, state);
        } else {
            destroy_menu(sub_menu);
            if state.show_empty_folders {
                add_menu_item(menu, sub_item_id, &title, false);
                set_menu_item_enabled(menu, sub_item_id, false);
                set_folder_item_icon(menu, sub_item_id, sub_dir, state);
            }
        }

        added_count += 1;
    }

    /* Then *.lnk shortcuts */
    for lnk in lnk_files {
        let title = lnk.file_stem().unwrap_or_default().to_string_lossy();

        let item_id = *next_id;
        *next_id += 1;

        add_menu_item(menu, item_id, &title, false);

        state.shortcut_commands.insert(item_id, lnk.clone());
        added_count += 1;

        set_shortcut_item_icon(menu, item_id, &lnk, state);
    }

    added_count
}

fn set_shortcut_item_icon(menu: HMENU, item_id: u32, path: &PathBuf, state: &mut MenuState) {
    if state.show_icons {
        if let Some(bitmap) = get_shortcut_bitmap(&path) {
            set_menu_item_icon(menu, item_id, bitmap);
            state.icon_bitmaps.push(bitmap);
        }
    }
}

fn set_folder_item_icon(menu: HMENU, id: u32, path: PathBuf, state: &mut MenuState) {
    if state.show_icons {
        if let Some(bitmap) = get_folder_bitmap(&path) {
            set_menu_item_icon(menu, id, bitmap);
            state.icon_bitmaps.push(bitmap);
        }
    }
}
