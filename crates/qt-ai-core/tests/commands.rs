//! State machine trên tempdir — tương đương bộ vitest của apps/qt-ai-cli.
mod common;

use qt_ai_core::commands::accept::{run_accept, run_accept_with, sync_han_warnings};
use qt_ai_core::commands::check::run_check;
use qt_ai_core::commands::delete::run_delete;
use qt_ai_core::commands::export::{run_export, run_export_epub, ExportOptions};
use qt_ai_core::commands::init::{raw_drift, run_init};
use qt_ai_core::commands::next::run_next;
use qt_ai_core::commands::reset::run_reset;
use qt_ai_core::commands::retry::{retry_backup_path, run_retry, run_retry_ids, run_retry_range};
use qt_ai_core::commands::skip::run_skip;
use qt_ai_core::commands::status::run_status;
use qt_ai_core::commands::sync_progress::{progress_drift, requeue_untracked, run_sync_progress};
use qt_ai_core::story::StoryConfig;
use qt_ai_core::story_fs::*;
use qt_ai_core::CoreError;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

/// Dựng folder truyện tạm với raw/ cho trước (như helpers.ts).
pub fn make_story_dir(chapters: &[(&str, &str)]) -> TempDir {
    common::isolate_base();
    let dir = tempfile::Builder::new().prefix("qt-ai-test-").tempdir().unwrap();
    fs::create_dir_all(dir.path().join("raw")).unwrap();
    for (id, text) in chapters {
        fs::write(dir.path().join("raw").join(format!("{id}.txt")), text).unwrap();
    }
    dir
}

#[test]
fn story_fs_liet_ke_chuong_theo_thu_tu_tu_nhien() {
    let dir = make_story_dir(&[("10", "十"), ("2", "二"), ("1", "一")]);
    fs::write(dir.path().join("raw").join("ghi-chu.md"), "bỏ qua").unwrap();
    let ids = list_raw_chapter_ids(&story_paths(dir.path())).unwrap();
    assert_eq!(ids, vec!["1", "2", "10"]);
}

#[test]
fn story_fs_save_load_story_atomic_kem_bak() {
    let dir = make_story_dir(&[]);
    let paths = story_paths(dir.path());
    let mut story = StoryConfig::empty();
    story.name = "A".into();
    save_story_config(&paths, &story).unwrap();
    assert!(!paths.story_json.with_extension("json.bak").exists());
    story.name = "B".into();
    save_story_config(&paths, &story).unwrap();
    assert!(paths.story_json.with_extension("json.bak").exists());
    assert!(fs::read_to_string(paths.story_json.with_extension("json.bak")).unwrap().contains("\"A\""));
    assert_eq!(load_story_config(&paths).unwrap().name, "B");
    assert!(!paths.root.join("story.json.tmp").exists());
    fs::write(&paths.story_json, "[]").unwrap();
    assert!(matches!(load_story_config(&paths), Err(qt_ai_core::CoreError::InvalidStory(_))));
    fs::write(&paths.story_json, "{ hỏng").unwrap();
    assert!(matches!(load_story_config(&paths), Err(qt_ai_core::CoreError::InvalidStory(_))));
}

#[test]
fn story_fs_state_round_trip_va_validate() {
    let dir = make_story_dir(&[]);
    let paths = story_paths(dir.path());
    let mut state = StoryState::new();
    state.chapters.insert(
        "1".into(),
        ChapterState { status: ChapterStatus::Queued, review_round: 0, reason: None, warnings: None, updated_at: 1 },
    );
    state.chapters.insert(
        "2".into(),
        ChapterState {
            status: ChapterStatus::Done,
            review_round: 2,
            reason: None,
            warnings: Some(vec!["[[1]] x".into()]),
            updated_at: 2,
        },
    );
    save_state(&paths, &state).unwrap();
    let text = fs::read_to_string(&paths.state_json).unwrap();
    assert!(
        text.contains("\"minLengthRatio\": 0.75")
            && text.contains("\"maxReviewRounds\": 3")
            && text.contains("\"reviewRound\": 2")
    );
    assert!(!text.contains("\"reason\""));
    assert_eq!(load_state(&paths).unwrap(), state);
    // settings thiếu field → fallback từng field; chương sai schema bị bỏ
    fs::write(
        &paths.state_json,
        r#"{"version":1,"settings":{"chaptersPerSession":5},"chapters":{"a":{"status":"done","reviewRound":0,"updatedAt":1},"b":{"status":"lạ","reviewRound":0,"updatedAt":1},"c":"rác"}}"#,
    )
    .unwrap();
    let loaded = load_state(&paths).unwrap();
    assert_eq!(
        loaded.settings,
        HarnessSettings { min_length_ratio: 0.75, max_review_rounds: 3, chapters_per_session: 5 }
    );
    assert_eq!(loaded.chapters.keys().collect::<Vec<_>>(), vec!["a"]);
    fs::write(&paths.state_json, "[]").unwrap();
    assert!(matches!(load_state(&paths), Err(qt_ai_core::CoreError::InvalidState(_))));
    fs::remove_file(&paths.state_json).unwrap();
    assert!(matches!(load_state(&paths), Err(qt_ai_core::CoreError::StoryNotFound(_))));
}

