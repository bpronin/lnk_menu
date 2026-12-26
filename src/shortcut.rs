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
