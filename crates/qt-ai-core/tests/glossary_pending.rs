//! Hàng chờ "nghi trùng" của glossary: người dùng chọn dùng tên cũ / tên mới / bỏ qua.

use qt_ai_core::commands::init::run_init;
use qt_ai_core::glossary_pending::{load_pending, resolve_pending, save_pending, PendingChoice, PendingEntry, SimilarKind};
use qt_ai_core::story_fs::{load_story_config, save_story_config, story_paths};
use std::fs;

fn story_with_twins() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("raw")).unwrap();
    fs::write(dir.path().join("raw").join("0001.txt"), "萧诧笑了。").unwrap();
    run_init(dir.path(), "qt-ai").unwrap();
    let paths = story_paths(dir.path());
    let mut story = load_story_config(&paths).unwrap();
    let names = story.glossary.entry("names".to_string()).or_default();
    names.insert("萧诧".into(), "Tiêu Sá".into());
    names.insert("萧姹".into(), "Tiêu Xá".into());
    save_story_config(&paths, &story).unwrap();
    save_pending(
        &paths,
        &[PendingEntry {
            source: "萧姹".into(),
            target: "Tiêu Xá".into(),
            category: "names".into(),
            chapter: "0002".into(),
            similar_source: "萧诧".into(),
            similar_target: "Tiêu Sá".into(),
            similar_category: "names".into(),
            kind: SimilarKind::Homophone,
            source_count: 7,
            similar_count: 955,
            guessed: false,
        }],
    )
    .unwrap();
    dir
}

#[test]
fn dung_ten_cu_doi_muc_moi_va_goi_y_ra_chuong_cu() {
    let dir = story_with_twins();
    let paths = story_paths(dir.path());
    let hint = resolve_pending(&paths, "萧姹", PendingChoice::KeepOld).unwrap().unwrap();
    assert_eq!((hint.key.as_str(), hint.from.as_str(), hint.to.as_str()), ("萧姹", "Tiêu Xá", "Tiêu Sá"));
    let story = load_story_config(&paths).unwrap();
    assert_eq!(story.glossary["names"]["萧姹"], "Tiêu Sá");
    assert_eq!(story.glossary["names"]["萧诧"], "Tiêu Sá");
    assert!(load_pending(&paths).is_empty());
    assert!(!dir.path().join("glossary-pending.json").exists(), "hết câu hỏi thì xoá file");
}

#[test]
fn gop_ma_chuong_cu_con_ten_bi_thay_thi_doi_thanh_cau_ra_chuong_cu_dien_san_cum_sai() {
    let dir = story_with_twins();
    let paths = story_paths(dir.path());
    // Chương đã dịch dùng tên mới "Tiêu Xá" cho 萧姹 — giữ tên cũ thì đoạn này cần thay.
    fs::write(dir.path().join("raw").join("0001.txt"), "萧姹笑了。\n萧诧走了。").unwrap();
    fs::create_dir_all(dir.path().join("out")).unwrap();
    fs::write(dir.path().join("out").join("0001.txt"), "Tiêu Xá cười.\n\nTiêu Sá đi rồi.\n").unwrap();
    resolve_pending(&paths, "萧姹", PendingChoice::KeepOld).unwrap().unwrap();
    let pending = load_pending(&paths);
    assert_eq!(pending.len(), 1, "lỡ đóng hộp thoại Rà vẫn còn câu hỏi để mở lại");
    let follow = &pending[0];
    assert_eq!(follow.kind, SimilarKind::OldUsage);
    assert_eq!((follow.source.as_str(), follow.target.as_str()), ("萧姹", "Tiêu Sá"));
    assert_eq!(follow.similar_target, "Tiêu Xá", "cụm sai điền sẵn");
    assert_eq!((follow.source_count, follow.similar_count), (1, 1));
    // Đã xem → mất hẳn, không gộp gì thêm.
    assert!(resolve_pending(&paths, "萧姹", PendingChoice::Dismiss).unwrap().is_none());
    assert!(load_pending(&paths).is_empty());
}

#[test]
fn dung_ten_moi_doi_muc_cu() {
    let dir = story_with_twins();
    let paths = story_paths(dir.path());
    let hint = resolve_pending(&paths, "萧姹", PendingChoice::UseNew).unwrap().unwrap();
    assert_eq!((hint.key.as_str(), hint.to.as_str()), ("萧诧", "Tiêu Xá"));
    assert_eq!(load_story_config(&paths).unwrap().glossary["names"]["萧诧"], "Tiêu Xá");
}