#[test]
fn story_fs_state_hong_tu_dung_lai_tu_raw_va_out() {
    let dir = make_story_dir(&[("1", "一"), ("2", "二"), ("3", "三"), ("10", "十")]);
    let paths = story_paths(dir.path());
    fs::create_dir_all(&paths.out_dir).unwrap();
    fs::write(paths.out_dir.join("1.txt"), "Chương một.\n").unwrap();
    // Mất điện lúc đang ghi: file đủ kích thước nhưng toàn byte 0 — không tính là đã dịch.
    fs::write(paths.out_dir.join("2.txt"), vec![0u8; 32]).unwrap();
    fs::write(paths.out_dir.join("10.txt"), "Chương mười.\n").unwrap();
    // out/ của chương không còn raw không được kéo vào state.
    fs::write(paths.out_dir.join("99.txt"), "Mồ côi.\n").unwrap();
    fs::write(&paths.state_json, vec![0u8; 64]).unwrap();

    let state = load_state(&paths).unwrap();
    let statuses: Vec<(&str, ChapterStatus)> =
        state.chapters.iter().map(|(id, chapter)| (id.as_str(), chapter.status)).collect();
    assert_eq!(
        statuses,
        vec![
            ("1", ChapterStatus::Done),
            ("2", ChapterStatus::Queued),
            ("3", ChapterStatus::Queued),
            ("10", ChapterStatus::Done)
        ]
    );
    assert_eq!(state.settings, HarnessSettings::default());
    // File hỏng giữ lại bên cạnh; state.json trên đĩa đã là bản dựng lại nên lần sau đọc thẳng.
    assert_eq!(fs::read(paths.root.join("state.json.corrupt")).unwrap(), vec![0u8; 64]);
    assert!(fs::read_to_string(&paths.state_json).unwrap().contains("\"done\""));
    assert_eq!(load_state(&paths).unwrap(), state);
    assert!(!paths.root.join("state.json.tmp").exists());

    // File cụt giữa chừng cũng dựng lại; JSON hợp lệ nhưng sai schema thì vẫn báo lỗi, không tự đè.
    fs::write(&paths.state_json, r#"{"version":1,"chapters":{"1":{"sta"#).unwrap();
    assert_eq!(load_state(&paths).unwrap().chapters.len(), 4);
    fs::write(&paths.state_json, r#"{"version":2,"chapters":{}}"#).unwrap();
    assert!(matches!(load_state(&paths), Err(qt_ai_core::CoreError::InvalidState(_))));
    assert_eq!(fs::read_to_string(&paths.state_json).unwrap(), r#"{"version":2,"chapters":{}}"#);
}

#[test]
fn raw_drift_dem_chuong_raw_moi_va_chuong_mat_raw() {
    let dir = make_story_dir(&[("1", "一"), ("2", "二")]);
    // Chưa init: không có state.json để so.
    assert!(matches!(raw_drift(dir.path()), Err(CoreError::StoryNotFound(_))));
    run_init(dir.path(), "qt-ai").unwrap();
    assert_eq!(raw_drift(dir.path()).unwrap(), (0, 0));
    fs::write(dir.path().join("raw").join("3.txt"), "三").unwrap();
    fs::write(dir.path().join("raw").join("4.txt"), "四").unwrap();
    fs::remove_file(dir.path().join("raw").join("1.txt")).unwrap();
    assert_eq!(raw_drift(dir.path()).unwrap(), (2, 1));
    // Chỉ đếm, không ghi: state.json vẫn còn chương 1, chưa có chương 3.
    let state = load_state(&story_paths(dir.path())).unwrap();
    assert!(state.chapters.contains_key("1") && !state.chapters.contains_key("3"));
    run_init(dir.path(), "qt-ai").unwrap();
    assert_eq!(raw_drift(dir.path()).unwrap(), (0, 0));
}

#[test]
fn story_fs_work_file_va_resolve_root() {
    let paths = story_paths(Path::new("x"));
    assert_eq!(work_file(&paths, "0001", WorkKind::Prompt), Path::new("x").join("work").join("0001.prompt.md"));
    assert_eq!(
        work_file(&paths, "0001", WorkKind::Glossary),
        Path::new("x").join("work").join("0001.glossary.json")
    );
    let abs = std::env::current_dir().unwrap().join("abs");
    assert_eq!(resolve_root(&abs), abs);
    assert_eq!(resolve_root(Path::new("rel")), std::env::current_dir().unwrap().join("rel"));
    let _: PathBuf = resolve_root(Path::new("."));
}

const RAW: &str = "赵静文抬头。\n\n方寸之间。";

#[test]
fn init_dung_story_state_copy_template_idempotent() {
    let dir = make_story_dir(&[("0001", "第一章"), ("0002", "第二章")]);
    let root = dir.path();
    let message = run_init(root, "C:\\bin\\qt-ai.exe").unwrap();
    assert!(message.contains("2 chương (2 mới thêm vào hàng đợi)"));
    let paths = story_paths(root);
    assert!(load_story_config(&paths).unwrap().glossary["names"].is_empty());
    let state = load_state(&paths).unwrap();
    assert_eq!(state.chapters.keys().collect::<Vec<_>>(), vec!["0001", "0002"]);
    assert_eq!(state.chapters["0001"].status, ChapterStatus::Queued);
    assert_eq!(state.settings.max_review_rounds, 3);
    let agents = fs::read_to_string(root.join("AGENTS.md")).unwrap();
    assert!(
        !agents.contains("{{QT_AI}}")
            && agents.contains("C:\\bin\\qt-ai.exe")
            && agents.contains(&root.display().to_string())
    );
    let translate = fs::read_to_string(root.join(".agent").join("workflows").join("translate.md")).unwrap();
    assert!(translate.starts_with("---") && translate.contains("description:"));
    assert!(root.join(".agent").join("workflows").join("setup-story.md").exists());

    // idempotent: giữ state cũ, thêm chương mới, không đè AGENTS.md
    let mut state = load_state(&paths).unwrap();
    state.chapters.get_mut("0001").unwrap().status = ChapterStatus::Done;
    save_state(&paths, &state).unwrap();
    fs::write(root.join("raw").join("0003.txt"), "第三章").unwrap();
    fs::write(root.join("AGENTS.md"), "tự sửa").unwrap();
    run_init(root, "qt-ai").unwrap();
    let state = load_state(&paths).unwrap();
    assert_eq!(state.chapters["0001"].status, ChapterStatus::Done);
    assert_eq!(state.chapters["0003"].status, ChapterStatus::Queued);
    assert_eq!(fs::read_to_string(root.join("AGENTS.md")).unwrap(), "tự sửa");
}

#[test]
fn retry_range_dich_lai_khoang_bo_qua_queued_giu_bak_va_all() {
    let dir = make_story_dir(&[("0001", "一"), ("0002", "二"), ("0003", "三"), ("0004", "四")]);
    let root = dir.path();
    run_init(root, "qt-ai").unwrap();
    let paths = story_paths(root);
    let mut state = load_state(&paths).unwrap();
    for (id, status) in [("0001", ChapterStatus::Done), ("0002", ChapterStatus::Error), ("0004", ChapterStatus::Done)] {
        state.chapters.get_mut(id).unwrap().status = status;
    }
    save_state(&paths, &state).unwrap();
    fs::create_dir_all(&paths.out_dir).unwrap();
    fs::write(paths.out_dir.join("0001.txt"), "dịch 1").unwrap();
    fs::write(paths.out_dir.join("0004.txt"), "dịch 4").unwrap();

    let outcome = run_retry_range(root, Some("0001"), Some("0003")).unwrap();
    assert_eq!(outcome.retried, vec!["0001", "0002"]);
    assert_eq!(outcome.backed_up, vec!["0001"]);
    assert_eq!(outcome.already_queued, vec!["0003"]);
    let state = load_state(&paths).unwrap();
    assert!(["0001", "0002", "0003"].iter().all(|id| state.chapters[*id].status == ChapterStatus::Queued));
    assert_eq!(state.chapters["0004"].status, ChapterStatus::Done, "ngoài khoảng giữ nguyên");
    assert_eq!(fs::read_to_string(retry_backup_path(&paths, "0001")).unwrap(), "dịch 1");
    assert!(!paths.out_dir.join("0001.txt").exists());

    // Không from/to = toàn bộ: chỉ còn 0004 chưa queued.
    let all = run_retry_range(root, None, None).unwrap();
    assert_eq!(all.retried, vec!["0004"]);
    assert_eq!(all.already_queued.len(), 3);
    assert!(matches!(run_retry_range(root, Some("0003"), Some("0001")), Err(CoreError::InvalidState(ref m)) if m.contains("ngược")));
    assert!(matches!(run_retry_range(root, Some("9999"), None), Err(CoreError::StoryNotFound(_))));
}

#[test]
fn retry_ids_dich_lai_dung_cac_chuong_hong_bo_qua_queued_khong_dung_done_xen_giua() {
    let dir = make_story_dir(&[("0001", "一"), ("0002", "二"), ("0003", "三"), ("0004", "四")]);
    let root = dir.path();
    run_init(root, "qt-ai").unwrap();
    let paths = story_paths(root);
    let mut state = load_state(&paths).unwrap();
    for (id, status) in [("0001", ChapterStatus::Done), ("0002", ChapterStatus::Error), ("0004", ChapterStatus::Skipped)] {
        state.chapters.get_mut(id).unwrap().status = status;
    }
    save_state(&paths, &state).unwrap();
    fs::create_dir_all(&paths.out_dir).unwrap();
    fs::write(paths.out_dir.join("0001.txt"), "dịch 1").unwrap();

    // Id lạ → không đổi gì.
    let ids = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert!(matches!(run_retry_ids(root, &ids(&["0002", "9999"])), Err(CoreError::StoryNotFound(_))));
    assert_eq!(load_state(&paths).unwrap().chapters["0002"].status, ChapterStatus::Error);

    // Thứ tự lộn xộn + trùng: kết quả theo thứ tự tự nhiên, queued bỏ qua, done xen giữa giữ nguyên.
    let outcome = run_retry_ids(root, &ids(&["0004", "0002", "0003", "0004"])).unwrap();
    assert_eq!(outcome.retried, vec!["0002", "0004"]);
    assert_eq!(outcome.already_queued, vec!["0003"]);
    assert!(outcome.backed_up.is_empty());
    let state = load_state(&paths).unwrap();
    assert!(["0002", "0003", "0004"].iter().all(|id| state.chapters[*id].status == ChapterStatus::Queued));
    assert_eq!(state.chapters["0001"].status, ChapterStatus::Done);
    assert!(paths.out_dir.join("0001.txt").exists(), "chương done không được động vào");
}

#[test]
fn init_go_chuong_raw_da_mat_ke_ca_done_giu_out_va_don_work() {
    let dir = make_story_dir(&[("0001", "第一章"), ("0002", "第二章"), ("0003", "第三章")]);
    let root = dir.path();
    run_init(root, "qt-ai").unwrap();
    let paths = story_paths(root);
    let mut state = load_state(&paths).unwrap();
    state.chapters.get_mut("0001").unwrap().status = ChapterStatus::Done;
    state.chapters.get_mut("0002").unwrap().status = ChapterStatus::Error;
    save_state(&paths, &state).unwrap();
    fs::write(paths.out_dir.join("0001.txt"), "dịch 1").unwrap();
    fs::create_dir_all(&paths.work_dir).unwrap();
    fs::write(work_file(&paths, "0002", WorkKind::Draft), "nháp").unwrap();
    // Người dùng xoá/đổi tên file raw: 0001 (done)/0002/0003 mất, 0004 mới xuất hiện.
    for id in ["0001", "0002", "0003"] {
        fs::remove_file(root.join("raw").join(format!("{id}.txt"))).unwrap();
    }
    fs::write(root.join("raw").join("0004.txt"), "第四章").unwrap();

    let message = run_init(root, "qt-ai").unwrap();
    assert!(message.contains("1 chương (1 mới thêm vào hàng đợi, 3 gỡ vì raw đã mất"), "{message}");
    let state = load_state(&paths).unwrap();
    assert_eq!(state.chapters.keys().collect::<Vec<_>>(), vec!["0004"], "chương done raw mất cũng gỡ");
    assert_eq!(fs::read_to_string(paths.out_dir.join("0001.txt")).unwrap(), "dịch 1", "out/ giữ nguyên");
    assert!(!work_file(&paths, "0002", WorkKind::Draft).exists(), "dọn work/ của chương bị gỡ");
}

#[test]
fn delete_xoa_raw_work_va_state_giu_out_kiem_du_id_truoc() {
    let dir = make_story_dir(&[("0001", "第一章"), ("0002", "第二章"), ("0003", "第三章")]);
    let root = dir.path();
    run_init(root, "qt-ai").unwrap();
    let paths = story_paths(root);
    let mut state = load_state(&paths).unwrap();
    state.chapters.get_mut("0001").unwrap().status = ChapterStatus::Done;
    save_state(&paths, &state).unwrap();
    fs::write(paths.out_dir.join("0001.txt"), "dịch 1").unwrap();
    fs::write(work_file(&paths, "0002", WorkKind::Draft), "nháp").unwrap();

    // Thiếu một id → không xoá gì.
    let err = run_delete(root, &["0002".to_string(), "9999".to_string()]).unwrap_err();
    assert!(matches!(err, CoreError::StoryNotFound(ref m) if m.contains("9999")));
    assert!(root.join("raw").join("0002.txt").exists());
    assert!(matches!(run_delete(root, &[]), Err(CoreError::InvalidState(_))));

    let outcome = run_delete(root, &["0002".to_string(), "0001".to_string()]).unwrap();
    assert_eq!(outcome.removed, vec!["0001", "0002"], "theo thứ tự tự nhiên");
    assert_eq!(outcome.kept_outputs, vec!["0001"]);
    let state = load_state(&paths).unwrap();
    assert_eq!(state.chapters.keys().collect::<Vec<_>>(), vec!["0003"]);
    assert!(!root.join("raw").join("0001.txt").exists());
    assert!(!root.join("raw").join("0002.txt").exists());
    assert!(!work_file(&paths, "0002", WorkKind::Draft).exists());
    assert_eq!(fs::read_to_string(paths.out_dir.join("0001.txt")).unwrap(), "dịch 1", "out/ giữ nguyên");
    // Quét lại không mọc lại chương đã xoá vì raw đã mất.
    run_init(root, "qt-ai").unwrap();
    assert_eq!(load_state(&paths).unwrap().chapters.keys().collect::<Vec<_>>(), vec!["0003"]);
}

#[test]
fn next_phat_chuong_dau_prompt_du_3_phan_state_translating() {
    let dir = make_story_dir(&[("0001", RAW), ("0002", "第二章")]);
    let root = dir.path();
    run_init(root, "qt-ai").unwrap();
    let paths = story_paths(root);
    let mut config = load_story_config(&paths).unwrap();
    config.glossary.get_mut("names").unwrap().insert("赵静文".into(), "Triệu Tĩnh Văn".into());
    config.glossary.get_mut("names").unwrap().insert("不出现".into(), "Không Xuất Hiện".into());
    save_story_config(&paths, &config).unwrap();

    let result = run_next(root).unwrap();
    assert_eq!(result.chapter_id, "0001");
    let prompt = fs::read_to_string(&result.prompt_path).unwrap();
    assert!(prompt.contains("dịch giả tiểu thuyết Trung Quốc"));
    assert!(prompt.contains("Triệu Tĩnh Văn"));
    assert!(!prompt.contains("Không Xuất Hiện"));
    assert!(prompt.contains("[[1]] 赵静文抬头。"));
    assert!(prompt.contains("0001.draft.md") && prompt.contains("0001.glossary.json"));
    // Thuật ngữ riêng của truyện (面板, 末世…) được khai vào nhóm common, không chỉ tên riêng.
    assert!(prompt.contains("skills|common") && prompt.contains("THUẬT NGỮ LẶP LẠI NHIỀU CHƯƠNG"));
    assert!(prompt.contains("phải phiên cùng âm"), "chỉ dẫn glossary: tên mới theo âm entry sẵn có");
    assert_eq!(load_state(&paths).unwrap().chapters["0001"].status, ChapterStatus::Translating);

    // từ chối phát chương mới khi còn translating
    let err = run_next(root).unwrap_err();
    assert!(matches!(err, CoreError::InvalidState(ref m) if m.contains("0001") && m.contains("translating")));

    // mất work/prompt.md (phiên chết) → phát lại đúng chương đó, không đổi state
    fs::remove_file(&result.prompt_path).unwrap();
    let again = run_next(root).unwrap();
    assert_eq!(again.chapter_id, "0001");
    assert!(again.prompt_path.exists());
    assert_eq!(load_state(&paths).unwrap().chapters["0001"].review_round, 0);
}

#[test]
fn next_prompt_buoc_rieng_cho_cap_xung_ho_va_neu_nhan_vat_chua_co_cap() {
    // Mọi tên đã có trong từ điển (không có tên mới) — agent vẫn phải khai cặp cho người chưa có cặp.
    let raw = "唐泽看向宁清伟：“你叫什么？”宁清伟低头：“大哥，我叫宁清伟。”孙婷站在唐泽身后。";
    let dir = make_story_dir(&[("0001", raw)]);
    run_init(dir.path(), "qt-ai").unwrap();
    let paths = story_paths(dir.path());
    let mut story = load_story_config(&paths).unwrap();
    let names = story.glossary.entry("names".to_string()).or_default();
    names.insert("唐泽".into(), "Đường Trạch".into());
    names.insert("宁清伟".into(), "Ninh Thanh Vĩ".into());
    names.insert("孙婷".into(), "Tôn Đình".into());
    let pairs = story.glossary.entry("addressing".to_string()).or_default();
    pairs.insert("孙婷→唐泽".into(), "em–chủ nhân".into());
    pairs.insert("唐泽→孙婷".into(), "tôi–cô".into());
    save_story_config(&paths, &story).unwrap();
    let prompt = fs::read_to_string(run_next(dir.path()).unwrap().prompt_path).unwrap();
    let agent = &prompt[prompt.find("# Việc của agent").unwrap()..];
    assert!(agent.contains("3. Cặp xưng hô — làm cả khi không có tên mới:"), "{agent}");
    // 唐泽 đã có cặp với 孙婷 nhưng chưa có với 宁清伟 → cả hai được nêu; 孙婷 không được nêu.
    let (_, rest) = agent.split_once("Nhân vật có mặt chưa có cặp xưng hô với ai trong chương:").expect("có danh sách");
    let line = rest.lines().next().unwrap();
    assert!(line.contains("宁清伟 (Ninh Thanh Vĩ)") && !line.contains("孙婷"), "{line}");
    assert!(agent.contains("Chỉ ghi {\"entries\": []} khi không có cả tên mới lẫn cặp xưng hô mới."), "{agent}");
    assert!(agent.contains("4. Chạy: qt-ai check"), "{agent}");
}

#[test]
fn next_prompt_co_muc_xung_ho_theo_cast_json() {
    let dir = make_story_dir(&[("0001", "贺静昭点头。贺老师很擅长包饺子。")]);
    run_init(dir.path(), "qt-ai").unwrap();
    let paths = story_paths(dir.path());
    let mut story = load_story_config(&paths).unwrap();
    story.glossary.entry("names".to_string()).or_default().insert("贺静昭".into(), "Hạ Tĩnh Chiêu".into());
    save_story_config(&paths, &story).unwrap();
    let mut cast = qt_ai_core::cast::Cast::default();
    cast.characters.insert(
        "贺静昭".into(),
        qt_ai_core::cast::Character { gender: Some(qt_ai_core::cast::Gender::Female), ..Default::default() },
    );
    qt_ai_core::cast::save_cast(&paths, &cast).unwrap();
    let next = run_next(dir.path()).unwrap();
    let prompt = fs::read_to_string(next.prompt_path).unwrap();
    assert!(prompt.contains("# Xưng hô") && prompt.contains("- 贺静昭 (Hạ Tĩnh Chiêu): nữ"), "{prompt}");
    assert!(prompt.contains("\"gender\": \"nam\" hoặc \"nữ\""), "chỉ dẫn agent khai giới");
    assert!(prompt.contains("quan hệ hai người đã khác lúc chốt cặp"), "chỉ dẫn agent khai đổi cặp theo trạng thái quan hệ");
}

#[test]
fn next_het_hang_doi_thi_bao() {
    let dir = make_story_dir(&[]);
    run_init(dir.path(), "qt-ai").unwrap();
    let err = run_next(dir.path()).unwrap_err();
    assert!(matches!(err, CoreError::InvalidState(ref m) if m.to_lowercase().contains("không còn chương")));
}

#[test]
fn next_bo_qua_chuong_toan_loi_tac_gia_va_cat_khoi_cuoi_chuong() {
    // Review 9 truyện 2026-12-04: lời tác giả (xin phiếu, xin nghỉ, cảm ngôn lên kệ) dịch ra rồi lọt vào bản phát hành.
    let dir = make_story_dir(&[
        ("0001", "第1章 上架感言\n\n这本书写了一个多月，明日总算要上架了。\n\n感谢书友们的支持，求首订！"),
        ("0002", "第2章 出关\n\n叶凡缓缓睁开双眼。\n\n他一步踏出，天地变色。\n\n（本章完）\n\nPS：爆更两章！求推荐票！"),
    ]);
    run_init(dir.path(), "qt-ai").unwrap();
    let paths = story_paths(dir.path());
    let result = run_next(dir.path()).unwrap();
    assert_eq!(result.chapter_id, "0002");
    let state = load_state(&paths).unwrap();
    let skipped = &state.chapters["0001"];
    assert_eq!(skipped.status, ChapterStatus::Skipped);
    assert!(skipped.reason.as_deref().unwrap().contains("Lời tác giả"));
    // Khối cuối chương cắt khỏi raw (prompt không còn), phần cắt lưu notes/ để xem lại.
    let raw = fs::read_to_string(dir.path().join("raw/0002.txt")).unwrap();
    assert_eq!(raw, "第2章 出关\n\n叶凡缓缓睁开双眼。\n\n他一步踏出，天地变色。\n");
    // Phần riêng của chương (raw đánh nhãn) không còn khối lời tác giả; phần luật vẫn nhắc 本章完 làm ví dụ.
    assert!(!result.chapter_text.contains("本章完") && !result.chapter_text.contains("推荐票"));
    let notes = fs::read_to_string(dir.path().join("notes/0002.txt")).unwrap();
    assert!(notes.contains("（本章完）") && notes.contains("PS：爆更两章"));
}

#[test]
fn next_hang_doi_chi_con_chuong_loi_tac_gia_thi_bao_het() {
    let dir = make_story_dir(&[("0001", "请假\n\n今天家里有事，断更一天，明天加更补上，书友们见谅。")]);
    run_init(dir.path(), "qt-ai").unwrap();
    let err = run_next(dir.path()).unwrap_err();
    assert!(matches!(err, CoreError::InvalidState(ref m) if m.to_lowercase().contains("không còn chương")));
    assert_eq!(load_state(&story_paths(dir.path())).unwrap().chapters["0001"].status, ChapterStatus::Skipped);
}

#[test]
fn next_chuong_loi_tac_gia_nguoi_dung_dua_lai_hang_doi_thi_dich() {
    // Nhận nhầm thì người dùng "Dịch lại" chương đã bỏ qua: lần này phát cho model, không bỏ qua lần nữa.
    let dir = make_story_dir(&[("0001", "请假\n\n今天家里有事，断更一天，明天加更补上，书友们见谅。")]);
    run_init(dir.path(), "qt-ai").unwrap();
    assert!(run_next(dir.path()).is_err());
    run_retry(dir.path(), "0001").unwrap();
    assert_eq!(run_next(dir.path()).unwrap().chapter_id, "0001");
}

const RAW2: &str = "赵静文抬头看向远方的高塔。\n\n她沉默了很久没有说话。";
const GOOD_DRAFT: &str =
    "[[1]] Triệu Tĩnh Văn ngẩng đầu nhìn về phía tòa tháp cao nơi xa.\n\n[[2]] Nàng im lặng hồi lâu không nói lời nào.";

/// init + next + ghi draft (và glossary.json nếu có) cho chương 0001.
fn story_with_draft(draft: &str, glossary_json: Option<&str>) -> TempDir {
    let dir = make_story_dir(&[("0001", RAW2)]);
    run_init(dir.path(), "qt-ai").unwrap();
    run_next(dir.path()).unwrap();
    let paths = story_paths(dir.path());
    fs::write(work_file(&paths, "0001", WorkKind::Draft), draft).unwrap();
    if let Some(json) = glossary_json {
        fs::write(work_file(&paths, "0001", WorkKind::Glossary), json).unwrap();
    }
    dir
}

const RAW_HO_DOAN: &str = "段正鸿抬头看向远方的高塔。\n\n他沉默了很久没有说话。";
const DRAFT_HO_DOAN: &str =
    "[[1]] Đoạn Chính Hồng ngẩng đầu nhìn về phía tòa tháp cao nơi xa.\n\n[[2]] Hắn im lặng hồi lâu không nói lời nào.";

/// init + next + bản nháp khai tên 段正鸿 đọc họ sai (Đoạn).
fn story_with_wrong_surname() -> TempDir {
    let dir = make_story_dir(&[("0001", RAW_HO_DOAN)]);
    run_init(dir.path(), "qt-ai").unwrap();
    run_next(dir.path()).unwrap();
    let paths = story_paths(dir.path());
    fs::write(work_file(&paths, "0001", WorkKind::Draft), DRAFT_HO_DOAN).unwrap();
    fs::write(
        work_file(&paths, "0001", WorkKind::Glossary),
        r#"{"entries":[{"source":"段正鸿","target":"Đoạn Chính Hồng","category":"names"}]}"#,
    )
    .unwrap();
    dir
}

#[test]
fn accept_sua_ho_doc_sai_theo_bang_ca_ban_dich_lan_glossary() {
    // Bảng "Họ đọc khác âm thường": 段 là Đoàn. Tên mới khai Đoạn → sửa trước khi ghi out và học vào glossary.
    let dir = story_with_wrong_surname();
    let paths = story_paths(dir.path());
    let result = run_accept(dir.path(), "0001", false).unwrap();
    let out = fs::read_to_string(dir.path().join("out/0001.txt")).unwrap();
    assert!(out.starts_with("Đoàn Chính Hồng ngẩng đầu") && !out.contains("Đoạn"), "{out}");
    assert_eq!(load_story_config(&paths).unwrap().glossary["names"]["段正鸿"], "Đoàn Chính Hồng");
    assert!(result.glossary_fixes.iter().any(|fix| fix.contains("Đoạn Chính Hồng → Đoàn Chính Hồng")), "{:?}", result.glossary_fixes);
}

#[test]
fn accept_giu_ho_theo_glossary_cua_truyen_khi_truyen_da_chon_cach_doc() {
    // Glossary của truyện đã có người cùng họ đọc Đoạn: giữ nhất quán trong truyện (lint báo để người dùng sửa cả loạt).
    let dir = story_with_wrong_surname();
    let paths = story_paths(dir.path());
    let mut story = load_story_config(&paths).unwrap();
    story.glossary.entry("names".to_string()).or_default().insert("段誉".to_string(), "Đoạn Dự".to_string());
    save_story_config(&paths, &story).unwrap();
    let result = run_accept(dir.path(), "0001", false).unwrap();
    let out = fs::read_to_string(dir.path().join("out/0001.txt")).unwrap();
    assert!(out.starts_with("Đoạn Chính Hồng"), "{out}");
    assert!(result.glossary_fixes.is_empty(), "{:?}", result.glossary_fixes);
}

#[test]
fn check_pass_khi_du_doan_sach_rule_du_dai() {
    let dir = story_with_draft(GOOD_DRAFT, None);
    let paths = story_paths(dir.path());
    let result = run_check(dir.path(), "0001").unwrap();
    assert!(result.pass && result.missing.is_empty() && result.violations.is_empty() && !result.accepted_with_warnings);
    assert_eq!(load_state(&paths).unwrap().chapters["0001"].status, ChapterStatus::Translating);
    let report: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(work_file(&paths, "0001", WorkKind::Check)).unwrap()).unwrap();
    assert_eq!(report["pass"], true);
}

#[test]
fn check_bat_thieu_doan_va_vi_pham_sinh_review_tang_round() {
    let dir = story_with_draft("[[1]] Triệu Tĩnh Văn ngẩng đầu nhìn 高塔 nơi xa.", None);
    let paths = story_paths(dir.path());
    let result = run_check(dir.path(), "0001").unwrap();
    assert!(!result.pass);
    assert_eq!(result.missing, vec![2]);
    assert!(result.violations.iter().any(|v| v.message.contains("CJK")));
    let review = fs::read_to_string(result.review_path.as_ref().unwrap()).unwrap();
    assert!(review.contains("[[2]] 她沉默了很久没有说话。"));
    assert!(review.contains("CJK") && review.contains("0001.draft.md"));
    assert!(regex::Regex::new(r"\[\[1\]\][^\n]*CJK").unwrap().is_match(&review));
    assert!(review.contains("GIỮ NGUYÊN toàn bộ nhãn"));
    assert_eq!(load_state(&paths).unwrap().chapters["0001"].review_round, 1);
    assert_eq!(result.issues[0], "[[2]] thiếu đoạn");
    assert!(result.issues[1].starts_with("[[1]] CJK còn sót"));
}

#[test]
fn check_qua_ngan_fail_theo_min_ratio() {
    let dir = story_with_draft("[[1]] Nàng nhìn.\n\n[[2]] Nàng im.", None);
    let result = run_check(dir.path(), "0001").unwrap();
    assert!(!result.pass && result.ratio < 0.75);
    assert!(result.issues.iter().any(|i| i.starts_with("Quá ngắn")));
}

#[test]
fn check_het_vong_con_thieu_doan_thi_error() {
    let dir = story_with_draft("[[1]] 高塔", None);
    for _ in 0..3 {
        assert!(!run_check(dir.path(), "0001").unwrap().pass);
    }
    let result = run_check(dir.path(), "0001").unwrap();
    assert!(result.escalated_to_error && !result.pass);
    let chapter = &load_state(&story_paths(dir.path())).unwrap().chapters["0001"];
    assert_eq!(chapter.status, ChapterStatus::Error);
    assert!(chapter.reason.as_deref().unwrap().starts_with("Quá 3 vòng review vẫn chưa đạt"));
}

#[test]
fn rule_chi_canh_bao_khong_lam_truot_check_khong_tang_vong_nhung_accept_ghi_warnings() {
    let dir = story_with_draft(
        "[[1]] Triệu Tĩnh Văn ngẩng đầu nhìn về tòa tháp cao nơi xa, rồi ân một tiếng.\n\n[[2]] “Ân. Nàng im lặng hồi lâu không nói lời nào.”",
        None,
    );
    let paths = story_paths(dir.path());
    let result = run_check(dir.path(), "0001").unwrap();
    assert!(result.pass && result.violations.is_empty() && result.issues.is_empty(), "{:?}", result.issues);
    assert_eq!(result.advisories.len(), 2, "{:?}", result.advisories);
    assert!(result.advisories[0].starts_with("[[1]]") && result.advisories[0].contains("ân một tiếng"));
    assert!(result.advisories[1].starts_with("[[2]]") && result.advisories[1].contains("không phiên âm Ân"));
    assert_eq!(load_state(&paths).unwrap().chapters["0001"].review_round, 0);
    let accepted = run_accept(dir.path(), "0001", false).unwrap();
    assert_eq!(accepted.warnings, result.advisories);
    assert_eq!(load_state(&paths).unwrap().chapters["0001"].warnings.as_ref().unwrap(), &result.advisories);
}

#[test]
fn bay_dong_am_so_doan_raw_voi_doan_dich_cung_nhan() {
    let raw = "他一刀斩下了敌人的头颅，鲜血溅了一地。\n\n“呵，好得很！”他看着满地狼藉，冷冷地说道。";
    let draft = "[[1]] Hắn vung đao chém đứt đầu lâu kẻ địch, máu tươi văng khắp mặt đất.\n\n[[2]] “Hừ, tốt lắm!” Hắn nhìn cảnh hỗn loạn khắp nơi, lạnh lùng nói.";
    let dir = story_with_glossary(raw, &[], draft);
    let result = run_check(dir.path(), "0001").unwrap();
    assert!(!result.pass);
    assert_eq!(result.violations.len(), 1, "{:?}", result.violations);
    assert!(result.issues[0].starts_with("[[1]]") && result.issues[0].contains("đầu lâu"), "{:?}", result.issues);
    assert_eq!(result.advisories.len(), 1, "{:?}", result.advisories);
    assert!(result.advisories[0].starts_with("[[2]] 呵 là cười khẩy"), "{:?}", result.advisories);
}

#[test]
fn check_het_vong_chi_con_vi_pham_thi_pass_kem_canh_bao_accept_ghi_warnings() {
    let dir = story_with_draft(
        "[[1]] Triệu Tĩnh Văn ngẩng đầu, trong não hải hiện lên tòa tháp cao nơi xa.\n\n[[2]] Nàng im lặng hồi lâu không nói lời nào.",
        None,
    );
    let paths = story_paths(dir.path());
    for _ in 0..3 {
        assert!(!run_check(dir.path(), "0001").unwrap().pass);
    }
    let result = run_check(dir.path(), "0001").unwrap();
    assert!(result.pass && result.accepted_with_warnings && !result.escalated_to_error);
    assert_eq!(result.issues.len(), 1);
    assert!(result.issues[0].starts_with("[[1]]") && result.issues[0].contains("não hải"), "{:?}", result.issues);
    assert_eq!(load_state(&paths).unwrap().chapters["0001"].status, ChapterStatus::Translating);
    let accepted = run_accept(dir.path(), "0001", false).unwrap();
    assert_eq!(accepted.warnings, result.issues);
    let chapter = &load_state(&paths).unwrap().chapters["0001"];
    assert_eq!(chapter.status, ChapterStatus::Done);
    assert_eq!(chapter.warnings.as_ref().unwrap(), &result.issues);
}

#[test]
fn check_bao_doan_con_han_tu_theo_nhan() {
    let dir = story_with_draft(
        "[[1]] Triệu Tĩnh Văn ngẩng đầu nhìn tòa tháp cao nơi xa.\n\n[[2]] Nàng im lặng hồi lâu, tai濡目染 không nói lời nào.",
        None,
    );
    let result = run_check(dir.path(), "0001").unwrap();
    assert!(!result.pass);
    assert_eq!(result.untranslated, vec![2]);
    assert!(result.issues.iter().any(|i| i.starts_with("[[2]] CJK còn sót")), "{:?}", result.issues);
}

#[test]
fn check_ngoac_kep_goc_trung_khong_tinh_la_han_tu() {
    let dir = story_with_draft(
        "[[1]] Triệu Tĩnh Văn ngẩng đầu nhìn tòa tháp cao nơi xa, tay cầm 《Kiếm Phổ》.\n\n[[2]] Nàng im lặng hồi lâu không nói lời nào.",
        None,
    );
    assert!(run_check(dir.path(), "0001").unwrap().untranslated.is_empty());
}

#[test]
fn check_het_vong_con_han_tu_thi_error_khong_chot_kem_canh_bao() {
    let dir = story_with_draft(
        "[[1]] Triệu Tĩnh Văn ngẩng đầu nhìn tòa tháp cao nơi xa.\n\n[[2]] Nàng im lặng hồi lâu, chạy得 không nói lời nào.",
        None,
    );
    for _ in 0..3 {
        assert!(!run_check(dir.path(), "0001").unwrap().pass);
    }
    let result = run_check(dir.path(), "0001").unwrap();
    assert!(result.escalated_to_error && !result.pass && !result.accepted_with_warnings);
    let chapter = &load_state(&story_paths(dir.path())).unwrap().chapters["0001"];
    assert_eq!(chapter.status, ChapterStatus::Error);
    assert!(chapter.reason.as_deref().unwrap().contains("còn chữ Hán ở [[2]]"), "{:?}", chapter.reason);
}

#[test]
fn accept_khong_force_tu_choi_khi_con_han_tu() {
    let dir = story_with_draft(
        "[[1]] Triệu Tĩnh Văn ngẩng đầu nhìn tòa tháp cao nơi xa.\n\n[[2]] Nàng im lặng hồi lâu, chạy得 không nói lời nào.",
        None,
    );
    let err = run_accept(dir.path(), "0001", false).unwrap_err();
    assert!(matches!(err, CoreError::InvalidState(ref m) if m.contains("chưa qua check")), "{err:?}");
    assert!(!story_paths(dir.path()).out_dir.join("0001.txt").exists());
}

/// Chương đã Chốt --force với chữ Hán cố ý giữ ở đoạn [[2]].
fn story_chot_con_han() -> TempDir {
    let dir = story_with_draft(
        "[[1]] Triệu Tĩnh Văn ngẩng đầu nhìn tòa tháp cao nơi xa.\n\n[[2]] Nàng viết chữ “攜” trong “攜帶” rồi im lặng hồi lâu.",
        None,
    );
    run_accept(dir.path(), "0001", true).unwrap();
    dir
}

fn han_warnings_of(paths: &StoryPaths) -> Vec<String> {
    let warnings = load_state(paths).unwrap().chapters["0001"].warnings.clone().unwrap_or_default();
    warnings.into_iter().filter(|w| w.contains("CJK còn sót")).collect()
}

#[test]
fn sync_han_warnings_het_chu_han_thi_go_canh_bao() {
    let dir = story_chot_con_han();
    let paths = story_paths(dir.path());
    assert_eq!(han_warnings_of(&paths).len(), 1);
    assert!(sync_han_warnings(dir.path(), "0001", "Chương 1\n\nNàng viết chữ “Huề” trong “Huề Đái”.\n").unwrap());
    assert!(han_warnings_of(&paths).is_empty());
}

#[test]
fn sync_han_warnings_con_chu_han_thi_canh_bao_theo_dong_cua_ban_moi() {
    let dir = story_chot_con_han();
    let paths = story_paths(dir.path());
    let text = "Dòng một.\n\nDòng hai.\r\n\r\nNàng viết chữ “攜”.\n";
    assert!(sync_han_warnings(dir.path(), "0001", text).unwrap());
    assert_eq!(han_warnings_of(&paths), vec!["[[3]] CJK còn sót (chưa dịch hết!) — \"Nàng viết chữ “攜”.\"".to_string()]);
}

#[test]
fn sync_han_warnings_giu_canh_bao_khac_va_khong_ghi_khi_khong_doi() {
    let dir = story_with_draft(GOOD_DRAFT, None);
    run_accept(dir.path(), "0001", true).unwrap();
    let paths = story_paths(dir.path());
    let mut state = load_state(&paths).unwrap();
    state.chapters.get_mut("0001").unwrap().warnings = Some(vec!["[[1]] Từ cấm — \"câu\"".to_string()]);
    save_state(&paths, &state).unwrap();
    let before = fs::read_to_string(&paths.state_json).unwrap();
    assert!(!sync_han_warnings(dir.path(), "0001", "Bản sạch.\n").unwrap());
    assert_eq!(fs::read_to_string(&paths.state_json).unwrap(), before);
    assert_eq!(load_state(&paths).unwrap().chapters["0001"].warnings.as_ref().unwrap().len(), 1);
}

#[test]
fn sync_han_warnings_bo_qua_chuong_chua_chot() {
    let dir = story_with_draft(GOOD_DRAFT, None);
    let paths = story_paths(dir.path());
    assert!(!sync_han_warnings(dir.path(), "0001", "Chữ “攜”.\n").unwrap());
    assert_eq!(load_state(&paths).unwrap().chapters["0001"].warnings, None);
    assert!(!sync_han_warnings(dir.path(), "9999", "Chữ “攜”.\n").unwrap());
}

/// Đoạn [[2]] của GOOD_DRAFT bị hub đọc nhầm Windows-1252 (mojibake).
const GARBLED_DRAFT: &str = "[[1]] Triệu Tĩnh Văn ngẩng đầu nhìn về phía tòa tháp cao nơi xa.\n\n[[2]] NÃ\u{a0}ng im láº·ng há»“i lÃ¢u khÃ´ng nÃ³i lá»\u{9d}i nÃ\u{a0}o.";

#[test]
fn check_bao_doan_loi_ma_hoa_theo_nhan_va_ghi_review() {
    let dir = story_with_draft(GARBLED_DRAFT, None);
    let result = run_check(dir.path(), "0001").unwrap();
    assert!(!result.pass && !result.accepted_with_warnings);
    assert_eq!(result.garbled, vec![2]);
    assert!(result.untranslated.is_empty());
    assert!(
        result.issues.iter().any(|i| i.starts_with("[[2]] Chữ lỗi mã hoá (mojibake, vd \"ChÆ°Æ¡ng\") — phải dịch/ghi lại bằng UTF-8")),
        "{:?}",
        result.issues
    );
    let review = fs::read_to_string(result.review_path.unwrap()).unwrap();
    assert!(review.contains("- [[2]] (dòng 3 trong bản lắp): Chữ lỗi mã hoá (mojibake"), "{review}");
    let report = fs::read_to_string(work_file(&story_paths(dir.path()), "0001", WorkKind::Check)).unwrap();
    assert!(report.contains("\"garbled\": [\n    2\n  ]"), "{report}");
    // Bản dịch đúng thì không dính.
    assert!(run_check(story_with_draft(GOOD_DRAFT, None).path(), "0001").unwrap().garbled.is_empty());
}

#[test]
fn check_bao_am_tiet_hong_la_vi_pham_mem_vao_soat() {
    let draft = "[[1]] Triệu Tĩnh Văn ngẩng đầu nhìn về phía tòa tháp cao nơi xa.\n\n[[2]] Nàng im lặng hồi lâu, mồhôi lấm tấm, không nói lời nào.";
    let dir = story_with_draft(draft, None);
    let result = run_check(dir.path(), "0001").unwrap();
    assert!(!result.pass);
    assert!(result.garbled.is_empty() && result.untranslated.is_empty(), "không phải lỗi cứng");
    assert!(
        result.issues.iter().any(|i| i.starts_with("[[2]] Âm tiết không có trong tiếng Việt: “mồhôi” — sửa đúng chính tả")),
        "{:?}",
        result.issues
    );
    let review = fs::read_to_string(result.review_path.unwrap()).unwrap();
    assert!(review.contains("Âm tiết không có trong tiếng Việt: “mồhôi”"), "{review}");
    // Bản dịch đúng thì không dính.
    let clean = run_check(story_with_draft(GOOD_DRAFT, None).path(), "0001").unwrap();
    assert!(!clean.issues.iter().any(|i| i.contains("Âm tiết không có")), "{:?}", clean.issues);
}

#[test]
fn check_bat_doan_hong_le_trong_chuong_dai_khong_can_ca_chuong_vuot_nguong() {
    let long = "Triệu Tĩnh Văn ngẩng đầu nhìn về phía tòa tháp cao nơi xa, gió thổi lạnh buốt qua vạt áo. ".repeat(6);
    let dir = story_with_draft(&format!("[[1]] {long}\n\n[[2]] Nàng Ä‘ứng im lặng hồi lâu không nói lời nào."), None);
    let result = run_check(dir.path(), "0001").unwrap();
    assert_eq!(result.garbled, vec![2]);
    assert!(!result.pass);
    let dir = story_with_draft(&format!("[[1]] {long}\n\n[[2]] Nàng im lặng nhÆ° váº\u{ad}y hồi lâu không nói lời nào."), None);
    assert_eq!(run_check(dir.path(), "0001").unwrap().garbled, vec![2], "ư hỏng (Æ°) cũng tính");
}

#[test]
fn check_het_vong_con_loi_ma_hoa_thi_error_khong_chot_kem_canh_bao() {
    let dir = story_with_draft(GARBLED_DRAFT, None);
    for _ in 0..3 {
        assert!(!run_check(dir.path(), "0001").unwrap().pass);
    }
    let result = run_check(dir.path(), "0001").unwrap();
    assert!(result.escalated_to_error && !result.pass && !result.accepted_with_warnings);
    let chapter = &load_state(&story_paths(dir.path())).unwrap().chapters["0001"];
    assert_eq!(chapter.status, ChapterStatus::Error);
    assert!(chapter.reason.as_deref().unwrap().contains("chữ lỗi mã hoá ở [[2]]"), "{:?}", chapter.reason);
}

#[test]
fn accept_khong_force_tu_choi_khi_con_loi_ma_hoa() {
    let dir = story_with_draft(GARBLED_DRAFT, None);
    let err = run_accept(dir.path(), "0001", false).unwrap_err();
    assert!(matches!(err, CoreError::InvalidState(ref m) if m.contains("chưa qua check")), "{err:?}");
    assert!(!story_paths(dir.path()).out_dir.join("0001.txt").exists());
}

const RAW_DOAN: &str = "段锋带着人进了城。\n\n李贤和李显并肩走来。\n\n段锋点了点头。";

/// Chương 0001 với raw cho trước, glossary truyện nhóm names, draft đã ghi.
fn story_with_glossary(raw: &str, names: &[(&str, &str)], draft: &str) -> TempDir {
    let dir = make_story_dir(&[("0001", raw)]);
    run_init(dir.path(), "qt-ai").unwrap();
    let paths = story_paths(dir.path());
    let mut story = load_story_config(&paths).unwrap();
    let group = story.glossary.entry("names".to_string()).or_default();
    for (source, target) in names {
        group.insert(source.to_string(), target.to_string());
    }
    save_story_config(&paths, &story).unwrap();
    run_next(dir.path()).unwrap();
    fs::write(work_file(&paths, "0001", WorkKind::Draft), draft).unwrap();
    dir
}

#[test]
fn ten_lech_dau_glossary_khong_bat_soat_accept_tu_sua_theo_glossary() {
    let dir = story_with_glossary(
        RAW_DOAN,
        &[("段锋", "Đoàn Phong")],
        "[[1]] Đoàn Phong dẫn người vào thành.\n\n[[2]] Lý Hiền và Lý Hiển sóng vai đi tới.\n\n[[3]] Đoạn Phong gật gật đầu, Đoạn Phong cười.",
    );
    let result = run_check(dir.path(), "0001").unwrap();
    assert!(result.pass && result.issues.is_empty(), "{:?}", result.issues);
    let accepted = run_accept(dir.path(), "0001", false).unwrap();
    assert_eq!(accepted.glossary_fixes, vec!["Đoạn Phong → Đoàn Phong"]);
    assert!(accepted.warnings.is_empty(), "{:?}", accepted.warnings);
    let out = fs::read_to_string(&accepted.out_path).unwrap();
    assert!(out.contains("Đoàn Phong gật gật đầu, Đoàn Phong cười.") && !out.contains("Đoạn"), "{out}");
    // Lý Hiền / Lý Hiển không có entry → giữ nguyên.
    assert!(out.contains("Lý Hiền và Lý Hiển"), "{out}");
}

#[test]
fn accept_tu_sua_ten_glossary_lech_hoa_thuong() {
    let dir = story_with_glossary(
        "巴司空笑了笑，转身离开。\n\n他沉默了很久没有说话。",
        &[("巴司空", "Ba Tư Không")],
        "[[1]] Lúc ấy Ba Tư không cười cười, quay người rời đi.\n\n[[2]] Hắn im lặng hồi lâu không nói lời nào.",
    );
    let accepted = run_accept(dir.path(), "0001", true).unwrap();
    assert!(accepted.glossary_fixes.contains(&"Ba Tư không → Ba Tư Không".to_string()), "{:?}", accepted.glossary_fixes);
    let out = fs::read_to_string(&accepted.out_path).unwrap();
    assert!(out.contains("Lúc ấy Ba Tư Không cười cười, quay người rời đi."), "{out}");
}

#[test]
fn accept_doi_tu_xung_ban_thanh_bon_tru_khi_glossary_ghi_ban() {
    let raw = "本宫要进城。\n\n本座和本喵并肩走来。\n\n他看了看文本。";
    let draft = "[[1]] Bản cung muốn vào thành.\n\n[[2]] Bản tọa và bản miêu sóng vai đi tới.\n\n[[3]] Hắn nhìn văn bản quan trọng.";
    let dir = story_with_glossary(raw, &[("本喵", "bản miêu")], draft);
    let accepted = run_accept(dir.path(), "0001", true).unwrap();
    assert_eq!(accepted.self_ref_fixes, 2);
    let out = fs::read_to_string(&accepted.out_path).unwrap();
    assert!(out.contains("Bổn cung muốn vào thành.") && out.contains("Bổn tọa và bản miêu"), "{out}");
    assert!(out.contains("văn bản quan trọng"), "{out}");
}

#[test]
fn accept_hoc_cap_xung_ho_khai_ban_cung_thanh_bon_cung() {
    let raw = "武则天看向薛绍：“本宫问你。”\n\n薛绍低头。";
    let draft = "[[1]] Võ Tắc Thiên nhìn Tiết Thiệu: “Bản cung hỏi ngươi.”\n\n[[2]] Tiết Thiệu cúi đầu.";
    let dir = story_with_glossary(raw, &[("武则天", "Võ Tắc Thiên"), ("薛绍", "Tiết Thiệu")], draft);
    let paths = story_paths(dir.path());
    let entries = r#"{"entries": [{"source": "武则天→薛绍", "target": "bản cung–ngươi", "category": "addressing"}]}"#;
    fs::write(work_file(&paths, "0001", WorkKind::Glossary), entries).unwrap();
    let accepted = run_accept(dir.path(), "0001", true).unwrap();
    assert_eq!(accepted.self_ref_fixes, 1);
    let story = load_story_config(&paths).unwrap();
    assert_eq!(story.glossary["addressing"]["武则天→薛绍"], "bổn cung–ngươi", "{:?}", story.glossary.get("addressing"));
}

#[test]
fn check_bat_ten_viet_gan_dung_glossary_va_review_co_muc_bat_buoc() {
    let raw = "毛千亦走了进来。\n\n苏小白和林青云并肩走来。\n\n延禧宫的灯亮了。";
    let names = [
        ("毛千亦", "Mao Thiên Dịch"),
        ("苏小白", "Tô Tiểu Bạch"),
        ("林青云", "Lâm Thanh Vân"),
        ("林青峰", "Lâm Thanh Phong"),
        ("延禧宫", "Diên Hi Cung"),
    ];
    let draft = "[[1]] Mao Thiên Dực bước vào.\n\n[[2]] Tô Tiểu Bạc cùng Lâm Thanh Phong sóng vai đi tới.\n\n[[3]] Đèn ở Diên Hy Cung đã sáng.";
    let dir = story_with_glossary(raw, &names, draft);
    let paths = story_paths(dir.path());
    let result = run_check(dir.path(), "0001").unwrap();
    assert!(!result.pass);
    // Bắt: Dực ↔ Dịch, Bạc ↔ Bạch. Không bắt: "Lâm Thanh Phong" trùng target 林青峰; Hy/Hi là một âm.
    assert_eq!(
        result.issues,
        vec![
            "[[1]] Tên theo glossary: 毛千亦 là `Mao Thiên Dịch`, bản dịch viết `Mao Thiên Dực` — \"Mao Thiên Dực bước vào.\"",
            "[[2]] Tên theo glossary: 苏小白 là `Tô Tiểu Bạch`, bản dịch viết `Tô Tiểu Bạc` — \"Tô Tiểu Bạc cùng Lâm Thanh Phong sóng vai đi tới.\"",
        ]
    );
    let review = fs::read_to_string(work_file(&paths, "0001", WorkKind::Review)).unwrap();
    assert!(review.starts_with("# Tên theo từ điển — BẮT BUỘC sửa"), "{review}");
    assert!(!review.contains("# Vi phạm rule"), "không có vi phạm rule khác thì không có mục đó");
}

/// Tên có dấu câu (`Honkai: Star Rail`, `Portgas D. Ace`): bản dịch tách từ theo chữ cái (bỏ dấu câu) còn target tách
/// theo dấu cách (giữ dấu câu) → không bao giờ khớp đúng, `honkai` ↔ `honkai:` lệch 1 ký tự nên bị coi là viết gần
/// đúng. Sổ Tay Tiến Hoá Thế Giới 2026-12-04: ch.540 viết đúng y từ điển vẫn dính 4 vi phạm, agent dừng phiên để hỏi.
#[test]
fn check_khong_bat_oan_ten_co_dau_cau_viet_dung_y_glossary() {
    let raw = "星铁宇宙的天才很多。\n\n波特卡斯·D·艾斯笑了。\n\n毛千亦走了进来。";
    let names = [("星铁", "Honkai: Star Rail"), ("波特卡斯·D·艾斯", "Portgas D. Ace"), ("毛千亦", "Mao Thiên Dịch")];
    let draft = "[[1]] Vũ trụ Honkai: Star Rail có rất nhiều thiên tài.\n\n[[2]] Portgas D. Ace bật cười.\n\n[[3]] Mao Thiên Dực bước vào.";
    let dir = story_with_glossary(raw, &names, draft);
    let result = run_check(dir.path(), "0001").unwrap();
    assert_eq!(
        result.issues,
        vec!["[[3]] Tên theo glossary: 毛千亦 là `Mao Thiên Dịch`, bản dịch viết `Mao Thiên Dực` — \"Mao Thiên Dực bước vào.\""],
        "chỉ bắt tên lệch thật"
    );
    // Tên có dấu câu mà viết lệch thật thì vẫn bắt.
    let dir = story_with_glossary("星铁宇宙的天才很多。", &names[..1], "[[1]] Vũ trụ Honkai: Star Rial có rất nhiều thiên tài.");
    let result = run_check(dir.path(), "0001").unwrap();
    assert!(
        result.issues.iter().any(|issue| issue.contains("là `Honkai: Star Rail`, bản dịch viết `Honkai: Star Rial`")),
        "{:?}",
        result.issues
    );
}

#[test]
fn check_khong_bat_ten_gan_dung_khi_ten_ngan_hoac_viet_thuong() {
    // Tên 2 tiếng và target có tiếng viết thường hay trùng ngẫu nhiên với từ khác → không xét.
    let raw = "神都很大。\n\n他修到了筑基期。";
    let names = [("神都", "Thần Đô"), ("筑基期", "Trúc Cơ kỳ")];
    let dir = story_with_glossary(raw, &names, "[[1]] Nhân Đồ rất lớn.\n\n[[2]] Hắn tu tới Trúc Cơ sơ kỳ.");
    let result = run_check(dir.path(), "0001").unwrap();
    assert!(result.pass, "{:?}", result.issues);
}

#[test]
fn check_khong_bat_ten_lech_khi_la_target_cua_entry_khac_trong_doan() {
    // 李贤 Lý Hiền và 李显 Lý Hiển là hai người: "Lý Hiển" đúng là 李显, không phải viết sai 李贤.
    let dir = story_with_glossary(
        RAW_DOAN,
        &[("段锋", "Đoàn Phong"), ("李贤", "Lý Hiền"), ("李显", "Lý Hiển")],
        "[[1]] Đoàn Phong dẫn người vào thành.\n\n[[2]] Lý Hiển và Lý Hiền sóng vai đi tới.\n\n[[3]] Đoàn Phong gật gật đầu.",
    );
    let result = run_check(dir.path(), "0001").unwrap();
    assert!(result.pass, "{:?}", result.issues);
}

#[test]
fn check_khong_bat_ten_lech_khi_key_khong_nam_trong_raw_cua_doan_do() {
    // Đoạn 2 không có 段锋 trong raw → "Đoạn" ở đó không bị so với entry.
    let dir = story_with_glossary(
        "段锋带着人进了城。\n\n这一段路很长。",
        &[("段锋", "Đoàn Phong")],
        "[[1]] Đoàn Phong dẫn người vào thành.\n\n[[2]] Đoạn Phong cảnh đường này rất dài.",
    );
    assert!(run_check(dir.path(), "0001").unwrap().pass);
}

#[test]
fn accept_khong_hoc_ten_moi_trai_am_ho_da_chot() {
    let raw = "段誉看向段延庆。\n\n段正淳也来了。";
    let glossary = r#"{"entries":[{"source":"段延庆","target":"Đoạn Duyên Khánh","category":"names"},{"source":"段正淳","target":"Đoàn Chính Thuần","category":"names"}]}"#;
    let dir = story_with_glossary(
        raw,
        &[("段誉", "Đoàn Dự")],
        "[[1]] Đoàn Dự nhìn về phía Đoạn Duyên Khánh.\n\n[[2]] Đoàn Chính Thuần cũng đã tới.",
    );
    let paths = story_paths(dir.path());
    fs::write(work_file(&paths, "0001", WorkKind::Glossary), glossary).unwrap();
    let result = run_accept(dir.path(), "0001", false).unwrap();
    // 段 nằm trong bảng họ của prompt: tên khai Đoạn được sửa thành Đoàn (cả out) rồi mới học.
    assert_eq!(result.added_glossary, 2);
    let story = load_story_config(&paths).unwrap();
    assert_eq!(story.glossary["names"]["段正淳"], "Đoàn Chính Thuần");
    assert_eq!(story.glossary["names"]["段延庆"], "Đoàn Duyên Khánh");
    assert!(fs::read_to_string(&result.out_path).unwrap().contains("nhìn về phía Đoàn Duyên Khánh"));
}

#[test]
fn accept_hoc_glossary_khi_out_con_ban_dich_cua_chuong_da_xoa() {
    // Xoá chương giữ out/<id>.txt mà xoá raw/<id>.txt: lượt rà chương cũ lúc chốt (mục mới trái cách dịch cũ)
    // phải bỏ qua bản dịch mồ côi, không được làm hỏng accept vì thiếu raw.
    let glossary = r#"{"entries":[{"source":"段正淳","target":"Đoàn Chính Thuần","category":"names"}]}"#;
    let dir = story_with_glossary("段正淳也来了。", &[], "[[1]] Đoàn Chính Thuần cũng đã tới.");
    let paths = story_paths(dir.path());
    fs::create_dir_all(&paths.out_dir).unwrap();
    fs::write(paths.out_dir.join("0000_书籍信息与简介.txt"), "Giới thiệu sách.\n").unwrap();
    fs::write(work_file(&paths, "0001", WorkKind::Glossary), glossary).unwrap();
    let result = run_accept(dir.path(), "0001", false).unwrap();
    assert_eq!(result.added_glossary, 1);
    assert_eq!(load_state(&paths).unwrap().chapters["0001"].status, ChapterStatus::Done);
}

#[test]
fn check_bat_sai_gioi_va_loi_goi_tho_theo_nhan() {
    let dir = story_with_glossary(
        "贺静昭帮忙洗菜。\n\n“贺老师很擅长包饺子。”\n\n“学弟，你不要吓学姐好不好！”",
        &[("贺静昭", "Hạ Tĩnh Chiêu")],
        "[[1]] Hạ Tĩnh Chiêu giúp rửa rau.\n\n[[2]] “Thầy Hạ rất khéo gói sủi cảo.”\n\n[[3]] “Đàn em, cậu đừng dọa đàn chị có được không!”",
    );
    let paths = story_paths(dir.path());
    let mut cast = qt_ai_core::cast::Cast::default();
    cast.characters.insert(
        "贺静昭".into(),
        qt_ai_core::cast::Character { gender: Some(qt_ai_core::cast::Gender::Female), ..Default::default() },
    );
    qt_ai_core::cast::save_cast(&paths, &cast).unwrap();
    let result = run_check(dir.path(), "0001").unwrap();
    assert!(!result.pass);
    assert_eq!(result.issues.len(), 2, "{:?}", result.issues);
    assert!(result.issues[0].starts_with("[[2]] Sai giới: 贺老师 là 贺静昭 (nữ) → `cô Hạ`, bản dịch viết `Thầy Hạ`"), "{:?}", result.issues);
    assert!(result.issues[1].starts_with("[[3]] Danh xưng thô trong thoại: `Đàn em`"), "{:?}", result.issues);
}

#[test]
fn check_draft_mat_sach_nhan_coi_nhu_thieu_toan_bo() {
    let dir = story_with_draft("Bản dịch không có nhãn nào cả.", None);
    assert_eq!(run_check(dir.path(), "0001").unwrap().missing, vec![1, 2]);
}

#[test]
fn accept_ghi_out_sach_nhan_merge_glossary_don_work_state_done() {
    let glossary = r#"{"entries":[{"source":"赵静文","target":"Triệu Tĩnh Văn","category":"names"},{"source":"不在raw","target":"Bịa","category":"names"},{"source":"高塔","target":"không có trong dịch","category":"places"}]}"#;
    let dir = story_with_draft(GOOD_DRAFT, Some(glossary));
    let paths = story_paths(dir.path());
    let result = run_accept(dir.path(), "0001", false).unwrap();
    assert!(result.out_path.ends_with("0001.txt"));
    let out = fs::read_to_string(&result.out_path).unwrap();
    assert!(out.contains("Triệu Tĩnh Văn ngẩng đầu") && !out.contains("[["));
    assert!(out.ends_with(".\n"));
    assert_eq!(result.added_glossary, 1);
    assert!(result.warnings.is_empty());
    let story = load_story_config(&paths).unwrap();
    assert_eq!(story.glossary["names"]["赵静文"], "Triệu Tĩnh Văn");
    assert_eq!(story.auto_glossary_log.len(), 1);
    assert_eq!(story.auto_glossary_log[0].chapter, "0001");
    assert!(paths.story_json.with_extension("json.bak").exists());
    let chapter = &load_state(&paths).unwrap().chapters["0001"];
    assert_eq!(chapter.status, ChapterStatus::Done);
    assert!(chapter.warnings.is_none());
    for kind in WORK_KINDS {
        assert!(!work_file(&paths, "0001", kind).exists());
    }
}

#[test]
fn accept_check_fail_thi_tu_choi_force_thi_qua_va_ghi_warnings() {
    let dir = story_with_draft("[[1]] Triệu Tĩnh Văn ngẩng đầu nhìn 高塔.", None);
    let err = run_accept(dir.path(), "0001", false).unwrap_err();
    assert!(matches!(err, CoreError::InvalidState(ref m) if m.contains("chưa qua check") && m.contains("--force")));
    let forced = run_accept(dir.path(), "0001", true).unwrap();
    assert!(forced.out_path.exists());
    assert!(forced.warnings.iter().any(|w| w == "[[2]] thiếu đoạn"));
}

// ---- accept: học giới, siết cặp xưng hô mới, đổi cặp theo mốc chương ----

use qt_ai_core::cast::{load_cast, save_cast, AddressChange, AddressTimeline, Cast, Character, EntrySource, Gender};

const RAW_CAST: &str = "许浪看着苏雨。她笑了。\n\n保安走过来。他点头。";
const DRAFT_CAST: &str = "[[1]] Hứa Lãng nhìn Tô Vũ. Cô cười.\n\n[[2]] Bảo vệ đi tới. Hắn gật đầu.";

/// Chương `id` với glossary truyện (names + addressing) cho trước, draft sạch, glossary.json đề xuất.
fn story_for_accept(names: &[(&str, &str)], addressing: &[(&str, &str)], entries: &str) -> TempDir {
    let dir = story_with_glossary(RAW_CAST, names, DRAFT_CAST);
    let paths = story_paths(dir.path());
    let mut story = load_story_config(&paths).unwrap();
    // Cảnh đô thị (bảo vệ, `tôi–cô`): truyện cổ đại không học cặp kiểu hiện đại.
    story.genre.setting = qt_ai_core::story::GenreSetting::Modern;
    let group = story.glossary.entry("addressing".to_string()).or_default();
    for (source, target) in addressing {
        group.insert(source.to_string(), target.to_string());
    }
    save_story_config(&paths, &story).unwrap();
    fs::write(work_file(&paths, "0001", WorkKind::Glossary), format!("{{\"entries\":{entries}}}")).unwrap();
    dir
}

#[test]
fn accept_hoc_gioi_tinh_khi_raw_co_can_cu() {
    let entries = r#"[
        {"source":"苏雨","target":"Tô Vũ","category":"names","gender":"nữ"},
        {"source":"许浪","category":"names","gender":"nam"},
        {"source":"不在","category":"names","gender":"nữ"}
    ]"#;
    let dir = story_for_accept(&[("许浪", "Hứa Lãng")], &[], entries);
    run_accept(dir.path(), "0001", false).unwrap();
    let cast = load_cast(&story_paths(dir.path()));
    assert_eq!(cast.gender_of("苏雨"), Some(Gender::Female));
    assert_eq!(cast.characters["苏雨"].chapter, "0001");
    assert_eq!(cast.gender_of("许浪"), Some(Gender::Male), "nhân vật đã có trong từ điển được khai lại giới");
    assert!(!cast.characters.contains_key("不在"), "tên không có trong raw/từ điển thì bỏ");
}

#[test]
fn accept_khong_hoc_gioi_thieu_can_cu_va_ghi_tranh_chap_khi_khai_nguoc() {
    // Raw không có 她/女… nào → khai "nữ" cho 许浪 bị bỏ (chưa có giới) hoặc ghi tranh chấp (đã có giới).
    let dir = make_story_dir(&[("0001", "许浪点头。他笑了。\n\n许浪走了。")]);
    run_init(dir.path(), "qt-ai").unwrap();
    let paths = story_paths(dir.path());
    let mut story = load_story_config(&paths).unwrap();
    story.glossary.entry("names".to_string()).or_default().insert("许浪".into(), "Hứa Lãng".into());
    save_story_config(&paths, &story).unwrap();
    run_next(dir.path()).unwrap();
    fs::write(work_file(&paths, "0001", WorkKind::Draft), "[[1]] Hứa Lãng gật đầu. Hắn cười.\n\n[[2]] Hứa Lãng đi rồi.").unwrap();
    fs::write(work_file(&paths, "0001", WorkKind::Glossary), r#"{"entries":[{"source":"许浪","category":"names","gender":"nữ"}]}"#).unwrap();
    run_accept(dir.path(), "0001", false).unwrap();
    assert_eq!(load_cast(&paths).gender_of("许浪"), None, "không có 她/女 trong raw → không nhận nữ");
}

#[test]
fn accept_khai_gioi_nguoc_voi_bang_thi_giu_cu_va_ghi_disputed() {
    let entries = r#"[{"source":"苏雨","category":"names","gender":"nam"}]"#;
    let dir = story_for_accept(&[("许浪", "Hứa Lãng"), ("苏雨", "Tô Vũ")], &[], entries);
    let paths = story_paths(dir.path());
    let mut cast = Cast::default();
    cast.characters.insert("苏雨".into(), Character { gender: Some(Gender::Female), ..Default::default() });
    save_cast(&paths, &cast).unwrap();
    let result = run_accept(dir.path(), "0001", false).unwrap();
    let cast = load_cast(&paths);
    assert_eq!(cast.gender_of("苏雨"), Some(Gender::Female));
    assert_eq!(cast.characters["苏雨"].disputed, vec!["0001"]);
    assert!(result.cast_notes.iter().any(|n| n.contains("苏雨") && n.contains("khai giới ngược")), "{:?}", result.cast_notes);
}

#[test]
fn accept_chi_hoc_cap_giua_nhan_vat_co_ten_hop_gioi_va_dao_cap_nguoc() {
    let entries = r#"[
        {"source":"苏雨","target":"Tô Vũ","category":"names","gender":"nữ"},
        {"source":"保安→许浪","target":"tôi–cậu","category":"addressing"},
        {"source":"许浪→苏雨","target":"tôi–anh","category":"addressing"},
        {"source":"苏雨→许浪","target":"cậu–tớ","category":"addressing"}
    ]"#;
    let dir = story_for_accept(&[("许浪", "Hứa Lãng")], &[], entries);
    let paths = story_paths(dir.path());
    run_accept(dir.path(), "0001", false).unwrap();
    let story = load_story_config(&paths).unwrap();
    let addressing = &story.glossary["addressing"];
    assert!(!addressing.contains_key("保安→许浪"), "保安 không phải nhân vật có tên");
    assert!(!addressing.contains_key("许浪→苏雨"), "gọi nữ là anh → trái giới vừa học, bỏ");
    assert_eq!(addressing["苏雨→许浪"], "tớ–cậu", "cặp viết ngược được đảo");
    assert!(story.auto_glossary_log.iter().all(|e| e.source != "保安→许浪" && e.source != "许浪→苏雨"));
}

#[test]
fn accept_nhan_doi_cap_co_ly_do_ghi_moc_chuong_va_dich_lai_thi_thay_moc_cu() {
    let entries = r#"[
        {"source":"许浪→苏雨","target":"anh–em","category":"addressing","note":"thành người yêu"},
        {"source":"苏雨→许浪","target":"em–anh","category":"addressing"}
    ]"#;
    let dir = story_for_accept(
        &[("许浪", "Hứa Lãng"), ("苏雨", "Tô Vũ")],
        &[("许浪→苏雨", "tôi–cô"), ("苏雨→许浪", "tôi–anh")],
        entries,
    );
    let paths = story_paths(dir.path());
    let result = run_accept(dir.path(), "0001", false).unwrap();
    let cast = load_cast(&paths);
    assert_eq!(
        cast.addressing["许浪→苏雨"].changes,
        vec![AddressChange { from: "0001".into(), target: "anh–em".into(), note: "thành người yêu".into(), source: EntrySource::Auto }]
    );
    assert!(!cast.addressing.contains_key("苏雨→许浪"), "đổi cặp không có note thì không nhận");
    assert_eq!(load_story_config(&paths).unwrap().glossary["addressing"]["许浪→苏雨"], "tôi–cô", "story.json giữ cặp gốc");
    assert!(result.cast_notes.iter().any(|n| n == "đổi xưng hô 许浪→苏雨: tôi–cô → anh–em (thành người yêu)"), "{:?}", result.cast_notes);

    // Dịch lại cùng chương, model khai mốc khác → thay mục cùng `from`, không chồng thêm.
    run_retry(dir.path(), "0001").unwrap();
    run_next(dir.path()).unwrap();
    fs::write(work_file(&paths, "0001", WorkKind::Draft), DRAFT_CAST).unwrap();
    fs::write(
        work_file(&paths, "0001", WorkKind::Glossary),
        r#"{"entries":[{"source":"许浪→苏雨","target":"anh–bà xã","category":"addressing","note":"cưới"}]}"#,
    )
    .unwrap();
    run_accept(dir.path(), "0001", false).unwrap();
    let changes = &load_cast(&paths).addressing["许浪→苏雨"].changes;
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].target, "anh–bà xã");
}

