use WindowsAndMessaging::{DI_NORMAL, DrawIconEx};
use std::mem::zeroed;
use std::path::Path;
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection, CreateSolidBrush,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, FillRect, GetDC, HBITMAP, HGDIOBJ, ReleaseDC,
    SelectObject,
};
use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
use windows::Win32::UI::Shell::{SHFILEINFOW, SHGFI_ICON, SHGFI_SMALLICON, SHGetFileInfoW};
use windows::Win32::UI::WindowsAndMessaging;
use windows::Win32::UI::WindowsAndMessaging::DestroyIcon;
use windows::core::HSTRING;

// pub(crate) struct ShortcutItem {
//     title: String,
//     icon: String,
//     command: String,
//     leafs: Vec<ShortcutItem>,
// }
//
// pub(crate) fn collect_shortcuts(root_path: &Path) -> Vec<ShortcutItem> {
//     let items = vec![];
//
//     items
//     // let menu = create_menu();
//     // let mut next_item_id = ID_MENU_SHORTCUT_START;
//     // let items_added = populate_shortcuts_menu(
//     //     menu,
//     //     shortcuts_path,
//     //     show_icons,
//     //     &mut menu_state,
//     //     &mut next_item_id,
//     // );
//     // if items_added > 0 {
//     //     add_menu_separator(menu);
//     // }
//     // add_menu_item(menu, ID_MENU_EXIT, "Exit", false);
//     //
//     // menu
// }

// /// Рекурсивно строит дерево из каталогов и файлов *.lnk
// fn populate_shortcuts_menu(
//     menu: HMENU,
//     shortcuts_path: &Path,
//     show_icons: bool,
//     menu_state: &mut MenuState,
//     next_id: &mut u32,
// ) -> usize {
//     let Ok(entries) = fs::read_dir(shortcuts_path) else {
//         return 0;
//     };
//
//     let mut items_added = 0;
//     let mut sub_dirs = Vec::new();
//     let mut lnk_files = Vec::new();
//
//     for entry in entries.flatten() {
//         let path = entry.path();
//         if path.is_dir() {
//             sub_dirs.push(path);
//         } else if path
//             .extension()
//             .and_then(|e| e.to_str())
//             .is_some_and(|e| e.eq_ignore_ascii_case("lnk"))
//         {
//             lnk_files.push(path);
//         }
//     }
//
//     sub_dirs.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
//     lnk_files.sort_by(|a, b| a.file_stem().cmp(&b.file_stem()));
//
//     /* Folders first */
//     for sub_dir in sub_dirs {
//         let sub_menu = create_menu();
//         let sub_item_id = sub_menu.0 as u32;
//         let title = sub_dir.file_name().unwrap_or_default().to_string_lossy();
//
//         if populate_shortcuts_menu(sub_menu, &sub_dir, show_icons, menu_state, next_id) > 0 {
//             add_menu_item(menu, sub_item_id, &title, true);
//         } else {
//             destroy_menu(sub_menu);
//             add_menu_item(menu, sub_item_id, &title, false);
//             set_menu_item_enabled(menu, sub_item_id, false);
//         }
//
//         items_added += 1;
//     }
//
//     /* Then *.lnk shortcuts */
//     for lnk in lnk_files {
//         let title = lnk.file_stem().unwrap_or_default().to_string_lossy();
//
//         let current_id = *next_id;
//         *next_id += 1;
//
//         add_menu_item(menu, current_id, &title, false);
//
//         menu_state.shortcut_commands.insert(current_id, lnk.clone());
//         items_added += 1;
//
//         if show_icons {
//             if let Some(bitmap) = get_shortcut_bitmap(&lnk) {
//                 set_menu_item_icon(menu, current_id, bitmap);
//                 menu_state.icon_bitmaps.push(bitmap);
//             }
//         }
//     }
//
//     items_added
// }

/// Извлекает 16x16 иконку ярлыка и конвертирует её в HBITMAP с прозрачностью для меню Win32
pub(crate) fn get_shortcut_bitmap(path: &Path) -> Option<HBITMAP> {
    unsafe {
        let mut sfi: SHFILEINFOW = zeroed();

        let res = SHGetFileInfoW(
            &HSTRING::from(path),
            FILE_ATTRIBUTE_NORMAL,
            Some(&mut sfi),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_SMALLICON,
        );

        if res == 0 || sfi.hIcon.is_invalid() {
            return None;
        }

        // Конвертируем HICON в 32-битный ARGB HBITMAP, чтобы Windows 11 рисовал прозрачность без черного фона
        let size = 24;
        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = size;
        bmi.bmiHeader.biHeight = -size;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB.0;

        let hdc_screen = GetDC(None);
        let hdc_mem = CreateCompatibleDC(Some(hdc_screen));
        let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
        let hbm =
            CreateDIBSection(Some(hdc_screen), &bmi, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;

        let old_obj = SelectObject(hdc_mem, HGDIOBJ(hbm.0));
        let brush = CreateSolidBrush(COLORREF(0x00000000));
        let rect = RECT {
            left: 0,
            top: 0,
            right: size,
            bottom: size,
        };
        FillRect(hdc_mem, &rect, brush);
        let _ = DeleteObject(HGDIOBJ(brush.0));

        let _ = DrawIconEx(hdc_mem, 0, 0, sfi.hIcon, size, size, 0, None, DI_NORMAL);

        SelectObject(hdc_mem, old_obj);
        let _ = DeleteDC(hdc_mem);
        ReleaseDC(None, hdc_screen);
        let _ = DestroyIcon(sfi.hIcon);

        Some(hbm)
    }
}
