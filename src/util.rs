use std::fs::create_dir_all;
use std::path::Path;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, PCWSTR};

pub(crate) fn create_dir_recursively<P: AsRef<Path>>(path: P) {
    let _ = create_dir_all(path);
}

pub(crate) fn shell_execute(window: HWND, command: &str, file: impl AsRef<Path>) {
    unsafe {
        ShellExecuteW(
            Some(window),
            &HSTRING::from(command),
            &HSTRING::from(file.as_ref()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

/// RAII guard for COM
pub(crate) struct ComGuard;

impl ComGuard {
    pub(crate) fn init() -> Self {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).unwrap();
        }
        Self {}
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}