#[test]
fn accept_khong_doi_cap_da_ghim_trai_gioi_hoac_dao_ve_gia_tri_truoc() {
    let entries = r#"[
        {"source":"许浪→苏雨","target":"tôi–cô","category":"addressing","note":"cãi nhau"},
        {"source":"苏雨→许浪","target":"em–chị","category":"addressing","note":"thân"},
        {"source":"许浪→保安","target":"anh–em","category":"addressing","note":"thân"}
    ]"#;
    let dir = story_for_accept(
        &[("许浪", "Hứa Lãng"), ("苏雨", "Tô Vũ")],
        &[("许浪→苏雨", "tôi–cô"), ("苏雨→许浪", "tôi–anh"), ("许浪→保安", "tôi–chú")],
        entries,
    );
    let paths = story_paths(dir.path());
    let mut cast = Cast::default();
    cast.characters.insert("许浪".into(), Character { gender: Some(Gender::Male), ..Default::default() });
    // 许浪→苏雨 đã đổi anh–em từ chương trước; giờ model đòi về tôi–cô (giá trị ngay trước) → bỏ.
    cast.addressing.insert(
        "许浪→苏雨".into(),
        AddressTimeline { pinned: false, changes: vec![AddressChange { from: "0000".into(), target: "anh–em".into(), note: "yêu".into(), source: EntrySource::Auto }] },
    );
    cast.addressing.insert("许浪→保安".into(), AddressTimeline { pinned: true, changes: vec![] });
    save_cast(&paths, &cast).unwrap();
    run_accept(dir.path(), "0001", false).unwrap();
    let cast = load_cast(&paths);
    assert_eq!(cast.addressing["许浪→苏雨"].changes.len(), 1, "không đảo về giá trị ngay trước");
    assert!(!cast.addressing.contains_key("苏雨→许浪"), "gọi 许浪 (nam) là chị → trái giới");
    assert!(cast.addressing["许浪→保安"].changes.is_empty(), "cặp ghim không tự đổi");
}

