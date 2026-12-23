use std::ffi::OsStr;
use std::fs::create_dir_all;
use std::mem::zeroed;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use windows::Win32::Foundation::{COLORREF, HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection, CreateSolidBrush,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, FillRect, GetDC, HBITMAP, HGDIOBJ, ReleaseDC,
    SelectObject,
};
use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::Controls::{ICC_WIN95_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx};
use windows::Win32::UI::Shell::{
    SHFILEINFOW, SHGFI_ICON, SHGFI_SMALLICON, SHGetFileInfoW, ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, DestroyIcon, HICON, ICONINFO, PostQuitMessage, SW_SHOWNORMAL,
};
use windows::core::{PCSTR, PCWSTR, w};

pub(crate) fn w_string<S: AsRef<str>>(s: S) -> Vec<u16> {
    OsStr::new(s.as_ref())
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn to_w_path(path: &Path) -> Vec<u16> {
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

pub(crate) fn create_dir_recursively<P: AsRef<Path>>(path: P) {
    let _ = create_dir_all(path);
}

pub(crate) fn shell_execute(window: HWND, command: &str, file: impl AsRef<Path>) {
    let file = to_w_path(file.as_ref());
    unsafe {
        ShellExecuteW(
            Some(window),
            PCWSTR(w_string(command).as_ptr()),
            PCWSTR(file.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

/// Проверяет, включена ли светлая тема панели задач Windows 11
pub(crate) fn is_windows_taskbar_light() -> bool {
    let mut data: u32 = 0;
    let mut size: u32 = size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut data as *mut _ as *mut _),
            Some(&mut size),
        )
    };
    status.is_ok() && data == 1
}

/// Программно рисует 32x32 монохромную иконку "гамбургер" с прозрачным фоном
pub(crate) fn create_hamburger_icon(is_light_taskbar: bool) -> HICON {
    unsafe {
        const SIZE: i32 = 32;
        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = SIZE;
        bmi.bmiHeader.biHeight = -SIZE; // Top-down DIB
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB.0;

        let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
        let hdc = GetDC(None);
        let hbm_color =
            CreateDIBSection(Some(hdc), &bmi, DIB_RGB_COLORS, &mut bits, None, 0).unwrap();

        let hbm_mask = CreateDIBSection(
            Some(hdc),
            &bmi,
            DIB_RGB_COLORS,
            &mut std::ptr::null_mut(),
            None,
            0,
        )
        .unwrap();

        ReleaseDC(None, hdc);

        if !bits.is_null() {
            let pixels = std::slice::from_raw_parts_mut(bits as *mut u32, (SIZE * SIZE) as usize);
            // Формат BGRA (в u32 little-endian: 0xAARRGGBB)
            let color: u32 = if is_light_taskbar {
                0xFF181818
            } else {
                0xFFFFFFFF
            };

            // Рисуем 3 горизонтальные полоски с закругленными краями (сглаживание по краям)
            let y_bars = [7.0_f32, 14.5_f32, 22.0_f32];
            let bar_half_h = 1.5_f32;
            let x_start = 5.0_f32;
            let x_end = 26.0_f32;

            for y in 0..SIZE {
                for x in 0..SIZE {
                    let fx = x as f32;
                    let fy = y as f32;
                    let mut alpha = 0.0_f32;

                    for &by in &y_bars {
                        // Расстояние до капсулы (отрезка)
                        let clamped_x = fx.clamp(x_start, x_end);
                        let dx = fx - clamped_x;
                        let dy = fy - by;
                        let dist = (dx * dx + dy * dy).sqrt();
                        let a = (bar_half_h + 0.6 - dist).clamp(0.0, 1.0);
                        if a > alpha {
                            alpha = a;
                        }
                    }

                    if alpha > 0.0 {
                        let a_byte = (alpha * 255.0) as u32;
                        let rgb = color & 0x00FFFFFF;
                        pixels[(y * SIZE + x) as usize] = (a_byte << 24) | rgb;
                    }
                }
            }
        }

        let icon_info = ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: hbm_mask,
            hbmColor: hbm_color,
        };

        let icon = CreateIconIndirect(&icon_info).unwrap_or_default();
        let _ = DeleteObject(HGDIOBJ(hbm_color.0));
        let _ = DeleteObject(HGDIOBJ(hbm_mask.0));
        icon
    }
}

/// Извлекает 16x16 иконку ярлыка и конвертирует её в HBITMAP с прозрачностью для меню Win32
pub(crate) fn get_shortcut_bitmap(path: &Path) -> Option<HBITMAP> {
    unsafe {
        let mut sfi: SHFILEINFOW = zeroed();

        let s = path.to_str()?;
        let res = SHGetFileInfoW(
            PCWSTR(w_string(s).as_ptr()),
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

        let _ = windows::Win32::UI::WindowsAndMessaging::DrawIconEx(
            hdc_mem,
            0,
            0,
            sfi.hIcon,
            size,
            size,
            0,
            None,
            windows::Win32::UI::WindowsAndMessaging::DI_NORMAL,
        );

        SelectObject(hdc_mem, old_obj);
        let _ = DeleteDC(hdc_mem);
        ReleaseDC(None, hdc_screen);
        let _ = DestroyIcon(sfi.hIcon);

        Some(hbm)
    }
}

pub(crate) fn exit_application() {
    unsafe { PostQuitMessage(0) };
}

pub fn init_common_controls() {
    let icc = INITCOMMONCONTROLSEX {
        dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_WIN95_CLASSES,
    };

    unsafe { InitCommonControlsEx(&icc).unwrap() }
}

/// Включает поддержку темной темы для стандартных Win32 контекстных меню в Windows 10/11
pub(crate) fn enable_dark_mode_for_menus() {
    unsafe {
        if let Ok(ux_theme) = LoadLibraryW(w!("uxtheme.dll")) {
            /* Ординал 135 — SetPreferredAppMode(AllowDark = 1) */
            if let Some(proc) = GetProcAddress(ux_theme, PCSTR(135 as *const u8)) {
                let function: extern "system" fn(i32) -> i32 = std::mem::transmute(proc);
                function(1);
            }

            /* Ординал 136 — FlushMenuThemes() */
            if let Some(proc) = GetProcAddress(ux_theme, PCSTR(136 as *const u8)) {
                let function: extern "system" fn() = std::mem::transmute(proc);
                function();
            }
        }
    }
}
