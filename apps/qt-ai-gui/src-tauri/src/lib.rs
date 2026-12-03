mod agy_cmds;
mod app_config;
mod base_cmds;
mod cast_cmds;
mod epub_cmds;
mod error;
mod glossary_cmds;
mod replace_cmds;
mod library_cmds;
mod sidecar;
mod session_cmds;
mod session_registry;
mod story_cmds;
mod summary_cache;
mod title_cmds;
mod vn_cmds;
mod vn_library_cmds;
mod zh_cmds;
mod idiom_cmds;
mod padding_cmds;
mod process_cmds;
mod raw_cmds;
mod ext_cmds;
mod ext_manage_cmds;
mod repo_cmds;
mod ext_webview;
mod tray;

use app_config::AppConfig;
use session_registry::SessionRegistry;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::Manager;

pub struct AppState {
    pub config_path: PathBuf,
    /// `<app_config_dir>/base` — bản mặc định sửa được (qt_ai_core::base). Cũng đặt vào env
    /// QT_AI_BASE_DIR lúc khởi động để phiên API trong app và tiến trình agy con cùng thấy.
    pub base_dir: PathBuf,
    pub config: Mutex<AppConfig>,
    /// Phiên dịch theo folder truyện — nhiều truyện chạy song song (xem session_registry).
    pub sessions: Mutex<SessionRegistry>,
    /// Tóm tắt truyện (tên, done/total) theo mtime — màn chọn truyện không parse lại state.json mỗi lần.
    pub summaries: summary_cache::SummaryCache,
}

impl AppState {
    pub fn base_store(&self) -> qt_ai_core::base::BaseStore {
        qt_ai_core::base::BaseStore::at(&self.base_dir)
    }
}

/// Identifier cũ (trước 2026-09-11) — thư mục config cũ trong %APPDATA% để migrate.
const LEGACY_IDENTIFIER: &str = "io.quicktranslator.ai-gui";

/// config.json luôn nằm trong thư mục config của app (%APPDATA%/com.vn-converter.qt-ai-gui), kể cả bản
/// portable — cài đặt hay portable dùng chung một cấu hình. Không lấy được thư mục thì rơi về cwd.
pub fn resolve_config_path(app_config_dir: Option<PathBuf>) -> PathBuf {
    app_config_dir.map(|dir| dir.join("config.json")).unwrap_or_else(|| PathBuf::from("config.json"))
}

/// Đổi identifier làm %APPDATA% đổi thư mục: chưa có config mới mà thư mục identifier cũ (cùng cha)
/// còn config.json thì copy sang, người dùng không mất recent/API key. Lỗi copy bỏ qua (app vẫn chạy).
pub fn migrate_legacy_config(config_path: &Path) {
    if config_path.exists() {
        return;
    }
    let Some(legacy) = config_path
        .parent()
        .and_then(Path::parent)
        .map(|base| base.join(LEGACY_IDENTIFIER).join("config.json"))
        .filter(|path| path.is_file())
    else {
        return;
    };
    if let Some(dir) = config_path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::copy(&legacy, config_path);
}

/// Webview đang bị ẩn vì cửa sổ thu nhỏ hoặc ẩn xuống khay — app chỉ có một cửa sổ.
static WEBVIEW_HIDDEN: AtomicBool = AtomicBool::new(false);

/// Ẩn/hiện webview của cửa sổ chính (WebView2 IsVisible=false: ngừng vẽ, ghìm timer JS). Chỉ làm khi đổi trạng thái.
pub(crate) fn set_webviews_visible<R: tauri::Runtime>(window: &tauri::Window<R>, visible: bool) {
    if WEBVIEW_HIDDEN.swap(!visible, Ordering::Relaxed) == !visible {
        return;
    }
    let focused = visible && window.is_focused().unwrap_or(false);
    for webview in window.webviews() {
        let _ = if visible { webview.show() } else { webview.hide() };
        // WM_SETFOCUS có thể tới lúc webview còn ẩn → bàn phím không vào trang; trả focus sau khi hiện.
        if focused {
            let _ = webview.set_focus();
        }
    }
}