#[test]
fn accept_khong_glossary_moi_thi_khong_ghi_de_story_json() {
    let dir = story_with_draft(GOOD_DRAFT, None);
    let paths = story_paths(dir.path());
    // story.json có field lạ do người dùng thêm tay; accept không có glossary mới thì không được xoá nó
    let mut value: serde_json::Value = serde_json::from_str(&fs::read_to_string(&paths.story_json).unwrap()).unwrap();
    value["ghiChuRieng"] = serde_json::json!("giữ nguyên");
    fs::write(&paths.story_json, serde_json::to_string_pretty(&value).unwrap()).unwrap();
    run_accept(dir.path(), "0001", false).unwrap();
    assert!(fs::read_to_string(&paths.story_json).unwrap().contains("ghiChuRieng"));
}

#[test]
fn accept_auto_glossary_off_khong_merge_nhung_van_accept() {
    let glossary = r#"{"entries":[{"source":"赵静文","target":"Triệu Tĩnh Văn","category":"names"}]}"#;
    let dir = story_with_draft(GOOD_DRAFT, Some(glossary));
    let paths = story_paths(dir.path());
    let mut config = load_story_config(&paths).unwrap();
    config.auto_glossary = qt_ai_core::story::AutoGlossarySetting::Off;
    save_story_config(&paths, &config).unwrap();
    let result = run_accept(dir.path(), "0001", false).unwrap();
    assert_eq!(result.added_glossary, 0);
    assert!(load_story_config(&paths).unwrap().glossary["names"].is_empty());
}