#[test]
fn hai_thu_khac_nhau_chi_bo_cau_hoi() {
    let dir = story_with_twins();
    let paths = story_paths(dir.path());
    assert!(resolve_pending(&paths, "萧姹", PendingChoice::Dismiss).unwrap().is_none());
    let story = load_story_config(&paths).unwrap();
    assert_eq!(story.glossary["names"]["萧姹"], "Tiêu Xá");
    assert!(load_pending(&paths).is_empty());
    assert!(resolve_pending(&paths, "萧姹", PendingChoice::Dismiss).is_err(), "đã trả lời rồi thì báo lỗi");
}

/// Mục học muộn kiểu Cẩu Tại Loạn Thế (2026-12-04): 渔户 khai ở ch.35 là "ngư hộ" trong khi 34 chương trước dịch
/// "dân chài". Ba chương đã chốt dịch "dân chài", chương 4 đang chờ chốt khai "ngư hộ".
fn story_old_usage() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("raw")).unwrap();
    fs::create_dir_all(root.join("out")).unwrap();
    let chapters = [
        ("0001", "第1章 渔户\n\n渔户老爹今天没回来。\n\n周牧烧了一锅水。\n\n村里的渔户都去了河边。\n\n天黑了。",
         "Chương 1: Dân chài\n\nCha dân chài hôm nay không về.\n\nChu Mục đun một nồi nước.\n\nDân chài trong thôn đều ra bờ sông.\n\nTrời tối rồi.\n"),
        ("0002", "第2章 出船\n\n渔户们早早出船。\n\n河面起了雾。\n\n渔户的日子不好过。",
         "Chương 2: Ra thuyền\n\nĐám dân chài ra thuyền từ sớm.\n\nMặt sông nổi sương.\n\nNgày tháng của dân chài chẳng dễ chịu.\n"),
        ("0003", "第3章 风浪\n\n他也是渔户出身。\n\n鱼篓空了。\n\n渔户最怕风浪。",
         "Chương 3: Sóng gió\n\nHắn cũng xuất thân dân chài.\n\nGiỏ cá trống trơn.\n\nDân chài sợ nhất sóng gió.\n"),
    ];
    for (id, raw, out) in chapters {
        fs::write(root.join("raw").join(format!("{id}.txt")), raw).unwrap();
        fs::write(root.join("out").join(format!("{id}.txt")), out).unwrap();
    }
    fs::write(root.join("raw").join("0004.txt"), "第4章 收鱼\n\n渔户们把鱼交给鱼行。\n\n鱼行压价。\n\n渔户敢怒不敢言。").unwrap();
    run_init(root, "qt-ai").unwrap();
    let paths = story_paths(root);
    let mut state = qt_ai_core::story_fs::load_state(&paths).unwrap();
    for id in ["0001", "0002", "0003"] {
        state.chapters.get_mut(id).unwrap().status = qt_ai_core::story_fs::ChapterStatus::Done;
    }
    state.chapters.get_mut("0004").unwrap().status = qt_ai_core::story_fs::ChapterStatus::Translating;
    qt_ai_core::story_fs::save_state(&paths, &state).unwrap();
    let work = root.join("work");
    fs::create_dir_all(&work).unwrap();
    fs::write(
        work.join("0004.draft.md"),
        "[[1]] Chương 4: Thu cá\n\n[[2]] Đám ngư hộ đem cá giao cho hàng cá.\n\n[[3]] Hàng cá ép giá.\n\n[[4]] Ngư hộ giận mà không dám nói.",
    )
    .unwrap();
    fs::write(work.join("0004.glossary.json"), r#"{"entries":[{"source":"渔户","target":"ngư hộ","category":"common"}]}"#).unwrap();
    dir
}

#[test]
fn doan_cach_dich_cu_tu_cac_chuong_da_chot() {
    let dir = story_old_usage();
    let paths = story_paths(dir.path());
    let guess = qt_ai_core::backfill::guess_old_rendering(&paths, "渔户", "ngư hộ").unwrap();
    assert_eq!(guess.as_deref(), Some("dân chài"), "cụm dài nhất có ở mọi đoạn cũ, không có ở đoạn khác");
    // Ít hơn 3 đoạn cũ, hay không có cụm chung: không đoán.
    assert_eq!(qt_ai_core::backfill::guess_old_rendering(&paths, "鱼篓", "giỏ tre").unwrap(), None);
    // Chữ đơn lẻ ("chài", "dân") không phải cách dịch của khoá hai chữ; cụm phải khớp số lần khoá có trong raw.
    assert_ne!(qt_ai_core::backfill::guess_old_rendering(&paths, "渔户", "ngư hộ").unwrap().as_deref(), Some("dân"));
}

