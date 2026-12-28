use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    BeginDeferWindowPos, DeferWindowPos, EndDeferWindowPos, GWL_EXSTYLE, GWL_STYLE, GetMenu,
    GetWindowLongW, GetWindowRect, HDWP, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SetWindowPos, WINDOW_EX_STYLE, WINDOW_STYLE,
};

pub fn place<T0: Into<i32>, T1: Into<i32>, T2: Into<i32>, T3: Into<i32>>(
    bulk: &mut HDWP,
    control: HWND,
    left: T0,
    top: T1,
    width: T2,
    height: T3,
) {
    unsafe {
        let old_hdwp = *bulk;
        let new_hdwp = DeferWindowPos(
            old_hdwp,
            control,
            None,
            left.into(),
            top.into(),
            width.into(),
            height.into(),
            SWP_NOZORDER | SWP_NOACTIVATE, // Keeps current Z-order and focus state
        )
        .unwrap();
        *bulk = new_hdwp;
    }
}

pub fn layout_children<F>(controls_count: usize, layout_action: F)
where
    F: FnOnce(&mut HDWP),
{
    unsafe {
        if let Ok(mut bulk) = BeginDeferWindowPos(controls_count as i32) {
            layout_action(&mut bulk);
            EndDeferWindowPos(bulk).unwrap();
        };
    }
}

pub fn move_window(window: HWND, left: i32, top: i32) {
    unsafe {
        SetWindowPos(
            window,
            None,
            left,
            top,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
        .unwrap();
    }
}

pub fn center_window(window: HWND) {
    let rect = window_rect(window);
    let win_width = rect.right - rect.left;
    let win_height = rect.bottom - rect.top;

    // Вычисляем центр рабочей области (rcWork исключает панель задач)
    let work_area = monitor(window).rcWork;
    let work_width = work_area.right - work_area.left;
    let work_height = work_area.bottom - work_area.top;

    let left = work_area.left + (work_width - win_width) / 2;
    let top = work_area.top + (work_height - win_height) / 2;

    move_window(window, left, top);
}

pub fn resize_window(window: HWND, width: i32, height: i32) {
    unsafe {
        SetWindowPos(
            window,
            None,
            0,
            0,
            width,
            height,
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
        .unwrap();
    }
}

pub fn resize_window_client(
    window: HWND,
    client_width: i32,
    client_height: i32,
) -> windows::core::Result<()> {
    let mut client_rect = RECT {
        left: 0,
        top: 0,
        right: client_width,
        bottom: client_height,
    };

    unsafe {
        // Получаем стили окна, наличие меню и DPI текущего монитора
        let style = WINDOW_STYLE(GetWindowLongW(window, GWL_STYLE) as u32);
        let ex_style = WINDOW_EX_STYLE(GetWindowLongW(window, GWL_EXSTYLE) as u32);
        let has_menu = !GetMenu(window).is_invalid();
        let dpi = GetDpiForWindow(window);

        // Расширяем RECT до полных внешних размеров окна (добавляются рамки, заголовок и меню)
        AdjustWindowRectExForDpi(&mut client_rect, style, has_menu, ex_style, dpi)?;
    }

    resize_window(
        window,
        client_rect.right - client_rect.left,
        client_rect.bottom - client_rect.top,
    );

    Ok(())
}

fn monitor(window: HWND) -> MONITORINFO {
    unsafe {
        let monitor = MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };

        GetMonitorInfoW(monitor, &mut mi).unwrap();
        mi
    }
}

fn window_rect(window: HWND) -> RECT {
    let mut window_rect = RECT::default();
    unsafe {
        GetWindowRect(window, &mut window_rect).unwrap();
    }
    window_rect
}
