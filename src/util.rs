use std::fs::create_dir_all;
use std::path::Path;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateDIBSection, DIB_RGB_COLORS, DeleteObject, GetDC,
    HGDIOBJ, ReleaseDC,
};
use windows::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, HICON, ICONINFO};

pub(crate) fn create_dir_recursively<P: AsRef<Path>>(path: P) {
    let _ = create_dir_all(path);
}

/// Программно рисует 32x32 монохромную иконку "гамбургер" с прозрачным фоном
pub(crate) fn create_hamburger_icon(is_light_taskbar: bool) -> HICON {
    unsafe {
        const SIZE: i32 = 32;

        let mut bmi = BITMAPINFO::default();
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
