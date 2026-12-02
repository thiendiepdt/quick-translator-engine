use crate::error::{CmdResult, CommandError};
use qt_ai_core::api::{ApiConfig, ApiProvider, StepEfforts, DEFAULT_GEMINI_MODEL, DEFAULT_OPENAI_MODEL};
use serde::{Deserialize, Serialize};
use std::path::Path;

const MAX_RECENT: usize = 10;

/// Động cơ dịch: agy điều khiển Antigravity CLI; api gọi model thẳng bằng key của người dùng.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    Agy,
    /// Mặc định cho người dùng mới: không bắt cài agy mới dùng được app.
    #[default]
    Api,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProviderCredentials {
    pub api_key: String,
    pub model: String,
    /// Trống = endpoint chính thức; OpenAI đổi sang hub OpenAI-compatible bất kỳ.
    pub base_url: String,
    /// Mức nghĩ theo bước gọi (dịch/soát/glossary/điền hồ sơ); giá trị hợp lệ tuỳ provider.
    pub effort: StepEfforts,
}

/// Key/model tách riêng theo provider như qt-web: đổi provider không mang key bên này sang bên kia.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ApiSettings {
    pub provider: ApiProvider,
    pub gemini: ProviderCredentials,
    pub openai: ProviderCredentials,
    /// Nút cũ (trước khi có mức nghĩ theo bước): chỉ đọc để chuyển đổi, không ghi lại.
    #[serde(skip_serializing)]
    pub thinking: Option<bool>,
    #[serde(skip_serializing)]
    pub reasoning_effort: Option<String>,
}

impl Default for ApiSettings {
    fn default() -> Self {
        ApiSettings {
            provider: ApiProvider::Gemini,
            gemini: ProviderCredentials { model: DEFAULT_GEMINI_MODEL.to_string(), ..Default::default() },
            openai: ProviderCredentials { model: DEFAULT_OPENAI_MODEL.to_string(), ..Default::default() },
            thinking: None,
            reasoning_effort: None,
        }
    }
}

impl ApiSettings {
    pub fn active(&self) -> &ProviderCredentials {
        match self.provider {
            ApiProvider::Gemini => &self.gemini,
            ApiProvider::OpenAi => &self.openai,
        }
    }

    /// Config cũ có `thinking`/`reasoningEffort` chung → đổ vào dịch + soát của provider tương ứng
    /// (hai lượt JSON lấy mặc định mới), rồi bỏ hai trường cũ.
    pub fn migrate_legacy(&mut self) {
        if let Some(thinking) = self.thinking.take() {
            self.gemini.effort = StepEfforts::legacy(ApiProvider::Gemini, thinking, "");
        }
        if let Some(effort) = self.reasoning_effort.take() {
            self.openai.effort = StepEfforts::legacy(ApiProvider::OpenAi, true, &effort);
        }
    }

    /// Cấu hình đã điền mặc định cho provider đang chọn.
    pub fn resolve(&self) -> ApiConfig {
        let active = self.active();
        ApiConfig::with_efforts(self.provider, &active.api_key, &active.model, &active.base_url, active.effort.clone())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppConfig {
    pub engine: Engine,
    pub api: ApiSettings,
    /// Đường dẫn agy chỉnh tay; None = tự tìm trong PATH.
    pub agy_path: Option<String>,
    pub model: Option<String>,
    pub max_sessions: u32,
    /// Số truyện được dịch song song (mỗi truyện một phiên). API hub dễ trả 429 nếu để cao.
    pub max_parallel: u32,
    /// Folder truyện mở gần đây, mới nhất đứng đầu.
    pub recent: Vec<String>,
    /// Thư viện: folder cha chứa mọi truyện (tạo truyện mới vào đây, picker liệt kê con trực tiếp).
    pub library_root: Option<String>,
    /// Bộ màu: editorial | studio | soft (UI kiểm tra giá trị, Rust chỉ lưu).
    pub palette: String,
    /// light | dark | system.
    pub theme_mode: String,
    /// Chiều ngang vùng đọc: narrow | normal | wide | full (UI kiểm tra giá trị, Rust chỉ lưu).
    pub reading_width: String,
    /// Trang đọc đánh số từng đoạn ở tab Bản dịch và Gốc (số trùng nhãn [[n]] trong cảnh báo). Mặc định bật.
    pub line_numbers: bool,
    /// Thứ tự thư viện ở màn chọn truyện: updated | name | remainingDesc | remainingAsc (UI kiểm tra giá trị, Rust
    /// chỉ lưu). Mặc định updated — như trước khi có ô Sắp xếp.
    pub library_sort: String,
    /// Phiên agy hết quota thì chờ tới giờ quota reset rồi tự dịch tiếp, thay vì dừng. Mặc định tắt.
    pub resume_on_quota: bool,
    /// Agent gọi qt-ai qua tool MCP thay vì lệnh terminal — trên Windows 10 mỗi lệnh terminal của agy để lại
    /// rác trong DWM, dịch lâu là cả máy lag (xem `qt_ai_core::mcp_config`). Mặc định bật; config cũ chưa có
    /// khoá này cũng là bật.
    pub use_mcp: bool,
    /// Mở app thì tự cập nhật extension tải raw (cài từ kho / link) lên bản mới, trừ bản xin thêm domain / quyền.
    /// Mặc định bật; config cũ chưa có khoá này cũng là bật.
    pub auto_update_extensions: bool,
    /// Bấm X thì ẩn xuống khay hệ thống (phiên dịch chạy tiếp) thay vì tắt hẳn. Mặc định tắt — X là tắt hẳn như cũ.
    pub close_to_tray: bool,
}

/// Số phiên agy tối đa mỗi lần Bắt đầu. 500 phiên × 10 chương/phiên ≈ 5.000 chương — đủ cho truyện dài nhất
/// mà vẫn là cầu dao khi agy chạy vòng vô hạn. API không dùng số này.
pub const DEFAULT_MAX_SESSIONS: u32 = 500;
/// Mặc định cũ (tới 2026-10): 50 phiên ≈ 500 chương, truyện dài treo qua đêm chạm trần rồi dừng.
const LEGACY_DEFAULT_MAX_SESSIONS: u32 = 50;

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig {
            engine: Engine::Api,
            api: ApiSettings::default(),
            agy_path: None,
            model: None,
            max_sessions: DEFAULT_MAX_SESSIONS,
            max_parallel: 20,
            recent: vec![],
            library_root: None,
            palette: "editorial".to_string(),
            theme_mode: "system".to_string(),
            reading_width: "normal".to_string(),
            line_numbers: true,
            library_sort: "updated".to_string(),
            resume_on_quota: false,
            use_mcp: true,
            auto_update_extensions: true,
            close_to_tray: false,
        }
    }
}

