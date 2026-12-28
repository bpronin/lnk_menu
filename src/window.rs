use windows::Win32::Foundation::{HMODULE, HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::{COLOR_WINDOW, CreateFontIndirectW, HBRUSH, HFONT};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::Controls::{
    ICC_WIN95_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx, VSCLASS_BUTTON,
    VSCLASS_COMBOBOX, VSCLASS_EDIT, VSCLASS_STATIC,
};
use windows::Win32::UI::WindowsAndMessaging::{
    BM_GETCHECK, BM_SETCHECK, BS_AUTOCHECKBOX, BeginDeferWindowPos, CB_ADDSTRING, CB_GETCURSEL,
    CB_RESETCONTENT, CB_SETCURSEL, CBS_DROPDOWNLIST, CS_HREDRAW, CS_VREDRAW, CreateWindowExW,
    DeferWindowPos, DestroyWindow, ES_AUTOHSCROLL, ES_MULTILINE, EndDeferWindowPos,
    EnumChildWindows, GetDlgItem, GetWindowTextLengthW, GetWindowTextW, HDWP, HMENU,
    MB_ICONWARNING, MB_OK, MessageBoxExW, NONCLIENTMETRICSW, RegisterClassW,
    SPI_GETNONCLIENTMETRICS, SW_HIDE, SW_SHOW, SWP_NOACTIVATE, SWP_NOZORDER, SendMessageW,
    SetWindowTextW, ShowWindow, SystemParametersInfoW, WINDOW_STYLE, WM_SETFONT, WNDCLASSW,
    WNDPROC, WS_BORDER, WS_CAPTION, WS_CHILD, WS_SYSMENU, WS_TABSTOP, WS_VISIBLE, WS_VSCROLL,
};
use windows::core::{BOOL, HSTRING, PCSTR, PCWSTR, w};

pub fn get_module() -> HMODULE {
    unsafe { GetModuleHandleW(None).unwrap_or_default() }
}

pub fn get_control(parent: HWND, id: usize) -> HWND {
    unsafe { GetDlgItem(Some(parent), id as i32).unwrap() }
}

pub fn create_window(
    class: &str,
    module: HMODULE,
    wnd_proc: WNDPROC,
    title: &str,
    left: i32,
    top: i32,
    width: u32,
    height: u32,
) -> HWND {
    unsafe {
        let window_class_name = HSTRING::from(class);
        let window_class = WNDCLASSW {
            hInstance: module.into(),
            lpszClassName: PCWSTR(window_class_name.as_ptr()),
            lpfnWndProc: wnd_proc,
            style: CS_HREDRAW | CS_VREDRAW,
            // hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            // hbrBackground: HBRUSH(GetStockObject(WHITE_BRUSH).0),
            hbrBackground: HBRUSH(COLOR_WINDOW.0 as _),
            ..Default::default()
        };

        RegisterClassW(&window_class);

        CreateWindowExW(
            Default::default(),
            window_class.lpszClassName,
            &HSTRING::from(title),
            WS_CAPTION | WS_SYSMENU,
            left,
            top,
            width as i32,
            height as i32,
            None,
            None,
            Some(module.into()),
            None,
        )
        .unwrap()
    }
}

fn create_control(parent: HWND, class: PCWSTR, style: WINDOW_STYLE, text: &str, id: usize) -> HWND {
    unsafe {
        CreateWindowExW(
            Default::default(),
            class,
            &HSTRING::from(text),
            WS_CHILD | WS_VISIBLE | style,
            0,
            0,
            0,
            0,
            Some(parent),
            Some(HMENU(id as *mut _)),
            None,
            None,
        )
        .unwrap()
    }
}

pub fn create_button(parent: HWND, id: usize, text: &str) -> HWND {
    create_control(parent, VSCLASS_BUTTON, WS_TABSTOP, text, id)
}

pub fn create_textedit(parent: HWND, id: usize, text: &str) -> HWND {
    create_control(
        parent,
        VSCLASS_EDIT,
        WS_TABSTOP
            | WS_BORDER
            | WINDOW_STYLE(ES_MULTILINE as u32)
            | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
        text,
        id,
    )
}

pub fn create_checkbox(parent: HWND, id: usize, text: &str) -> HWND {
    create_control(
        parent,
        VSCLASS_BUTTON,
        WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        text,
        id,
    )
}

pub fn create_combobox(parent: HWND, id: usize) -> HWND {
    create_control(
        parent,
        VSCLASS_COMBOBOX,
        WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
        "",
        id,
    )
}

pub fn create_label(parent: HWND, id: usize, text: &str) -> HWND {
    create_control(parent, VSCLASS_STATIC, Default::default(), text, id)
}

pub fn get_text(control: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(control) as usize;
        let mut buffer = vec![0u16; len + 1];

        let len = GetWindowTextW(control, &mut buffer) as usize;
        String::from_utf16_lossy(&buffer[..len])
    }
}