/// Thu nhỏ thì ẩn webview, mở lại thì hiện. wry bỏ qua WM_SIZE lúc thu nhỏ nên webview vẫn vẽ chấm nhấp nháy "đang
/// dịch" ~3,7% GPU dù không ai thấy. Phiên dịch chạy phía Rust, sự kiện tiến độ vẫn tới JS nên mở lên là đúng ngay.
/// Cửa sổ đang ẩn ở khay cũng tính là ẩn. Resized bắn liên tục lúc kéo cỡ — `set_webviews_visible` bỏ qua khi không đổi.
fn sync_webview_visibility<R: tauri::Runtime>(window: &tauri::Window<R>) {
    let hidden = window.is_minimized().unwrap_or(false) || !window.is_visible().unwrap_or(true);
    set_webviews_visible(window, !hidden);
}

pub fn run() {
    let builder = tauri::Builder::default();
    // Mở app lần nữa thì đưa cửa sổ đang có lên thay vì chạy bản thứ hai: hai bản cùng ghi config.json, và bản
    // sau bấm Dịch truyện bản trước đang dịch thì vướng khoá phiên. Bản dev bỏ qua để chạy song song bản cài.
    #[cfg(all(desktop, not(debug_assertions)))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| tray::show_main(app)));
    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            // Updater chỉ có trên desktop; đăng ký trong setup như novelkit nên mock_builder trong test không cần nó.
            #[cfg(desktop)]
            app.handle().plugin(tauri_plugin_updater::Builder::new().build())?;
            let config_path = resolve_config_path(app.path().app_config_dir().ok());
            migrate_legacy_config(&config_path);
            let base_dir = config_path.parent().map(|dir| dir.join("base")).unwrap_or_else(|| PathBuf::from("base"));
            std::env::set_var(qt_ai_core::base::BASE_DIR_ENV, &base_dir);
            idiom_cmds::refresh_in_background();
            #[cfg(debug_assertions)]
            ext_webview::selftest_from_env(app.handle());
            let config = AppConfig::load(&config_path);
            app.manage(AppState {
                config_path,
                base_dir,
                config: Mutex::new(config),
                sessions: Mutex::new(SessionRegistry::new()),
                summaries: summary_cache::SummaryCache::new(),
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            // Chỉ cửa sổ chính: cờ ẩn/hiện dùng chung, cửa sổ webview của extension đổi cỡ không được đụng vào.
            if let tauri::WindowEvent::Resized(_) = event {
                if window.label() == "main" {
                    sync_webview_visibility(window);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            agy_cmds::agy_status,
            agy_cmds::agy_data_stats,
            agy_cmds::agy_data_clean,
            agy_cmds::app_config_get,
            agy_cmds::app_config_set,
            tray::hide_to_tray,
            base_cmds::base_get,
            base_cmds::base_save,
            base_cmds::base_reset,
            cast_cmds::cast_load,
            cast_cmds::cast_save,
            cast_cmds::cast_clean_addressing,
            cast_cmds::cast_scan,
            story_cmds::open_story,
            story_cmds::init_story,
            story_cmds::story_snapshot,
            story_cmds::read_chapter,
            story_cmds::save_story,
            story_cmds::save_chapter_output,
            story_cmds::save_settings,
            story_cmds::chapter_retry,
            story_cmds::chapters_retry,
            story_cmds::chapters_retry_ids,
            story_cmds::chapters_delete,
            story_cmds::story_reset,
            story_cmds::progress_drift,
            story_cmds::sync_progress,
            story_cmds::requeue_untracked,
            story_cmds::chapter_skip,
            story_cmds::chapter_force_accept,
            story_cmds::export_chapters,
            epub_cmds::source_fetch_text,
            epub_cmds::source_fetch_image,
            epub_cmds::han_viet_name,
            epub_cmds::book_info_get,
            epub_cmds::book_info_save,
            epub_cmds::export_epub,
            story_cmds::reveal_folder,
            story_cmds::write_text_file,
            story_cmds::recent_summaries,
            story_cmds::story_defaults,
            story_cmds::story_pov,
            session_cmds::session_state,
            session_cmds::session_start,
            session_cmds::session_stop,
            session_cmds::sessions_stop_all,
            session_cmds::ai_fill_story,
            library_cmds::slugify_name,
            library_cmds::library_list,
            library_cmds::create_story,
            library_cmds::rescan_story,
            library_cmds::library_rescan,
            title_cmds::titles_survey,
            title_cmds::titles_apply,
            glossary_cmds::glossary_scan,
            glossary_cmds::glossary_backfill,
            glossary_cmds::glossary_pending_list,
            glossary_cmds::glossary_pending_resolve,
            replace_cmds::replace_find,
            replace_cmds::replace_apply,
            replace_cmds::replace_undo_info,
            replace_cmds::replace_undo,
            vn_cmds::vn_refresh,
            vn_library_cmds::vn_scan_library,
            vn_library_cmds::vn_scan_library_cancel,
            vn_cmds::vn_report,
            vn_cmds::vn_set_status,
            vn_cmds::vn_ai_verify,
            vn_cmds::vn_builtin_entries,
            vn_cmds::vn_settings_get,
            vn_cmds::vn_settings_save,
            vn_cmds::vn_replace,
            library_cmds::import_chapters,
            zh_cmds::zh_story_status,
            zh_cmds::zh_story_convert,
            zh_cmds::zh_story_undo,
            zh_cmds::zh_convert_text,
            zh_cmds::zh_convert_files,
            idiom_cmds::idioms_get,
            raw_cmds::raw_info,
            raw_cmds::raw_save,
            raw_cmds::raw_toc,
            raw_cmds::raw_download,
            raw_cmds::raw_download_cancel,
            raw_cmds::raw_clear,
            raw_cmds::raw_files,
            ext_cmds::ext_config,
            ext_cmds::ext_save_auth,
            ext_cmds::ext_clear_auth,
            ext_cmds::ext_save_settings,
            ext_cmds::ext_logout,
            ext_cmds::ext_clear_cache,
            ext_cmds::ext_login,
            ext_cmds::ext_account_check,
            ext_manage_cmds::ext_list,
            ext_manage_cmds::ext_inspect_file,
            ext_manage_cmds::ext_inspect_url,
            ext_manage_cmds::ext_install,
            ext_manage_cmds::ext_uninstall,
            ext_manage_cmds::ext_set_enabled,
            ext_manage_cmds::ext_check_update,
            ext_manage_cmds::ext_auto_update,
            ext_manage_cmds::ext_add_dev,
            ext_manage_cmds::ext_test_toc,
            ext_manage_cmds::ext_test_chapter,
            repo_cmds::repo_list,
            repo_cmds::repo_add,
            repo_cmds::repo_refresh,
            repo_cmds::repo_remove,
            repo_cmds::repo_auth,
            repo_cmds::repo_save_auth,
            repo_cmds::repo_clear_auth,
            repo_cmds::repo_inspect,
            idiom_cmds::idioms_refresh,
            idiom_cmds::idioms_save_user,
            padding_cmds::padding_get,
            padding_cmds::padding_save,
            padding_cmds::padding_reset,
            padding_cmds::short_chapters,
            padding_cmds::chapter_pad,
            padding_cmds::chapters_pad_all,
            process_cmds::process_overview,
            process_cmds::story_kill,
            process_cmds::agy_kill,
            process_cmds::lock_remove,
        ])
        .run(tauri::generate_context!())
        .expect("không khởi động được VNCVT AI Translator");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_luon_trong_app_config_dir() {
        let app_dir = PathBuf::from("appdata");
        assert_eq!(resolve_config_path(Some(app_dir.clone())), app_dir.join("config.json"));
        assert_eq!(resolve_config_path(None), PathBuf::from("config.json"));
    }

    #[test]
    fn migrate_copy_config_tu_thu_muc_identifier_cu_khi_chua_co_config_moi() {
        let dir = tempfile::tempdir().unwrap();
        let legacy = dir.path().join(LEGACY_IDENTIFIER);
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::write(legacy.join("config.json"), "config-cu").unwrap();
        let new_path = dir.path().join("com.vn-converter.qt-ai-gui").join("config.json");
        migrate_legacy_config(&new_path);
        assert_eq!(std::fs::read_to_string(&new_path).unwrap(), "config-cu");
        // Đã có config mới thì không đè.
        std::fs::write(&new_path, "moi").unwrap();
        migrate_legacy_config(&new_path);
        assert_eq!(std::fs::read_to_string(&new_path).unwrap(), "moi");
        // Không có thư mục cũ: không tạo gì.
        let lonely = dir.path().join("x").join("y").join("config.json");
        migrate_legacy_config(&lonely);
        assert!(!lonely.exists());
    }

    /// Lệnh Tauri đồng bộ chạy ngay trên luồng nhận IPC — trên Linux là luồng GTK vẽ cửa sổ, nên lệnh
    /// tốn thời gian (HTTP, spawn tiến trình, quét raw/) làm cả app đơ. Nhưng `#[tauri::command(async)]`
    /// trên hàm sync lại chạy thân hàm ngay trên worker tokio: 12 lệnh chặn cùng lúc là mọi lệnh async
    /// khác treo. Những lệnh này phải là `async fn` và bọc thân bằng `error::blocking` (spawn_blocking).
    #[test]
    fn lenh_nang_phai_la_async_fn_boc_blocking() {
        let sources = [
            include_str!("agy_cmds.rs"),
            include_str!("base_cmds.rs"),
            include_str!("library_cmds.rs"),
            include_str!("session_cmds.rs"),
            include_str!("story_cmds.rs"),
            include_str!("title_cmds.rs"),
            include_str!("glossary_cmds.rs"),
            include_str!("replace_cmds.rs"),
            include_str!("epub_cmds.rs"),
            include_str!("vn_library_cmds.rs"),
            include_str!("vn_cmds.rs"),
            include_str!("zh_cmds.rs"),
            include_str!("padding_cmds.rs"),
            include_str!("idiom_cmds.rs"),
            include_str!("process_cmds.rs"),
            include_str!("raw_cmds.rs"),
            include_str!("ext_cmds.rs"),
            include_str!("ext_manage_cmds.rs"),
            include_str!("repo_cmds.rs"),
        ]
        .join("\n")
        // Checkout Windows (core.autocrlf) để file .rs xuống dòng CRLF — mẫu dò bên dưới viết bằng "\n".
        .replace("\r\n", "\n");
        let heavy = [
            "agy_status",
            "agy_data_stats",
            "agy_data_clean",
            "base_get",
            "base_save",
            "base_reset",
            "library_list",
            "create_story",
            "rescan_story",
            "library_rescan",
            "titles_survey",
            "titles_apply",
            "glossary_scan",
            "glossary_backfill",
            "replace_find",
            "replace_apply",
            "replace_undo_info",
            "replace_undo",
            "import_chapters",
            "session_start",
            "session_stop",
            "sessions_stop_all",
            "ai_fill_story",
            "recent_summaries",
            "story_pov",
            "open_story",
            "init_story",
            "chapter_force_accept",
            "export_chapters",
            "source_fetch_text",
            "source_fetch_image",
            "book_info_get",
            "book_info_save",
            "export_epub",
            "reveal_folder",
            "vn_refresh",
            "vn_scan_library",
            "vn_report",
            "vn_set_status",
            "vn_ai_verify",
            "vn_builtin_entries",
            "vn_settings_get",
            "vn_settings_save",
            "vn_replace",
            "progress_drift",
            "idioms_get",
            "idioms_refresh",
            "idioms_save_user",
            "sync_progress",
            "requeue_untracked",
            "story_snapshot",
            "zh_story_status",
            "zh_story_convert",
            "zh_story_undo",
            "zh_convert_text",
            "zh_convert_files",
            "padding_get",
            "padding_save",
            "padding_reset",
            "short_chapters",
            "chapter_pad",
            "chapters_pad_all",
            "process_overview",
            "story_kill",
            "agy_kill",
            "lock_remove",
            "raw_info",
            "raw_save",
            "raw_toc",
            "raw_download",
            "raw_clear",
            "raw_files",
            "ext_config",
            "ext_save_auth",
            "ext_clear_auth",
            "ext_save_settings",
            "ext_logout",
            "ext_clear_cache",
            "ext_login",
            "ext_account_check",
            "ext_list",
            "ext_inspect_file",
            "ext_inspect_url",
            "ext_install",
            "ext_uninstall",
            "ext_set_enabled",
            "ext_check_update",
            "ext_auto_update",
            "ext_add_dev",
            "ext_test_toc",
            "ext_test_chapter",
            "repo_list",
            "repo_add",
            "repo_refresh",
            "repo_remove",
            "repo_auth",
            "repo_save_auth",
            "repo_clear_auth",
            "repo_inspect",
        ];
        for name in heavy {
            // Có AppHandle thì generic theo Runtime (mock runtime trong test gọi được), không thì không.
            let markers = [
                format!("#[tauri::command]\npub async fn {name}<R: Runtime>("),
                format!("#[tauri::command]\npub async fn {name}("),
            ];
            let Some(body_start) = markers.iter().find_map(|m| sources.find(m)) else {
                panic!("{name} phải là #[tauri::command] pub async fn");
            };
            let body = &sources[body_start..body_start + sources[body_start..].find("\n}\n").unwrap()];
            assert!(body.contains("blocking(move ||"), "{name} phải bọc thân bằng blocking(move || …)");
        }
    }

    /// Gọi lệnh async qua IPC giả của Tauri: phải trả lời (không treo), kể cả khi lệnh có `State`.
    #[test]
    fn lenh_async_tra_loi_qua_ipc() {
        use tauri::test::{mock_builder, mock_context, noop_assets};
        let dir = tempfile::tempdir().unwrap();
        let config_path = dir.path().join("config.json");
        let app = mock_builder()
            .manage(AppState {
                config_path: config_path.clone(),
                base_dir: dir.path().join("base"),
                config: Mutex::new(AppConfig::load(&config_path)),
                sessions: Mutex::new(SessionRegistry::new()),
                summaries: summary_cache::SummaryCache::new(),
            })
            .invoke_handler(tauri::generate_handler![story_cmds::recent_summaries, agy_cmds::app_config_get])
            .build(mock_context(noop_assets()))
            .expect("mock app");
        let webview = tauri::WebviewWindowBuilder::new(&app, "main", Default::default()).build().unwrap();
        // URL trang của chính webview (Windows là http://tauri.localhost, nơi khác tauri://localhost): từ Tauri 2.11
        // lệnh gọi từ URL không local bị ACL chặn ("not allowed. Plugin not found").
        let url = webview.url().unwrap();
        for cmd in ["app_config_get", "recent_summaries"] {
            let (tx, rx) = std::sync::mpsc::sync_channel(1);
            let webview = webview.clone();
            let url = url.clone();
            std::thread::spawn(move || {
                let response = tauri::test::get_ipc_response(
                    &webview,
                    tauri::webview::InvokeRequest {
                        cmd: cmd.into(),
                        callback: tauri::ipc::CallbackFn(0),
                        error: tauri::ipc::CallbackFn(1),
                        url,
                        body: tauri::ipc::InvokeBody::Json(serde_json::json!({})),
                        headers: Default::default(),
                        invoke_key: tauri::test::INVOKE_KEY.to_string(),
                    },
                );
                let _ = tx.send(response.map(|b| b.deserialize::<serde_json::Value>().unwrap()));
            });
            let response = rx
                .recv_timeout(std::time::Duration::from_secs(10))
                .unwrap_or_else(|_| panic!("{cmd}: IPC không trả lời trong 10 giây (treo)"));
            assert!(response.is_ok(), "{cmd}: {response:?}");
        }
    }
}