#[test]
fn e2e_hai_chuong_glossary_hoc_tu_chuong_1_lot_vao_prompt_chuong_2() {
    let dir = make_story_dir(&[("0001", RAW2), ("0002", "第二天早上，赵静文和他们一起出发了。")]);
    let root = dir.path();
    run_init(root, "qt-ai").unwrap();
    let paths = story_paths(root);
    let drafts = [
        ("0001", GOOD_DRAFT),
        ("0002", "[[1]] Sáng sớm hôm sau, Triệu Tĩnh Văn cùng bọn họ lên đường xuất phát."),
    ];
    for (id, draft) in drafts {
        let next = run_next(root).unwrap();
        assert_eq!(next.chapter_id, id);
        if id == "0002" {
            assert!(fs::read_to_string(&next.prompt_path).unwrap().contains("Triệu Tĩnh Văn"));
        }
        fs::write(work_file(&paths, id, WorkKind::Draft), draft).unwrap();
        if id == "0001" {
            fs::write(
                work_file(&paths, id, WorkKind::Glossary),
                r#"{"entries":[{"source":"赵静文","target":"Triệu Tĩnh Văn","category":"names"}]}"#,
            )
            .unwrap();
        }
        assert!(run_check(root, id).unwrap().pass);
        run_accept(root, id, false).unwrap();
    }
    assert!(fs::read_to_string(paths.out_dir.join("0001.txt")).unwrap().contains("Triệu Tĩnh Văn"));
    assert!(matches!(run_next(root), Err(CoreError::InvalidState(_))));
}