impl AppConfig {
    /// File thiếu/hỏng → default; không bao giờ chặn app khởi động vì config.
    pub fn load(path: &Path) -> AppConfig {
        let mut config: AppConfig =
            std::fs::read_to_string(path).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default();
        config.api.migrate_legacy();
        // Config còn đúng mặc định cũ (người dùng chưa đổi) thì lên mặc định mới.
        if config.max_sessions == LEGACY_DEFAULT_MAX_SESSIONS {
            config.max_sessions = DEFAULT_MAX_SESSIONS;
        }
        config
    }

    pub fn save(&self, path: &Path) -> CmdResult<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| CommandError::new("io", e.to_string()))?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| CommandError::new("internal", e.to_string()))?;
        // Atomic + ép xuống đĩa: file hỏng thì `load` lặng lẽ về default, mất cả API key.
        Ok(qt_ai_core::story_fs::write_atomic(path, &json)?)
    }

    pub fn touch_recent(&mut self, root: &str) {
        self.recent.retain(|item| item != root);
        self.recent.insert(0, root.to_string());
        self.recent.truncate(MAX_RECENT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_con_mac_dinh_cu_50_phien_thi_len_500_so_khac_giu_nguyen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        std::fs::write(&path, r#"{"agyPath":null,"model":null,"maxSessions":50,"recent":[]}"#).unwrap();
        assert_eq!(AppConfig::load(&path).max_sessions, 500);
        std::fs::write(&path, r#"{"agyPath":null,"model":null,"maxSessions":120,"recent":[]}"#).unwrap();
        assert_eq!(AppConfig::load(&path).max_sessions, 120);
    }

    #[test]
    fn config_cu_chua_co_use_mcp_thi_bat_mac_dinh_tat_roi_thi_giu_tat() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        std::fs::write(&path, r#"{"agyPath":null,"model":null,"maxSessions":500,"recent":[]}"#).unwrap();
        assert!(AppConfig::load(&path).use_mcp);
        assert!(AppConfig::load(&path).auto_update_extensions);
        std::fs::write(&path, r#"{"useMcp":false,"autoUpdateExtensions":false}"#).unwrap();
        assert!(!AppConfig::load(&path).use_mcp);
        assert!(!AppConfig::load(&path).auto_update_extensions);
    }

    #[test]
    fn config_cu_chua_co_close_to_tray_thi_bam_x_la_tat_han() {
        let old: AppConfig = serde_json::from_str(r#"{"agyPath":null,"model":null,"maxSessions":500,"recent":[]}"#).unwrap();
        assert!(!old.close_to_tray);
        assert!(!AppConfig::default().close_to_tray);
        let on: AppConfig = serde_json::from_str(r#"{"closeToTray":true}"#).unwrap();
        assert!(on.close_to_tray);
        assert_eq!(serde_json::to_value(&on).unwrap()["closeToTray"], true);
    }

    #[test]
    fn load_thieu_file_ra_default_save_roi_load_lai_khop() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        let mut config = AppConfig::load(&path);
        assert_eq!(config.max_sessions, 500);
        assert!(config.recent.is_empty());
        config.model = Some("gemini".into());
        for i in 0..12 {
            config.touch_recent(&format!("D:\\truyen{i}"));
        }
        config.touch_recent("D:\\truyen3");
        assert_eq!(config.recent.len(), 10);
        assert_eq!(config.recent[0], "D:\\truyen3");
        config.save(&path).unwrap();
        assert_eq!(AppConfig::load(&path), config);
        std::fs::write(&path, "hỏng").unwrap();
        assert_eq!(AppConfig::load(&path), AppConfig::default()); // file hỏng → default, không panic
    }

    #[test]
    fn default_co_palette_editorial_va_theme_system_va_doc_config_cu_thieu_truong() {
        let config = AppConfig::default();
        assert_eq!(config.palette, "editorial");
        assert_eq!(config.theme_mode, "system");
        let old: AppConfig =
            serde_json::from_str(r#"{"agyPath":null,"model":null,"maxSessions":7,"recent":[]}"#).unwrap();
        assert_eq!(old.max_sessions, 7);
        assert_eq!(old.palette, "editorial");
        let json = serde_json::to_value(&config).unwrap();
        assert_eq!(json["themeMode"], "system");
        assert_eq!(json["readingWidth"], "normal");
        assert_eq!(old.reading_width, "normal");
        assert_eq!(json["librarySort"], "updated");
        assert_eq!(old.library_sort, "updated", "config cũ chưa có ô Sắp xếp: thứ tự như trước");
        assert_eq!(old.library_root, None);
        assert_eq!(old.max_parallel, 20);
        assert!(json["libraryRoot"].is_null());
    }

    #[test]
    fn config_thieu_engine_ra_api_va_api_mac_dinh() {
        let old: AppConfig = serde_json::from_str(r#"{"agyPath":null,"model":null,"maxSessions":7,"recent":[]}"#).unwrap();
        assert_eq!(old.engine, Engine::Api); // người dùng mới không phải cài agy
        assert_eq!(AppConfig::default().engine, Engine::Api);
        assert_eq!(old.api, ApiSettings::default());
        assert_eq!(old.api.gemini.model, "gemini-3.7-flash");
        assert_eq!(old.api.openai.model, "gpt-5.6-sol");
        assert_eq!(old.api.openai.effort, StepEfforts::default());
        let json = serde_json::to_value(&old).unwrap();
        assert_eq!(json["engine"], "api");
        assert_eq!(json["api"]["provider"], "gemini");
        assert_eq!(json["api"]["gemini"]["apiKey"], "");
        assert_eq!(json["api"]["gemini"]["effort"], serde_json::json!({ "translate": "high", "review": "high", "glossary": "low", "fill": "high" }));
        assert!(json["api"].get("thinking").is_none() && json["api"].get("reasoningEffort").is_none());
    }

    #[test]
    fn config_cu_co_thinking_va_reasoning_effort_chung_thi_chuyen_sang_effort_theo_buoc() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        std::fs::write(
            &path,
            r#"{"api":{"provider":"openai","thinking":false,"reasoningEffort":"xhigh"},"agyPath":null,"model":null,"maxSessions":7,"recent":[]}"#,
        )
        .unwrap();
        let config = AppConfig::load(&path);
        assert_eq!(config.api.thinking, None);
        assert_eq!(config.api.reasoning_effort, None);
        assert_eq!(config.api.gemini.effort, StepEfforts { translate: "minimal".into(), review: "minimal".into(), ..Default::default() });
        assert_eq!(config.api.openai.effort, StepEfforts { translate: "xhigh".into(), review: "xhigh".into(), ..Default::default() });
        assert_eq!(config.api.resolve().effort.review, "xhigh");
        // Config đã có effort theo bước thì không còn trường cũ để ghi đè.
        config.save(&path).unwrap();
        assert!(!std::fs::read_to_string(&path).unwrap().contains("reasoningEffort"));
        assert_eq!(AppConfig::load(&path), config);
    }

    #[test]
    fn api_settings_resolve_theo_provider_dang_chon() {
        let mut api = ApiSettings::default();
        api.gemini.api_key = " AIza ".into();
        api.openai = ProviderCredentials {
            api_key: "sk-hub".into(),
            model: "".into(),
            base_url: "http://192.0.2.10/v1/".into(),
            ..Default::default()
        };
        let gemini = api.resolve();
        assert_eq!(gemini.provider, ApiProvider::Gemini);
        assert_eq!(gemini.api_key, "AIza");
        assert_eq!(gemini.base_url, "https://generativelanguage.googleapis.com");
        api.provider = ApiProvider::OpenAi;
        api.openai.effort.translate = "xhigh".into();
        let openai = api.resolve();
        assert_eq!(openai.api_key, "sk-hub");
        assert_eq!(openai.model, "gpt-5.6-sol");
        assert_eq!(openai.base_url, "http://192.0.2.10/v1");
        assert_eq!(openai.effort.translate, "xhigh");
        assert_eq!(openai.effort.review, "high");
        let round: AppConfig = serde_json::from_str(&serde_json::to_string(&AppConfig { api, engine: Engine::Api, ..Default::default() }).unwrap()).unwrap();
        assert_eq!(round.engine, Engine::Api);
        assert_eq!(round.api.openai.api_key, "sk-hub");
    }
}
