use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Controls::{VSCLASS_BUTTON, VSCLASS_COMBOBOX, VSCLASS_EDIT, VSCLASS_STATIC};
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, GetDlgItem, GetWindowTextLengthW, GetWindowTextW, SetWindowTextW, BM_GETCHECK, BM_SETCHECK, BS_AUTOCHECKBOX, CBS_DROPDOWNLIST, CB_ADDSTRING, CB_GETCURSEL, CB_RESETCONTENT, CB_SETCURSEL, ES_AUTOHSCROLL, ES_MULTILINE, HMENU, WINDOW_STYLE, WS_BORDER, WS_CHILD, WS_TABSTOP, WS_VISIBLE, WS_VSCROLL};
use crate::safe_win::window::send_message;

pub fn get_control(parent: HWND, id: usize) -> HWND {
    unsafe { GetDlgItem(Some(parent), id as i32).unwrap() }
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