pub fn set_text(control: HWND, text: &str) {
    unsafe {
        SetWindowTextW(control, &HSTRING::from(text)).unwrap();
    }
}

pub fn get_checkbox_checked(checkbox: HWND) -> bool {
    send_message(checkbox, BM_GETCHECK, None, None) == 1
}

pub fn set_checkbox_checked(checkbox: HWND, checked: bool) {
    send_message(
        checkbox,
        BM_SETCHECK,
        Some(if checked { 1 } else { 0 }),
        None,
    );
}

pub fn set_combobox_items(combobox: HWND, items: &[&str]) {
    send_message(combobox, CB_RESETCONTENT, None, None);
    for item in items {
        let hs = HSTRING::from(*item);
        send_message(combobox, CB_ADDSTRING, Some(0), Some(hs.as_ptr() as isize));
    }
}

pub fn get_combobox_selection(combobox: HWND) -> usize {
    send_message(combobox, CB_GETCURSEL, None, None) as usize
}

pub fn set_combobox_selection(combobox: HWND, index: usize) {
    send_message(combobox, CB_SETCURSEL, Some(index), None);
}

pub fn layout<T0: Into<i32>, T1: Into<i32>, T2: Into<i32>, T3: Into<i32>>(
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

pub fn show_window(window: HWND) {
    let _ = unsafe { ShowWindow(window, SW_SHOW) };
}

pub fn hide_window(window: HWND) {
    let _ = unsafe { ShowWindow(window, SW_HIDE) };
}

pub fn destroy_window(window: HWND) {
    unsafe { DestroyWindow(window) }.unwrap();
}

pub fn set_window_font(window: HWND, font: HFONT) {
    unsafe extern "system" fn enum_proc(hwnd: HWND, l_param: LPARAM) -> BOOL {
        let font = HFONT(l_param.0 as *mut _);
        set_font(hwnd, font);
        BOOL(1) // Continue enumeration
    }

    unsafe {
        let _ = EnumChildWindows(Some(window), Some(enum_proc), LPARAM(font.0 as isize));
    }
}

pub fn set_font(control: HWND, font: HFONT) {
    send_message(control, WM_SETFONT, Some(font.0 as usize), Some(1));
}

pub fn send_message(
    control: HWND,
    message: u32,
    w_param: Option<usize>,
    l_param: Option<isize>,
) -> isize {
    unsafe {
        let l_result = SendMessageW(control, message, w_param.map(WPARAM), l_param.map(LPARAM));
        l_result.0
    }
}

pub fn show_warning(window: HWND, text: &str) -> i32 {
    unsafe {
        let result = MessageBoxExW(
            Some(window),
            &HSTRING::from(text),
            w!("Waring"),
            MB_OK | MB_ICONWARNING,
            0,
        );
        result.0
    }
}

pub fn is_light_theme() -> bool {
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

pub fn init_common_controls() {
    let icc = INITCOMMONCONTROLSEX {
        dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_WIN95_CLASSES,
    };

    unsafe { InitCommonControlsEx(&icc).unwrap() }
}

pub fn enable_dark_mode_for_menus() {
    unsafe {
        if let Ok(ux_theme) = LoadLibraryW(w!("uxtheme.dll")) {
            /* 135 = SetPreferredAppMode(AllowDark = 1) */
            if let Some(proc) = GetProcAddress(ux_theme, PCSTR(135 as *const u8)) {
                let function: extern "system" fn(i32) -> i32 = std::mem::transmute(proc);
                function(1);
            }

            /* 136 = FlushMenuThemes() */
            if let Some(proc) = GetProcAddress(ux_theme, PCSTR(136 as *const u8)) {
                let function: extern "system" fn() = std::mem::transmute(proc);
                function();
            }
        }
    }
}

pub fn get_system_metrics() -> NONCLIENTMETRICSW {
    let mut metrics = NONCLIENTMETRICSW::default();
    metrics.cbSize = size_of::<NONCLIENTMETRICSW>() as u32;

    unsafe {
        SystemParametersInfoW(
            SPI_GETNONCLIENTMETRICS,
            metrics.cbSize,
            Some(&mut metrics as *mut _ as *mut _),
            Default::default(),
        )
        .unwrap();
    }

    metrics
}

pub fn create_system_font() -> HFONT {
    let metrics = get_system_metrics();
    unsafe { CreateFontIndirectW(&metrics.lfMessageFont) }
}
