use windows::Win32::Foundation::{HMODULE, HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::{CreateFontIndirectW, HFONT};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::Controls::{
    ICC_WIN95_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx, VSCLASS_BUTTON,
    VSCLASS_COMBOBOX, VSCLASS_EDIT, VSCLASS_STATIC,
};
use windows::Win32::UI::WindowsAndMessaging::{
    BS_AUTOCHECKBOX, CB_ADDSTRING, CBS_DROPDOWNLIST, CS_HREDRAW, CS_VREDRAW, CreateWindowExW,
    DestroyWindow, ES_AUTOHSCROLL, ES_MULTILINE, EnumChildWindows, GetDlgItem,
    GetWindowTextLengthW, GetWindowTextW, HMENU, NONCLIENTMETRICSW, RegisterClassW,
    SPI_GETNONCLIENTMETRICS, SW_HIDE, SW_SHOW, SWP_NOACTIVATE, SWP_NOZORDER, SendMessageW,
    SetWindowPos, SetWindowTextW, ShowWindow, SystemParametersInfoW, WINDOW_STYLE, WM_SETFONT,
    WNDCLASSW, WNDPROC, WS_BORDER, WS_CAPTION, WS_CHILD, WS_SYSMENU, WS_TABSTOP, WS_VISIBLE,
    WS_VSCROLL,
};
use windows::core::{BOOL, HSTRING, PCSTR, PCWSTR, w};

const W_WIDTH: u32 = 700;
const W_HEIGHT: u32 = 420;

const ID_PATHS: usize = 1001;
const ID_ICONS: usize = 1002;
const ID_ACTION: usize = 1003;
const ID_SAVE: usize = 1004;
const ID_CANCEL: usize = 1005;
const ID_PATHS_TITLE: usize = 1006;
const ID_ACTION_TITLE: usize = 1007;

pub fn create_settings_window(wnd_proc: WNDPROC) -> HWND {
    let window = create_window(
        "LnkMenuMain",
        get_module(),
        wnd_proc,
        "Shortcuts menu settings",
        1000,
        500,
        W_WIDTH,
        W_HEIGHT,
    );
    create_controls(window);
    layout_controls(window);
    window
}

fn create_controls(window: HWND) {
    create_label(window, ID_PATHS_TITLE, "Shortcut directories:");
    create_textedit(window, ID_PATHS, "");
    create_checkbox(window, ID_ICONS, "Show shortcut icons");
    create_label(window, ID_ACTION_TITLE, "Tray left-click action:");
    create_combobox(
        window,
        ID_ACTION,
        &["None", "Show menu", "Edit settings", "Explore folder"],
    );
    create_button(window, ID_SAVE, "Save");
    create_button(window, ID_CANCEL, "Cancel");
}

fn layout_controls(window: HWND) {
    let metrics = get_system_metrics();
    let space: i32 = 4;
    let left: i32 = 12;
    let width: i32 = (W_WIDTH - 48) as i32;
    let height: i32 = metrics.iCaptionHeight;
    let mut top: i32 = 12;

    set_bounds(
        get_control(window, ID_PATHS_TITLE),
        left,
        top,
        width,
        height,
    );
    top += height + space;

    let pe_height = 130;
    set_bounds(get_control(window, ID_PATHS), left, top, width, pe_height);
    top += pe_height + space;

    set_bounds(get_control(window, ID_ICONS), left, top, width, height);
    top += height + space;

    set_bounds(
        get_control(window, ID_ACTION_TITLE),
        left,
        top,
        width,
        height,
    );
    top += height + space;

    set_bounds(get_control(window, ID_ACTION), left, top, width, height);
    top += height + space * 4;

    let b_height = 40;
    let b_width = 100;
    let b2_left = width + left - b_width;
    let b1_left = b2_left - b_width - space;

    set_bounds(
        get_control(window, ID_SAVE),
        b1_left,
        top,
        b_width,
        b_height,
    );
    set_bounds(
        get_control(window, ID_CANCEL),
        b2_left,
        top,
        b_width,
        b_height,
    );
}

fn get_module() -> HMODULE {
    unsafe { GetModuleHandleW(None).unwrap_or_default() }
}

fn get_control(window: HWND, id: usize) -> HWND {
    unsafe { GetDlgItem(Some(window), id as i32).unwrap() }
}

fn create_window(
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

fn create_button(parent: HWND, id: usize, text: &str) -> HWND {
    create_control(parent, VSCLASS_BUTTON, WS_TABSTOP, text, id)
}

fn create_textedit(parent: HWND, id: usize, text: &str) -> HWND {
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

fn create_checkbox(parent: HWND, id: usize, text: &str) -> HWND {
    create_control(
        parent,
        VSCLASS_BUTTON,
        WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        text,
        id,
    )
}

fn create_combobox(parent: HWND, id: usize, items: &[&str]) -> HWND {
    let control = create_control(
        parent,
        VSCLASS_COMBOBOX,
        WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
        "",
        id,
    );
    set_text_list(control, items);
    control
}

fn create_label(parent: HWND, id: usize, text: &str) -> HWND {
    create_control(parent, VSCLASS_STATIC, WINDOW_STYLE(0), text, id)
}

fn set_text_list(control: HWND, items: &[&str]) {
    for item in items {
        let wide: Vec<u16> = item.encode_utf16().chain([0]).collect();
        send_message(control, CB_ADDSTRING, Some(0), Some(wide.as_ptr() as isize));
    }
}

fn set_text(control: HWND, text: &str) {
    let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        let _ = SetWindowTextW(control, PCWSTR(wide.as_ptr()));
    }
}

fn get_text(control: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(control) as usize;
        let mut buffer = vec![0u16; len + 1];

        let len = GetWindowTextW(control, &mut buffer) as usize;
        String::from_utf16_lossy(&buffer[..len])
    }
}

fn set_bounds<T0: Into<i32>, T1: Into<i32>, T2: Into<i32>, T3: Into<i32>>(
    control: HWND,
    left: T0,
    top: T1,
    width: T2,
    height: T3,
) {
    unsafe {
        SetWindowPos(
            control,
            None,
            left.into(),
            top.into(),
            width.into(),
            height.into(),
            SWP_NOZORDER | SWP_NOACTIVATE, // Keeps current Z-order and focus state
        )
        .unwrap();
    }
}

// fn set_bounds_all(controls: &[HWND], left: i32, top: i32, width: u32, height: u32) {
//     unsafe {
//         let mut hdwp:HDWP = BeginDeferWindowPos(2).unwrap();
//         if hdwp {
//             hdwp = DeferWindowPos(hdwp, hWndBtn1, NULL, 10, 10, 100, 30, SWP_NOZORDER | SWP_NOACTIVATE);
//             hdwp = DeferWindowPos(hdwp, hWndBtn2, NULL, 120, 10, 100, 30, SWP_NOZORDER | SWP_NOACTIVATE);
//             EndDeferWindowPos(hdwp).unwrap();
//         }
//     }
// }

pub(crate) fn show_window(window: HWND) {
    let _ = unsafe { ShowWindow(window, SW_SHOW) };
}

pub(crate) fn hide_window(window: HWND) {
    let _ = unsafe { ShowWindow(window, SW_HIDE) };
}

pub(crate) fn destroy_window(window: HWND) {
    unsafe { DestroyWindow(window) }.unwrap();
}

pub(crate) fn set_window_font(window: HWND, font: HFONT) {
    unsafe extern "system" fn enum_proc(hwnd: HWND, l_param: LPARAM) -> BOOL {
        let font = HFONT(l_param.0 as *mut _);
        set_font(hwnd, font);
        BOOL(1) // Continue enumeration
    }

    unsafe {
        let _ = EnumChildWindows(Some(window), Some(enum_proc), LPARAM(font.0 as isize));
    }
}

pub(crate) fn set_font(control: HWND, font: HFONT) {
    send_message(control, WM_SETFONT, Some(font.0 as usize), Some(1));
}

pub(crate) fn send_message(
    control: HWND,
    message: u32,
    w_param: Option<usize>,
    l_param: Option<isize>,
) {
    unsafe { SendMessageW(control, message, w_param.map(WPARAM), l_param.map(LPARAM)) };
}

pub(crate) fn is_light_theme() -> bool {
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

pub(crate) fn init_common_controls() {
    let icc = INITCOMMONCONTROLSEX {
        dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_WIN95_CLASSES,
    };

    unsafe { InitCommonControlsEx(&icc).unwrap() }
}

pub(crate) fn enable_dark_mode_for_menus() {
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

pub(crate) fn get_system_metrics() -> NONCLIENTMETRICSW {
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

pub(crate) fn create_system_font() -> HFONT {
    let metrics = get_system_metrics();
    unsafe { CreateFontIndirectW(&metrics.lfMessageFont) }
}