#[test]
fn reset_dua_truyen_ve_nhu_moi_tao_giu_ten_link_raw_out_export() {
    let dir = make_story_dir(&[("0001", RAW2), ("0002", "第二章")]);
    let root = dir.path();
    run_init(root, "qt-ai").unwrap();
    let paths = story_paths(root);
    let mut story = load_story_config(&paths).unwrap();
    story.name = "Truyện A".into();
    story.source_url = "https://nguon/a".into();
    story.protagonist = "Triệu Tĩnh Văn".into();
    story.summary = "tóm tắt cũ".into();
    story.custom_prompt = "prompt riêng".into();
    story.glossary.entry("names".to_string()).or_default().insert("段延庆".into(), "Đoạn Duyên Khánh".into());
    save_story_config(&paths, &story).unwrap();
    let mut state = load_state(&paths).unwrap();
    state.settings.max_review_rounds = 5;
    save_state(&paths, &state).unwrap();
    // Chương 1 đã dịch xong; chương 2 đang dịch dở (còn prompt trong work/).
    run_next(root).unwrap();
    fs::write(work_file(&paths, "0001", WorkKind::Draft), GOOD_DRAFT).unwrap();
    run_accept(root, "0001", false).unwrap();
    run_next(root).unwrap();
    assert!(work_file(&paths, "0002", WorkKind::Prompt).exists());
    fs::write(paths.out_dir.join("0001.txt.bak"), "bản cũ hơn").unwrap();
    fs::create_dir_all(root.join("export")).unwrap();
    fs::write(root.join("export").join("truyen.txt"), "bản gộp").unwrap();
    fs::write(&paths.cast_json, r#"{"version":1,"characters":{"赵静文":{"gender":"female"}},"addressing":{}}"#).unwrap();
    // Câu hỏi "nghi trùng" của lần dịch cũ (glossary tự học).
    let pending = root.join("glossary-pending.json");
    fs::write(&pending, r#"[{"source":"通关","target":"vượt ải","category":"common","chapter":"0001","similarSource":"","similarTarget":"","similarCategory":"","kind":"oldUsage","sourceCount":3,"similarCount":2}]"#).unwrap();
    let translated = fs::read_to_string(paths.out_dir.join("0001.txt")).unwrap();

    let outcome = run_reset(root, "qt-ai").unwrap();
    assert_eq!(outcome.chapters, 2);

    // Hồ sơ về trắng, chỉ giữ tên + link.
    let mut expected = StoryConfig::empty();
    expected.name = "Truyện A".into();
    expected.source_url = "https://nguon/a".into();
    assert_eq!(load_story_config(&paths).unwrap(), expected);
    // Mọi chương về hàng đợi; cài đặt harness của người dùng giữ nguyên.
    let state = load_state(&paths).unwrap();
    assert_eq!(state.chapters.len(), 2);
    assert!(state.chapters.values().all(|c| c.status == ChapterStatus::Queued && c.review_round == 0 && c.warnings.is_none()));
    assert_eq!(state.settings.max_review_rounds, 5);
    // raw/, out/ (kể cả .bak), export/ còn nguyên.
    assert_eq!(fs::read_to_string(paths.raw_dir.join("0001.txt")).unwrap(), RAW2);
    assert_eq!(fs::read_to_string(paths.out_dir.join("0001.txt")).unwrap(), translated);
    assert_eq!(fs::read_to_string(paths.out_dir.join("0001.txt.bak")).unwrap(), "bản cũ hơn");
    assert_eq!(fs::read_to_string(root.join("export").join("truyen.txt")).unwrap(), "bản gộp");
    // work/ sạch; bảng nhân vật gỡ.
    assert_eq!(fs::read_dir(&paths.work_dir).unwrap().count(), 0);
    assert!(!paths.cast_json.exists());
    // Bản trước reset còn trong .bak để cứu khi lỡ tay.
    assert!(fs::read_to_string(root.join("story.json.bak")).unwrap().contains("Đoạn Duyên Khánh"));
    assert!(fs::read_to_string(root.join("state.json.bak")).unwrap().contains("\"done\""));
    assert!(fs::read_to_string(root.join("cast.json.bak")).unwrap().contains("赵静文"));
    // Hàng chờ nghi trùng thuộc glossary cũ: cất sang .bak, tab Glossary không còn hỏi.
    assert!(!pending.exists());
    assert!(fs::read_to_string(root.join("glossary-pending.json.bak")).unwrap().contains("通关"));
    // Truyện dịch lại được ngay.
    assert_eq!(run_next(root).unwrap().chapter_id, "0001");
}

#[test]
fn reset_ep_agents_md_va_workflow_ve_template_ban_sua_tay_luu_bak() {
    let dir = make_story_dir(&[("0001", RAW2)]);
    let root = dir.path();
    run_init(root, "qt-ai").unwrap();
    let agents = root.join("AGENTS.md");
    let translate = root.join(".agent").join("workflows").join("translate.md");
    let setup = root.join(".agent").join("workflows").join("setup-story.md");
    let pristine_agents = fs::read_to_string(&agents).unwrap();
    let pristine_translate = fs::read_to_string(&translate).unwrap();
    let pristine_setup = fs::read_to_string(&setup).unwrap();
    fs::write(&agents, format!("{pristine_agents}\nLuật riêng của tao.\n")).unwrap();
    fs::write(&translate, "Workflow tự viết lại hoàn toàn.\n").unwrap();

    let outcome = run_reset(root, "qt-ai").unwrap();

    // Cả ba file về đúng bản app ghi cho truyện mới.
    assert_eq!(fs::read_to_string(&agents).unwrap(), pristine_agents);
    assert_eq!(fs::read_to_string(&translate).unwrap(), pristine_translate);
    assert_eq!(fs::read_to_string(&setup).unwrap(), pristine_setup);
    // Bản sửa tay nằm cạnh đó dạng .bak; file chưa sửa tay không sinh .bak.
    assert!(fs::read_to_string(root.join("AGENTS.md.bak")).unwrap().contains("Luật riêng của tao."));
    assert_eq!(fs::read_to_string(translate.with_extension("md.bak")).unwrap(), "Workflow tự viết lại hoàn toàn.\n");
    assert!(!setup.with_extension("md.bak").exists());
    assert_eq!(outcome.template_backups, vec!["AGENTS.md", "translate.md"]);
}

#[test]
fn reset_truyen_chua_init_thi_bao_loi_khong_tao_gi() {
    let dir = make_story_dir(&[("0001", RAW2)]);
    assert!(matches!(run_reset(dir.path(), "qt-ai").unwrap_err(), CoreError::StoryNotFound(_)));
    assert!(!dir.path().join("state.json").exists());
}

#[test]
fn skip_chuong_translating_kem_ly_do_next_di_tiep() {
    let dir = make_story_dir(&[("0001", "第一章"), ("0002", "第二章")]);
    let root = dir.path();
    run_init(root, "qt-ai").unwrap();
    run_next(root).unwrap();
    run_skip(root, "0001", "model từ chối nội dung").unwrap();
    let state = load_state(&story_paths(root)).unwrap();
    assert_eq!(state.chapters["0001"].status, ChapterStatus::Skipped);
    assert_eq!(state.chapters["0001"].reason.as_deref(), Some("model từ chối nội dung"));
    assert!(!work_file(&story_paths(root), "0001", WorkKind::Prompt).exists());
    assert_eq!(run_next(root).unwrap().chapter_id, "0002");
    assert!(matches!(run_skip(root, "0002", "  "), Err(CoreError::InvalidState(ref m)) if m.contains("--reason")));
}

#[test]
fn retry_dua_error_skipped_ve_queued_va_chan_case_vo_nghia() {
    let dir = make_story_dir(&[("0001", "第一章"), ("0002", "第二章")]);
    let root = dir.path();
    run_init(root, "qt-ai").unwrap();
    let paths = story_paths(root);
    let mut state = load_state(&paths).unwrap();
    state.chapters.insert(
        "0001".into(),
        ChapterState {
            status: ChapterStatus::Error,
            review_round: 3,
            reason: Some("Quá 3 vòng".into()),
            warnings: None,
            updated_at: 1,
        },
    );
    save_state(&paths, &state).unwrap();
    fs::create_dir_all(&paths.work_dir).unwrap();
    fs::write(work_file(&paths, "0001", WorkKind::Draft), "[[1]] nháp cũ").unwrap();
    run_retry(root, "0001").unwrap();
    let after = &load_state(&paths).unwrap().chapters["0001"];
    assert_eq!(after.status, ChapterStatus::Queued);
    assert_eq!(after.review_round, 0);
    assert!(after.reason.is_none());
    assert!(!work_file(&paths, "0001", WorkKind::Draft).exists());
    assert_eq!(run_next(root).unwrap().chapter_id, "0001");

    // translating (phiên chết, chương kẹt) cũng dịch lại được — caller tự chắc không có phiên đang chạy.
    run_retry(root, "0001").unwrap();
    assert_eq!(load_state(&paths).unwrap().chapters["0001"].status, ChapterStatus::Queued);
    assert_eq!(run_next(root).unwrap().chapter_id, "0001");
    assert!(matches!(run_retry(root, "0002"), Err(CoreError::InvalidState(ref m)) if m.contains("queued sẵn")));
    assert!(matches!(run_retry(root, "9999"), Err(CoreError::StoryNotFound(_))));
    run_skip(root, "0001", "thử").unwrap();
    run_retry(root, "0001").unwrap();
    assert_eq!(load_state(&paths).unwrap().chapters["0001"].status, ChapterStatus::Queued);
}

#[test]
fn retry_chuong_done_doi_out_thanh_bak_roi_ve_queued() {
    let dir = make_story_dir(&[("0001", "第一章")]);
    let root = dir.path();
    run_init(root, "qt-ai").unwrap();
    let paths = story_paths(root);
    let mut state = load_state(&paths).unwrap();
    state.chapters.insert(
        "0001".into(),
        ChapterState { status: ChapterStatus::Done, review_round: 1, reason: None, warnings: None, updated_at: 1 },
    );
    save_state(&paths, &state).unwrap();
    fs::create_dir_all(&paths.out_dir).unwrap();
    let out = paths.out_dir.join("0001.txt");
    fs::write(&out, "bản dịch cũ").unwrap();
    fs::create_dir_all(&paths.work_dir).unwrap();
    fs::write(work_file(&paths, "0001", WorkKind::Review), "review cũ").unwrap();

    run_retry(root, "0001").unwrap();
    let after = &load_state(&paths).unwrap().chapters["0001"];
    assert_eq!(after.status, ChapterStatus::Queued);
    assert_eq!(after.review_round, 0);
    assert!(!out.exists(), "out/<id>.txt phải được dọn khỏi out/ để accept sau này không đè nhầm");
    assert_eq!(fs::read_to_string(retry_backup_path(&paths, "0001")).unwrap(), "bản dịch cũ");
    assert!(!work_file(&paths, "0001", WorkKind::Review).exists());
    assert_eq!(run_next(root).unwrap().chapter_id, "0001");

    // Dịch lại lần nữa: bak cũ bị đè bằng bản mới nhất, không tích luỹ file.
    let mut state = load_state(&paths).unwrap();
    state.chapters.get_mut("0001").unwrap().status = ChapterStatus::Done;
    save_state(&paths, &state).unwrap();
    fs::write(&out, "bản dịch mới").unwrap();
    run_retry(root, "0001").unwrap();
    assert_eq!(fs::read_to_string(retry_backup_path(&paths, "0001")).unwrap(), "bản dịch mới");
    assert_eq!(fs::read_dir(&paths.out_dir).unwrap().count(), 1);
}

#[test]
fn status_tong_hop_du_trang_thai_va_canh_bao() {
    let dir = make_story_dir(&[("0001", "第一章"), ("0002", "第二章"), ("0003", "第三章")]);
    let root = dir.path();
    run_init(root, "qt-ai").unwrap();
    let paths = story_paths(root);
    run_next(root).unwrap();
    run_skip(root, "0001", "thử").unwrap();
    let mut state = load_state(&paths).unwrap();
    state.chapters.insert(
        "0003".into(),
        ChapterState {
            status: ChapterStatus::Done,
            review_round: 3,
            reason: None,
            warnings: Some(vec!["[[1]] CJK còn sót".into()]),
            updated_at: 1,
        },
    );
    save_state(&paths, &state).unwrap();
    let report = run_status(root).unwrap();
    assert!(report.starts_with(
        "Tổng 3 chương — done: 1, queued: 1, translating: 0, error: 0, skipped: 1, done kèm cảnh báo: 1"
    ));
    assert!(report.contains("  0001 [skipped] thử"));
    assert!(report.contains("  0003 [done, 1 cảnh báo] [[1]] CJK còn sót"));
    assert!(report.ends_with("Giới hạn phiên: dịch tối đa 10 chương/phiên rồi nghỉ."));
}

/// 4 chương: 1, 2, 4 done có out/; 3 skipped.
fn story_with_outputs() -> TempDir {
    let dir = make_story_dir(&[("0001", "一"), ("0002", "二"), ("0003", "三"), ("0004", "四")]);
    run_init(dir.path(), "qt-ai").unwrap();
    let paths = story_paths(dir.path());
    let mut state = load_state(&paths).unwrap();
    for (id, text) in [("0001", "Chương một.\n"), ("0002", "Chương hai.\n\n"), ("0004", "Chương bốn.")] {
        fs::write(paths.out_dir.join(format!("{id}.txt")), text).unwrap();
        state.chapters.insert(
            id.into(),
            ChapterState { status: ChapterStatus::Done, review_round: 0, reason: None, warnings: None, updated_at: 1 },
        );
    }
    state.chapters.insert(
        "0003".into(),
        ChapterState {
            status: ChapterStatus::Skipped,
            review_round: 0,
            reason: Some("thử".into()),
            warnings: None,
            updated_at: 1,
        },
    );
    save_state(&paths, &state).unwrap();
    dir
}

#[test]
fn export_gop_chuong_done_cach_1_dong_trong_bao_hong() {
    let dir = story_with_outputs();
    let result = run_export(dir.path(), &ExportOptions::default()).unwrap();
    assert_eq!(result.ids, vec!["0001", "0002", "0004"]);
    assert_eq!(result.gaps, vec!["0003"]);
    assert_eq!(result.out_path, dir.path().join("export").join("0001-0004.txt"));
    assert_eq!(fs::read_to_string(&result.out_path).unwrap(), "Chương một.\n\nChương hai.\n\nChương bốn.\n");

    let out = dir.path().join("custom").join("tap1.txt");
    let result = run_export(
        dir.path(),
        &ExportOptions { from: Some("0002".into()), to: Some("0004".into()), out: Some(out.clone()) },
    )
    .unwrap();
    assert_eq!(result.ids, vec!["0002", "0004"]);
    assert_eq!(fs::read_to_string(&out).unwrap(), "Chương hai.\n\nChương bốn.\n");

    assert!(matches!(
        run_export(dir.path(), &ExportOptions { from: Some("0004".into()), to: Some("0001".into()), out: None }),
        Err(CoreError::InvalidState(ref m)) if m.contains("ngược")
    ));
    assert!(matches!(
        run_export(dir.path(), &ExportOptions { from: Some("9999".into()), to: None, out: None }),
        Err(CoreError::StoryNotFound(_))
    ));
    let empty = make_story_dir(&[("0001", "一")]);
    run_init(empty.path(), "qt-ai").unwrap();
    assert!(matches!(
        run_export(empty.path(), &ExportOptions::default()),
        Err(CoreError::InvalidState(ref m)) if m.contains("done")
    ));
}

#[test]
fn export_epub_cung_khoang_voi_txt_muc_luc_moi_chuong_mot_file() {
    use std::io::Read;
    let dir = story_with_outputs();
    let paths = story_paths(dir.path());
    let mut story = load_story_config(&paths).unwrap();
    story.name = "Phương Thốn Đạo Chủ (方寸道主)".into();
    save_story_config(&paths, &story).unwrap();
    let meta = qt_ai_core::book_meta::BookMeta { author_original: "愤怒的乌贼".into(), ..Default::default() };
    qt_ai_core::book_meta::save_book_meta(&paths, &meta).unwrap();
    let cover = vec![0xFF, 0xD8, 0xFF, 0xE0, 9, 9];
    // Tác giả người dùng đổi sang tên khác bản phiên âm → không ghi kèm tên gốc.
    let result = run_export_epub(dir.path(), &ExportOptions::default(), " Tác Giả ", Some(cover.clone())).unwrap();
    assert_eq!(result.ids, vec!["0001", "0002", "0004"]);
    assert_eq!(result.gaps, vec!["0003"]);
    let slug = dir.path().file_name().unwrap().to_string_lossy().into_owned();
    assert_eq!(result.out_path, dir.path().join("export").join(format!("{slug}_0001-0004.epub")));

    let file = fs::File::open(&result.out_path).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    let mut read = |name: &str| {
        let mut text = String::new();
        archive.by_name(name).unwrap().read_to_string(&mut text).unwrap();
        text
    };
    let nav = read("OEBPS/nav.xhtml");
    assert_eq!(nav.matches("<li><a href=\"text/c").count(), 3);
    assert!(nav.contains("<a href=\"text/c00003.xhtml\">Chương bốn.</a>"));
    let opf = read("OEBPS/content.opf");
    assert!(opf.contains("<dc:title>Phương Thốn Đạo Chủ</dc:title>") && opf.contains("<dc:creator>Tác Giả</dc:creator>"));
    assert!(read("OEBPS/title.xhtml").contains("Tác giả: Tác Giả</p>"));
    let mut image = Vec::new();
    archive.by_name("OEBPS/images/cover.jpg").unwrap().read_to_end(&mut image).unwrap();
    assert_eq!(image, cover);

    // Đúng bản phiên âm → trang tiêu đề ghi kèm tên gốc, metadata chỉ Hán-Việt.
    let result = run_export_epub(dir.path(), &ExportOptions::default(), "Phẫn Nộ Đích Ô Tặc", None).unwrap();
    let mut archive = zip::ZipArchive::new(fs::File::open(&result.out_path).unwrap()).unwrap();
    let mut title = String::new();
    archive.by_name("OEBPS/title.xhtml").unwrap().read_to_string(&mut title).unwrap();
    assert!(title.contains("Tác giả: Phẫn Nộ Đích Ô Tặc (愤怒的乌贼)</p>"));

    let out = dir.path().join("custom").join("tap.epub");
    let result = run_export_epub(
        dir.path(),
        &ExportOptions { from: Some("0002".into()), to: Some("0002".into()), out: Some(out.clone()) },
        "",
        None,
    )
    .unwrap();
    assert_eq!(result.out_path, out);
    let mut archive = zip::ZipArchive::new(fs::File::open(&out).unwrap()).unwrap();
    assert!(archive.by_name("OEBPS/images/cover.jpg").is_err());
    assert!(archive.by_name("OEBPS/text/c00001.xhtml").is_ok());
}

#[test]
fn accept_canh_bao_cho_nhay_cam_vn_chua_xac_minh() {
    let dir = make_story_dir(&[("0001", "第1章\n\n坐船转到越南。")]);
    let root = dir.path();
    run_init(root, "qt-ai").unwrap();
    let paths = story_paths(root);
    run_next(root).unwrap();
    fs::write(work_file(&paths, "0001", WorkKind::Draft), "[[1]] Chương 1\n\n[[2]] Ngồi thuyền chuyển qua Việt Nam.").unwrap();
    // Từ điển bản cứng truyền thẳng — không đọc vn-terms.json của máy chạy test.
    let accepted = run_accept_with(root, "0001", true, &qt_ai_core::vn_lexicon::Lexicon::builtin()).unwrap();
    let warning = accepted.warnings.iter().find(|w| w.starts_with(qt_ai_core::vn_check::VN_WARNING_PREFIX)).expect("có cảnh báo VN");
    assert!(warning.contains("1 chỗ nhạy cảm về Việt Nam"), "{warning}");
    assert!(warning.contains("không cần sửa bản dịch"), "agent đọc output accept không được đi sửa bản dịch: {warning}");
    assert!(root.join(qt_ai_core::vn_check::VN_FILE).exists());
    // Cảnh báo VN chỉ trả cho CLI, không ghi vào state.json — GUI tính sống từ vn-check.json.
    let stored = load_state(&paths).unwrap().chapters["0001"].warnings.clone().unwrap_or_default();
    assert!(!stored.iter().any(|w| w.starts_with(qt_ai_core::vn_check::VN_WARNING_PREFIX)), "{stored:?}");
    assert_eq!(qt_ai_core::session::read_progress(root).unwrap().warnings_count, 1, "tiến độ đếm cảnh báo VN sống");
    // Người dùng chốt "Không sao" → hết cảnh báo ngay, không cần chốt lại chương.
    let ids: Vec<String> = qt_ai_core::vn_check::load_file(&paths).hits.iter().map(|h| h.id.clone()).collect();
    qt_ai_core::vn_check::set_status(&paths, &ids, qt_ai_core::vn_check::Status::Ok).unwrap();
    assert_eq!(qt_ai_core::session::read_progress(root).unwrap().warnings_count, 0);
    let lexicon = qt_ai_core::vn_lexicon::Lexicon::builtin();
    let open = qt_ai_core::vn_check::check_chapter(&paths, &lexicon, "0001").unwrap();
    assert_eq!(open, 0);
    assert_eq!(qt_ai_core::vn_check::chapter_warning(open), None);
}

/// Đặt mtime file lệch `offset_secs` giây so với bây giờ (âm = quá khứ) — không phụ thuộc độ mịn đồng hồ hệ tệp.
fn set_mtime(path: &Path, offset_secs: i64) {
    let now = std::time::SystemTime::now();
    let delta = std::time::Duration::from_secs(offset_secs.unsigned_abs());
    let time = if offset_secs >= 0 { now + delta } else { now - delta };
    fs::File::options().write(true).open(path).unwrap().set_modified(time).unwrap();
}

#[test]
fn progress_drift_bo_qua_ban_dich_cu_hon_lan_xep_hang_nhu_sau_reset() {
    let dir = make_story_dir(&[("1", "一"), ("2", "二")]);
    let root = dir.path();
    run_init(root, "qt-ai").unwrap();
    let paths = story_paths(root);
    for id in ["1", "2"] {
        let out = paths.out_dir.join(format!("{id}.txt"));
        fs::write(&out, "Bản dịch cũ.").unwrap();
        set_mtime(&out, -3600);
    }
    // Reset cố ý đưa mọi chương về hàng đợi mà giữ out/: bản dịch cũ hơn lần xếp hàng không phải lệch tiến độ.
    run_reset(root, "qt-ai").unwrap();
    assert!(progress_drift(root).unwrap().untracked.is_empty());
    assert!(run_sync_progress(root).unwrap().marked_done.is_empty());
    assert_eq!(load_state(&paths).unwrap().chapters["1"].status, ChapterStatus::Queued);
    // Bản dịch mới hơn lần xếp hàng (máy kia dịch rồi Drive mang về) vẫn tính.
    set_mtime(&paths.out_dir.join("2.txt"), 3600);
    assert_eq!(progress_drift(root).unwrap().untracked, vec!["2"]);
}

/// Truyện đồng bộ qua Google Drive: out/ về đủ nhưng state.json là bản cũ hơn.
fn story_with_drift() -> TempDir {
    let ids = ["1", "2", "3", "4", "5", "6", "7", "8", "10"];
    let chapters: Vec<(&str, &str)> = ids.iter().map(|id| (*id, "章")).collect();
    let dir = make_story_dir(&chapters);
    let root = dir.path();
    run_init(root, "qt-ai").unwrap();
    let paths = story_paths(root);
    let mut state = load_state(&paths).unwrap();
    let mut set = |id: &str, status: ChapterStatus, reason: Option<&str>, round: u32| {
        let chapter = state.chapters.get_mut(id).unwrap();
        chapter.status = status;
        chapter.reason = reason.map(String::from);
        chapter.review_round = round;
        chapter.updated_at = 5;
    };
    set("1", ChapterStatus::Queued, None, 0);
    set("2", ChapterStatus::Translating, None, 2);
    set("3", ChapterStatus::Error, Some("quá vòng review"), 3);
    set("4", ChapterStatus::Skipped, Some("model từ chối"), 0);
    set("6", ChapterStatus::Done, None, 1);
    set("10", ChapterStatus::Done, None, 0);
    save_state(&paths, &state).unwrap();
    // Chương có bản dịch thật: 1 (queued), 2 (translating), 3 (error), 4 (skipped), 10 (done, khớp).
    for id in ["1", "2", "3", "4", "10"] {
        fs::write(paths.out_dir.join(format!("{id}.txt")), format!("Chương {id}.\n")).unwrap();
    }
    // Chữ thật nằm sau một khúc dài toàn khoảng trắng/byte 0 vẫn tính là có bản dịch.
    let mut padded = vec![b' '; 5000];
    padded.extend(vec![0u8; 5000]);
    padded.extend("Chương 1.".as_bytes());
    fs::write(paths.out_dir.join("1.txt"), padded).unwrap();
    // 5: chỉ khoảng trắng; 7: toàn byte 0 (mất điện lúc ghi); 8: chỉ có .bak — đều không tính là đã dịch.
    fs::write(paths.out_dir.join("5.txt"), " \n\t\n").unwrap();
    fs::write(paths.out_dir.join("7.txt"), vec![0u8; 16]).unwrap();
    fs::write(paths.out_dir.join("8.txt.bak"), "bản cũ").unwrap();
    // 9: có out/ nhưng không có trong state (raw chưa có) — không được kéo vào.
    fs::write(paths.out_dir.join("9.txt"), "Mồ côi.\n").unwrap();
    // 6: ghi done nhưng chưa thấy out/ (Drive chưa sync xong).
    dir
}

#[test]
fn progress_drift_dem_chuong_lech_giua_state_va_out_khong_ghi_gi() {
    let dir = story_with_drift();
    let paths = story_paths(dir.path());
    let before = fs::read(&paths.state_json).unwrap();
    let drift = progress_drift(dir.path()).unwrap();
    assert_eq!(drift.untracked, vec!["1", "2", "3", "4"]);
    assert_eq!(drift.missing, vec!["6"]);
    assert_eq!(fs::read(&paths.state_json).unwrap(), before, "chỉ đọc");
    let json = serde_json::to_value(&drift).unwrap();
    assert_eq!(json["untracked"].as_array().unwrap().len(), 4);
    assert_eq!(json["missing"][0], "6");
}

#[test]
fn sync_progress_danh_dau_done_theo_out_giu_nguyen_chuong_thieu_va_idempotent() {
    let dir = story_with_drift();
    let paths = story_paths(dir.path());
    let mtime = fs::metadata(paths.out_dir.join("3.txt"))
        .unwrap()
        .modified()
        .unwrap()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64;

    let outcome = run_sync_progress(dir.path()).unwrap();
    assert_eq!(outcome.marked_done, vec!["1", "2", "3", "4"]);
    assert_eq!(outcome.missing, vec!["6"]);

    let state = load_state(&paths).unwrap();
    for id in ["1", "2", "3", "4", "10"] {
        assert_eq!(state.chapters[id].status, ChapterStatus::Done, "chương {id}");
    }
    let error = &state.chapters["3"];
    assert_eq!((error.review_round, error.reason.as_deref(), error.updated_at), (0, None, mtime));
    assert_eq!(state.chapters["4"].reason, None, "lý do skip không còn nghĩa khi đã done");
    assert_eq!(state.chapters["2"].review_round, 0);
    for id in ["5", "7", "8"] {
        assert_eq!(state.chapters[id].status, ChapterStatus::Queued, "chương {id}");
    }
    let missing = &state.chapters["6"];
    assert_eq!((missing.status, missing.review_round, missing.updated_at), (ChapterStatus::Done, 1, 5), "giữ nguyên");
    assert_eq!(state.chapters["10"].updated_at, 5, "chương vốn khớp không bị đụng");
    assert!(!state.chapters.contains_key("9"), "không kéo chương ngoài state vào");
    assert!(!paths.root.join("state.json.tmp").exists());

    let again = run_sync_progress(dir.path()).unwrap();
    assert!(again.marked_done.is_empty());
    assert_eq!(again.missing, vec!["6"]);
    assert!(progress_drift(dir.path()).unwrap().untracked.is_empty());
}

#[test]
fn requeue_untracked_cat_ban_dich_sang_bak_dua_ve_hang_doi_het_lech() {
    let dir = story_with_drift();
    let paths = story_paths(dir.path());
    fs::write(work_file(&paths, "2", WorkKind::Draft), "nháp dở").unwrap();
    let before = fs::read(paths.out_dir.join("3.txt")).unwrap();

    let requeued = requeue_untracked(dir.path()).unwrap();
    assert_eq!(requeued, vec!["1", "2", "3", "4"]);
    let state = load_state(&paths).unwrap();
    for id in ["1", "2", "3", "4"] {
        let chapter = &state.chapters[id];
        assert_eq!((chapter.status, chapter.review_round, chapter.reason.as_deref()), (ChapterStatus::Queued, 0, None), "chương {id}");
        assert!(chapter.updated_at > 5, "updatedAt làm mới");
        assert!(!paths.out_dir.join(format!("{id}.txt")).exists(), "chương {id}");
    }
    assert_eq!(fs::read(retry_backup_path(&paths, "3")).unwrap(), before, "bản dịch cũ cất .bak như retry");
    assert!(!work_file(&paths, "2", WorkKind::Draft).exists(), "dọn work/ như retry");
    assert_eq!(state.chapters["6"].status, ChapterStatus::Done, "chương thiếu bản dịch giữ nguyên");
    assert_eq!(state.chapters["10"].updated_at, 5, "chương vốn khớp không bị đụng");
    assert!(progress_drift(dir.path()).unwrap().untracked.is_empty());
    assert!(requeue_untracked(dir.path()).unwrap().is_empty());
}

#[test]
fn accept_hoi_khi_ten_moi_nghi_go_nham_ten_cu() {
    // Tác giả gõ 萧姹 (hiếm) thay 萧诧: mục mới vẫn vào glossary như trước, kèm một câu hỏi trong hàng chờ.
    let raw = "萧姹笑了。\n\n萧诧萧诧萧诧萧诧萧诧。";
    let glossary = r#"{"entries":[{"source":"萧姹","target":"Tiêu Xá","category":"names"}]}"#;
    let dir = story_with_glossary(raw, &[("萧诧", "Tiêu Sá")], "[[1]] Tiêu Xá cười.\n\n[[2]] Tiêu Sá Tiêu Sá Tiêu Sá Tiêu Sá Tiêu Sá.");
    let paths = story_paths(dir.path());
    fs::write(work_file(&paths, "0001", WorkKind::Glossary), glossary).unwrap();
    let result = run_accept(dir.path(), "0001", false).unwrap();
    assert_eq!(result.added_glossary, 1);
    assert_eq!(result.pending_notes.len(), 1, "{:?}", result.pending_notes);
    let pending = qt_ai_core::glossary_pending::load_pending(&paths);
    assert_eq!(pending.len(), 1);
    assert_eq!((pending[0].source.as_str(), pending[0].similar_source.as_str()), ("萧姹", "萧诧"));
    assert_eq!((pending[0].source_count, pending[0].similar_count), (1, 5));
}

#[test]
fn raw_trung_noi_dung_chi_bao_chuong_co_tieu_de() {
    let dir = make_story_dir(&[
        ("0001", "第1章 开始\n\n正文一。"),
        ("0002", "第1章 开始\n\n正文一。"),
        ("0003", "请假条\n\n今天请假。"),
        ("0004", "请假条\n\n今天请假。"),
        ("0005", "第5章 别的\n\n正文五。"),
    ]);
    run_init(dir.path(), "qt-ai").unwrap();
    assert_eq!(qt_ai_core::commands::init::raw_duplicates(dir.path()), vec![("0002".to_string(), "0001".to_string())]);
}

#[test]
fn boi_canh_theo_chuong_doi_setting_cho_dung_doan() {
    use qt_ai_core::story::GenreSetting;
    let story = StoryConfig::normalize(&serde_json::json!({
        "name": "t",
        "genre": { "setting": "modern", "names": "han" },
        "settingArcs": [
            { "from": "0868", "setting": "modern" },
            { "from": "0843", "setting": "ancient" },
            { "from": "x", "setting": "sai" }
        ]
    }));
    assert_eq!(story.setting_arcs.len(), 2, "mốc sai bị bỏ, còn lại xếp theo chương");
    assert_eq!(story.for_chapter("0842_123").genre.setting, GenreSetting::Modern);
    assert_eq!(story.for_chapter("0843_456").genre.setting, GenreSetting::Ancient);
    assert_eq!(story.for_chapter("chuong-0850").genre.setting, GenreSetting::Ancient);
    assert_eq!(story.for_chapter("0868").genre.setting, GenreSetting::Modern);
    assert_eq!(story.genre.setting, GenreSetting::Modern, "hồ sơ gốc không đổi");
}

#[test]
fn check_truyen_co_dai_bat_ho_hang_dich_kieu_hien_dai() {
    let dir = make_story_dir(&[("0001", "舅舅来了。\n\n她笑了。")]);
    let root = dir.path();
    run_init(root, "qt-ai").unwrap();
    run_next(root).unwrap();
    let paths = story_paths(root);
    fs::write(work_file(&paths, "0001", WorkKind::Draft), "[[1]] Cậu tới rồi.\n\n[[2]] Nàng cười.").unwrap();
    let result = run_check(root, "0001").unwrap();
    assert!(!result.pass);
    assert!(result.violations.iter().any(|v| v.message.contains("Họ hàng cổ đại") && v.message.contains("cữu cữu")), "{:?}", result.violations);

    fs::write(work_file(&paths, "0001", WorkKind::Draft), "[[1]] Cữu cữu tới rồi.\n\n[[2]] Nàng cười.").unwrap();
    let result = run_check(root, "0001").unwrap();
    assert!(!result.violations.iter().any(|v| v.message.contains("Họ hàng cổ đại")), "{:?}", result.violations);
}
