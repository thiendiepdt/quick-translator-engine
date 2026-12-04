//! `qt-ai lint`: soát cả truyện đã dịch trước khi xuất bản — các lỗi bản dịch từng chương không tự thấy
//! (review vo-han-ta-van-con-song-duoc, thau-huong-cao-thu).
mod common;

use qt_ai_core::commands::init::run_init;
use qt_ai_core::commands::lint::run_lint;
use qt_ai_core::commands::sync_progress::run_sync_progress;
use std::fs;
use std::path::Path;

/// Ghi raw ngay; bản dịch ghi sau `init` (sync-progress chỉ nhận bản dịch mới hơn state).
fn chapter(root: &Path, id: &str, raw: &str, out: &str) {
    fs::write(root.join("raw").join(format!("{id}.txt")), raw).unwrap();
    fs::write(root.join(format!("{id}.out.pending")), out).unwrap();
}

fn init_and_mark_done(root: &Path) {
    run_init(root, "qt-ai").unwrap();
    for entry in fs::read_dir(root).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(id) = name.strip_suffix(".out.pending") {
            // Ghi mới (không rename: rename giữ mtime cũ hơn state).
            std::thread::sleep(std::time::Duration::from_millis(5));
            fs::write(root.join("out").join(format!("{id}.txt")), fs::read_to_string(entry.path()).unwrap()).unwrap();
            fs::remove_file(entry.path()).unwrap();
        }
    }
}

fn story() -> tempfile::TempDir {
    common::isolate_base();
    let dir = tempfile::Builder::new().prefix("qt-ai-lint-").tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("raw")).unwrap();
    fs::create_dir_all(root.join("out")).unwrap();
    chapter(
        root,
        "0001",
        "476 沧澜爽一把\n阳光洒下来，何言洲笑了。\n张黎和张丽来了。\n",
        "Chương 476: Quậy một phen sướng tay ở Thương Lan\n\nDưới làn Ánh Dương, Hạ Ngôn Châu cười.\n\nRồi của Trương Lê và của Trương Lệ, cả của Trương Lê nữa.\n",
    );
    chapter(
        root,
        "0002",
        "477 沧澜爽两把\n阳光很暖，何言洲点头。\n",
        "Chương 477: Thương Lan sướng hai ván\n\nÁnh nắng rất ấm, Hạ Ngôn Châu gật đầu.\n",
    );
    chapter(
        root,
        "0003",
        "478 沧澜爽三把\n阳光刺眼。\n何言洲说：“走。”\n",
        "Chương 478: Quậy ba phen sướng tay ở Thương Lan\n\nánh nắng chói mắt,\n\nlời của Hà Ngôn Châu: \"Đi.\" 你\n",
    );
    chapter(
        root,
        "0004",
        "479 番外——毕尚特殊cg①①\n何言洲来了。\n第二段。\nPS:还有番外哦\n",
        "Chương 479: Ngoại truyện ①①\n\nvà rồi Hà Ngôn Châu tới.\n\nPS: Còn ngoại truyện nhé\n",
    );
    chapter(root, "0005", "480 完结碎碎念\n谢谢大家。\n", "Chương 480: Lời lải nhải kết truyện\n\nCảm ơn mọi người.\n");
    init_and_mark_done(root);
    let story_json = root.join("story.json");
    let mut story: serde_json::Value = serde_json::from_str(&fs::read_to_string(&story_json).unwrap()).unwrap();
    story["glossary"]["common"] = serde_json::json!({ "阳光": "Ánh Dương" });
    story["glossary"]["names"] =
        serde_json::json!({ "何言洲": "Hà Ngôn Châu", "张黎": "Trương Lê", "张丽": "Trương Lệ", "段延庆": "Đoạn Duyên Khánh" });
    fs::write(&story_json, serde_json::to_string_pretty(&story).unwrap()).unwrap();
    run_sync_progress(root).unwrap();
    dir
}

#[test]
fn lint_bat_loi_ca_truyen() {
    let dir = story();
    let report = run_lint(dir.path()).unwrap();
    assert_eq!(report.chapters, 5);

    assert_eq!(report.han, vec!["0003"]);
    assert_eq!(report.paragraph_mismatch, vec![("0004".to_string(), 4, 3)]);
    assert_eq!(report.straight_quotes, vec![("0003".to_string(), 2)]);
    assert_eq!(report.circled_titles, vec!["0004"]);

    // Loạt 沧澜爽N把: 0002 lệch khung với 0001, 0003.
    assert_eq!(report.title_series.len(), 1, "{:?}", report.title_series);
    let series = &report.title_series[0];
    assert_eq!(series.pattern, "沧澜爽#把");
    let ids: Vec<Vec<&str>> = series.variants.iter().map(|v| v.ids.iter().map(String::as_str).collect()).collect();
    assert_eq!(ids, vec![vec!["0001", "0003"], vec!["0002"]]);

    // 阳光 là từ thường: raw có ở 3 chương, bản dịch dùng target ở 1 chương.
    assert_eq!(report.common_word_terms.len(), 1);
    let term = &report.common_word_terms[0];
    assert_eq!((term.source.as_str(), term.target.as_str(), term.raw_chapters), ("阳光", "Ánh Dương", 3));
    assert_eq!(term.used, vec!["0001"]);

    // Hạ/Hà Ngôn Châu lệch dấu (chỉ Hà Ngôn Châu là glossary); Trương Lê/Lệ đều là glossary → hai người khác nhau.
    assert_eq!(report.name_variants.len(), 1, "{:?}", report.name_variants);
    let spellings: Vec<&str> = report.name_variants[0].iter().map(|v| v.text.as_str()).collect();
    assert_eq!(spellings, vec!["Hạ Ngôn Châu", "Hà Ngôn Châu"]);

    let notes: Vec<&str> = report.author_notes.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(notes, vec!["0004", "0005"]);

    // Bảng "Họ đọc khác âm thường" của prompt: 段 là Đoàn — glossary học sai thì cả truyện sai theo.
    assert_eq!(
        report.surname_readings,
        vec![("段延庆".to_string(), "Đoạn Duyên Khánh".to_string(), "Đoàn Duyên Khánh".to_string())]
    );

    assert_eq!(report.comma_end, vec![("0003".to_string(), 1)]);
    assert_eq!(report.lowercase_start, vec![("0003".to_string(), 2), ("0004".to_string(), 1)]);

    let markdown = report.to_markdown();
    for heading in ["Chữ Hán", "Số đoạn", "Ngoặc kép thẳng", "Tiêu đề", "trùng từ thường", "Tên lệch dấu", "Họ đọc sai", "Lời tác giả", "Trình bày"] {
        assert!(markdown.contains(heading), "thiếu mục {heading}:\n{markdown}");
    }
}

#[test]
fn truyen_sach_thi_bao_cao_khong_co_muc_loi() {
    common::isolate_base();
    let dir = tempfile::Builder::new().prefix("qt-ai-lint-clean-").tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("raw")).unwrap();
    fs::create_dir_all(root.join("out")).unwrap();
    chapter(root, "0001", "第1章 夜雨\n她抬起头。\n", "Chương 1: Mưa đêm\n\nNàng ngẩng đầu.\n");
    init_and_mark_done(root);
    run_sync_progress(root).unwrap();
    let report = run_lint(root).unwrap();
    assert_eq!(report.chapters, 1);
    assert!(report.is_clean(), "{report:?}");
    assert!(report.to_markdown().contains("Không thấy lỗi"));
}
