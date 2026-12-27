use crate::window;
use crate::window::{layout, layout_children};
use window::{create_button, create_checkbox, create_combobox, create_label, create_textedit, create_window, get_control, get_system_metrics};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::WNDPROC;

const ID_PATHS: usize = 1001;
const ID_ICONS: usize = 1002;
const ID_ACTION: usize = 1003;
const ID_SAVE: usize = 1004;
const ID_CANCEL: usize = 1005;
const ID_PATHS_TITLE: usize = 1006;
const ID_ACTION_TITLE: usize = 1007;

const W_WIDTH: u32 = 700;
const W_HEIGHT: u32 = 420;

pub fn create_settings_window(wnd_proc: WNDPROC) -> HWND {
    let window = create_window(
        "LnkMenuMain",
        window::get_module(),
        wnd_proc,
        "Shortcuts menu settings",
        1000,
        500,
        W_WIDTH,
        W_HEIGHT,
    );
    create_controls(window);
    layout_window(window);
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

fn layout_window(window: HWND) {
    layout_children(10, |hdwp| {
        let metrics = get_system_metrics();
        let space: i32 = 4;
        let left: i32 = 12;
        let width: i32 = (W_WIDTH - 48) as i32;
        let height: i32 = metrics.iCaptionHeight;
        let mut top: i32 = 12;

        layout(
            hdwp,
            get_control(window, ID_PATHS_TITLE),
            left,
            top,
            width,
            height,
        );
        top += height + space;

        let pe_height = 130;
        layout(
            hdwp,
            get_control(window, ID_PATHS),
            left,
            top,
            width,
            pe_height,
        );
        top += pe_height + space;

        layout(
            hdwp,
            get_control(window, ID_ICONS),
            left,
            top,
            width,
            height,
        );
        top += height + space;

        layout(
            hdwp,
            get_control(window, ID_ACTION_TITLE),
            left,
            top,
            width,
            height,
        );
        top += height + space;

        layout(
            hdwp,
            get_control(window, ID_ACTION),
            left,
            top,
            width,
            height,
        );
        top += height + space * 4;

        let b_height = 40;
        let b_width = 100;
        let b2_left = width + left - b_width;
        let b1_left = b2_left - b_width - space;

        layout(
            hdwp,
            get_control(window, ID_SAVE),
            b1_left,
            top,
            b_width,
            b_height,
        );
        layout(
            hdwp,
            get_control(window, ID_CANCEL),
            b2_left,
            top,
            b_width,
            b_height,
        );
    });
}