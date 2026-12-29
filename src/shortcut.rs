use WindowsAndMessaging::{DI_NORMAL, DrawIconEx};
use std::path::Path;
use std::ptr;
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection, CreateSolidBrush,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, FillRect, GetDC, HBITMAP, HGDIOBJ, ReleaseDC,
    SelectObject,
};
use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CoCreateInstance, IPersistFile, STGM_READ,
};
use windows::Win32::UI::Shell::{
    ExtractIconExW, IShellLinkW, SHFILEINFOW, SHGFI_ICON, SHGFI_SMALLICON, SHGetFileInfoW,
    SLGP_RAWPATH, ShellLink,
};
use windows::Win32::UI::WindowsAndMessaging;
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, HICON};
use windows::core::{HSTRING, Interface, PCWSTR};

const MAX_PATH: usize = 32768;

pub(crate) fn get_shortcut_bitmap(path: &Path) -> Option<HBITMAP> {
    unsafe {
        let link = load_shortcut(&path).unwrap();

        let Some(icon) = extract_explicit_icon(&link).or(extract_target_icon(&link)) else {
            return None;
        };

        let bitmap = get_icon_bitmap(icon);

        let _ = DestroyIcon(icon);

        bitmap
    }
}

pub(crate) fn get_folder_bitmap(path: &Path) -> Option<HBITMAP> {
    unsafe {
        let Some(icon) = extract_folder_icon(path) else {
            return None;
        };

        let bitmap = get_icon_bitmap(icon);

        let _ = DestroyIcon(icon);

        bitmap
    }
}

fn load_shortcut(path: &Path) -> windows::core::Result<IShellLinkW> {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        let persist: IPersistFile = link.cast()?;
        persist.Load(&HSTRING::from(path), STGM_READ)?;

        Ok(link)
    }
}

/// Converts HICON to 32-bit ARGB HBITMAP.
fn get_icon_bitmap(icon: HICON) -> Option<HBITMAP> {
    let size = 24;
    unsafe {
        let mut bmi: BITMAPINFO = Default::default();
        bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = size;
        bmi.bmiHeader.biHeight = -size;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB.0;

        let hdc_screen = GetDC(None);
        if hdc_screen.is_invalid() {
            return None;
        }

        let hdc_mem = CreateCompatibleDC(Some(hdc_screen));

        let mut bits: *mut std::ffi::c_void = ptr::null_mut();

        let hbm = CreateDIBSection(Some(hdc_screen), &bmi, DIB_RGB_COLORS, &mut bits, None, 0).ok();

        let Some(hbm) = hbm else {
            let _ = DeleteDC(hdc_mem);
            ReleaseDC(None, hdc_screen);
            return None;
        };

        let old_obj = SelectObject(hdc_mem, HGDIOBJ(hbm.0));

        let brush = CreateSolidBrush(COLORREF(0));

        let rect = RECT {
            left: 0,
            top: 0,
            right: size,
            bottom: size,
        };

        FillRect(hdc_mem, &rect, brush);

        let _ = DeleteObject(HGDIOBJ(brush.0));
        let _ = DrawIconEx(hdc_mem, 0, 0, icon, size, size, 0, None, DI_NORMAL);

        SelectObject(hdc_mem, old_obj);

        let _ = DeleteDC(hdc_mem);
        ReleaseDC(None, hdc_screen);

        Some(hbm)
    }
}

fn extract_explicit_icon(link: &IShellLinkW) -> Option<HICON> {
    unsafe {
        let mut path = vec![0u16; MAX_PATH];
        let mut icon_index = 0;

        link.GetIconLocation(&mut path, &mut icon_index).unwrap();

        let mut h_icon = HICON::default();
        let count = ExtractIconExW(
            PCWSTR(path.as_ptr()),
            icon_index,
            None,
            Some(&mut h_icon),
            1,
        );

        if count == 0 || h_icon.is_invalid() {
            return None;
        }

        Some(h_icon)
    }
}

fn extract_target_icon(link: &IShellLinkW) -> Option<HICON> {
    unsafe {
        let mut path = vec![0u16; MAX_PATH];

        link.GetPath(&mut path, ptr::null_mut(), SLGP_RAWPATH.0 as u32)
            .unwrap();

        let mut sfi = SHFILEINFOW::default();

        let result = SHGetFileInfoW(
            PCWSTR(path.as_ptr()),
            FILE_ATTRIBUTE_NORMAL,
            Some(&mut sfi),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_SMALLICON,
        );

        if result == 0 || sfi.hIcon.is_invalid() {
            return None;
        }

        Some(sfi.hIcon)
    }
}

fn extract_folder_icon(path: &Path) -> Option<HICON> {
    unsafe {
        let mut sfi = SHFILEINFOW::default();

        let res = SHGetFileInfoW(
            &HSTRING::from(path),
            FILE_ATTRIBUTE_DIRECTORY,
            Some(&mut sfi),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_SMALLICON,
        );

        if res == 0 || sfi.hIcon.is_invalid() {
            return None;
        }

        Some(sfi.hIcon)
    }
}