/// Chương cũ chỉ khác hoa/thường (通窍 "thông khiếu" ↔ "Thông Khiếu", Cẩu Tại Loạn Thế): cách cũ chính là dạng đó,
/// không được nhặt chữ rác ("tu", "trẻ") vì loại mọi cụm nằm trong target.
#[test]
fn chuong_cu_chi_khac_hoa_thuong_thi_cach_cu_la_dang_do() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("raw")).unwrap();
    fs::create_dir_all(root.join("out")).unwrap();
    for (id, raw, out) in [
        ("0001", "他开始通窍。\n\n天亮了。", "Hắn bắt đầu thông khiếu.\n\nTrời sáng rồi.\n"),
        ("0002", "通窍很难。\n\n他喝了水。", "Thông khiếu rất khó.\n\nHắn uống nước.\n"),
        ("0003", "终于通窍了。\n\n他笑了。", "Cuối cùng cũng thông khiếu rồi.\n\nHắn cười.\n"),
    ] {
        fs::write(root.join("raw").join(format!("{id}.txt")), raw).unwrap();
        fs::write(root.join("out").join(format!("{id}.txt")), out).unwrap();
    }
    run_init(root, "qt-ai").unwrap();
    let paths = story_paths(root);
    assert_eq!(qt_ai_core::backfill::guess_old_rendering(&paths, "通窍", "Thông Khiếu").unwrap().as_deref(), Some("thông khiếu"));
}

#[test]
fn chot_chuong_khai_muc_trai_cach_dich_cu_thi_cau_hoi_co_san_cach_cu() {
    let dir = story_old_usage();
    let paths = story_paths(dir.path());
    let result = qt_ai_core::commands::accept::run_accept(dir.path(), "0004", true).unwrap();
    let pending = load_pending(&paths);
    let entry = pending.iter().find(|entry| entry.source == "渔户").expect("có câu hỏi cho 渔户");
    assert_eq!(entry.kind, SimilarKind::OldUsage);
    assert_eq!((entry.target.as_str(), entry.similar_target.as_str(), entry.guessed), ("ngư hộ", "dân chài", true));
    assert!(result.pending_notes.iter().any(|note| note.contains("“dân chài”")), "{:?}", result.pending_notes);
}

#[test]
fn giu_cach_cu_doi_glossary_ve_cach_cu_va_mo_ra_chuong_moi() {
    let dir = story_old_usage();
    let paths = story_paths(dir.path());
    qt_ai_core::commands::accept::run_accept(dir.path(), "0004", true).unwrap();
    let hint = resolve_pending(&paths, "渔户", PendingChoice::KeepOld).unwrap().unwrap();
    assert_eq!((hint.key.as_str(), hint.from.as_str(), hint.to.as_str()), ("渔户", "ngư hộ", "dân chài"));
    assert_eq!(load_story_config(&paths).unwrap().glossary["common"]["渔户"], "dân chài");
    // Chương 4 vừa chốt còn "ngư hộ": câu hỏi đổi thành Rà để thay về "dân chài", không còn nút Giữ cách cũ.
    let follow = load_pending(&paths).into_iter().find(|entry| entry.source == "渔户").expect("còn câu Rà");
    assert_eq!(follow.kind, SimilarKind::OldUsage);
    assert_eq!((follow.target.as_str(), follow.similar_target.as_str(), follow.guessed), ("dân chài", "ngư hộ", false));
    assert_eq!((follow.source_count, follow.similar_count), (9, 2), "đầu câu viết hoa (Dân chài) vẫn tính là có");
    // Rà: thay cả dạng viết hoa đầu câu "Ngư hộ" → "Dân chài".
    let done = qt_ai_core::backfill::backfill_glossary(&paths, "渔户", "ngư hộ", "dân chài", true).unwrap();
    assert_eq!((done.paragraphs, done.occurrences), (2, 2));
    let out = fs::read_to_string(dir.path().join("out").join("0004.txt")).unwrap();
    assert!(out.contains("Đám dân chài đem cá") && out.contains("Dân chài giận mà không dám nói"), "{out}");
    assert!(!out.contains("gư hộ"), "{out}");
}
