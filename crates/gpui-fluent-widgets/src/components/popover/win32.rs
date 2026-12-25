use gpui::{Pixels, Size};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

const SWP_NOSIZE: u32 = 0x0001;
const SWP_NOMOVE: u32 = 0x0002;
const SWP_NOZORDER: u32 = 0x0004;
const SWP_NOACTIVATE: u32 = 0x0010;

#[repr(C)]
#[derive(Default)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn SetWindowPos(
        hwnd: isize,
        hwnd_insert_after: isize,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        flags: u32,
    ) -> i32;
    fn GetWindowRect(hwnd: isize, rect: *mut Rect) -> i32;
    fn GetClientRect(hwnd: isize, rect: *mut Rect) -> i32;
    fn GetForegroundWindow() -> isize;
}

#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmSetWindowAttribute(
        hwnd: isize,
        dw_attribute: u32,
        pv_attribute: *const std::ffi::c_void,
        cb_attribute: u32,
    ) -> i32;
}

/// Disables Windows 11 DWM rectangular non-client drop shadow & corner clipping on
/// transparent non-rectangular popups (such as tailed `TeachingTip` callouts) so the
/// popup draws its own clean alpha-blended shadow around the actual card + beak geometry.
pub(super) fn disable_dwm_frame_shadow(window: &gpui::Window) {
    const DWMWA_NCRENDERING_POLICY: u32 = 2;
    const DWMNCRP_DISABLED: u32 = 1;
    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWCP_DONOTROUND: u32 = 1;

    let hwnd = hwnd_of(window);
    if hwnd == 0 {
        return;
    }
    unsafe {
        let policy = DWMNCRP_DISABLED;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_NCRENDERING_POLICY,
            (&raw const policy).cast(),
            std::mem::size_of::<u32>() as u32,
        );
        let corner = DWMWCP_DONOTROUND;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const corner).cast(),
            std::mem::size_of::<u32>() as u32,
        );
    }
}

pub(super) fn hwnd_of(window: &gpui::Window) -> isize {
    if let Ok(handle) = HasWindowHandle::window_handle(window)
        && let RawWindowHandle::Win32(win32) = handle.as_raw()
    {
        return win32.hwnd.get();
    }
    0
}

pub(super) fn is_hwnd_foreground(hwnd: isize) -> bool {
    if hwnd == 0 {
        return false;
    }
    unsafe { GetForegroundWindow() == hwnd }
}

pub(super) fn move_window_to_physical(window: &gpui::Window, phys_x: i32, phys_y: i32) {
    let hwnd = hwnd_of(window);
    if hwnd != 0 {
        unsafe {
            SetWindowPos(
                hwnd,
                0,
                phys_x,
                phys_y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
}

/// Resizes a Win32 popup HWND without activating it (`SWP_NOACTIVATE`), preventing
/// auto-sizing non-focused dropdowns (Autocomplete / TagsInput / MultiSelect) from stealing
/// focus from the parent window's text input or firing a spurious parent-deactivation close.
///
/// Called asynchronously outside GPUI's active `Window` borrow so Win32's synchronous `WM_SIZE`
/// notification updates GPUI's logical size, D3D11 swapchain, and repaint cleanly.
pub(super) fn resize_hwnd_noactivate(hwnd: isize, scale: f32, logical_size: Size<Pixels>) {
    if hwnd == 0 {
        return;
    }
    let target_client_w = (f32::from(logical_size.width) * scale).round().max(32.0) as i32;
    let target_client_h = (f32::from(logical_size.height) * scale).round().max(24.0) as i32;
    let mut wr = Rect::default();
    let mut cr = Rect::default();
    unsafe {
        let (frame_w, frame_h) =
            if GetWindowRect(hwnd, &mut wr) != 0 && GetClientRect(hwnd, &mut cr) != 0 {
                (
                    ((wr.right - wr.left) - (cr.right - cr.left)).max(0),
                    ((wr.bottom - wr.top) - (cr.bottom - cr.top)).max(0),
                )
            } else {
                (0, 0)
            };
        SetWindowPos(
            hwnd,
            0,
            0,
            0,
            target_client_w + frame_w,
            target_client_h + frame_h,
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}
