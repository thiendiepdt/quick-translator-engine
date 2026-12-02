//! Thu xuống khay hệ thống: bật "Bấm X thì thu xuống khay" thì X chỉ ẩn cửa sổ (phiên dịch chạy tiếp), icon khay mở lại
//! hoặc thoát hẳn. Icon chỉ tạo lúc ẩn lần đầu — người để mặc định (X là tắt hẳn) không thấy icon thừa ở khay.

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Runtime};

const TRAY_ID: &str = "main-tray";
/// Menu khay → Thoát: giao diện chạy cùng luồng đóng như bấm X (đang dịch thì hỏi Dừng và đóng).
pub const QUIT_EVENT: &str = "tray-quit";

/// Hiện cửa sổ chính (kể cả đang ẩn ở khay hoặc thu nhỏ) và đưa lên trước.
pub fn show_main<R: Runtime>(app: &AppHandle<R>) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
    crate::set_webviews_visible(&window.as_ref().window(), true);
}

/// Ẩn cửa sổ chính xuống khay; tạo icon khay nếu chưa có.
pub fn hide_main<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    ensure_tray(app)?;
    if let Some(window) = app.get_webview_window("main") {
        // Ẩn cả webview như lúc thu nhỏ: cửa sổ ẩn mà webview còn vẽ chấm "đang dịch" thì vẫn tốn GPU.
        crate::set_webviews_visible(&window.as_ref().window(), false);
        window.hide()?;
    }
    Ok(())
}

/// Tắt tuỳ chọn thì gỡ icon khay đã tạo ở lần ẩn trước.
pub fn remove_tray<R: Runtime>(app: &AppHandle<R>) {
    let _ = app.remove_tray_by_id(TRAY_ID);
}

fn ensure_tray<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    if app.tray_by_id(TRAY_ID).is_some() {
        return Ok(());
    }
    let open = MenuItem::with_id(app, "tray-open", "Mở VNCVT AI Translator", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "tray-quit", "Thoát", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &PredefinedMenuItem::separator(app)?, &quit])?;
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("VNCVT AI Translator")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "tray-open" => show_main(app),
            "tray-quit" => {
                // Hiện cửa sổ trước: đang dịch thì hộp hỏi Dừng và đóng phải thấy được.
                show_main(app);
                let _ = app.emit(QUIT_EVENT, ());
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

/// Bấm X khi bật thu xuống khay: giao diện chặn đóng rồi gọi lệnh này.
#[tauri::command]
pub fn hide_to_tray<R: Runtime>(app: AppHandle<R>) -> crate::error::CmdResult<()> {
    hide_main(&app).map_err(|e| crate::error::CommandError::new("internal", e.to_string()))
}
