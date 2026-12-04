//! Thuật ngữ không có trong glossary bị dịch lại mỗi lượt agy (review 9 truyện 2026-12-04: 王后 "vương hậu" /
//! "hoàng hậu", 宿主 "vật chủ" / "ký chủ", 刑警 "hình cảnh" / "cảnh sát hình sự"). Phát chương mới thì nhắc cách
//! dịch các chương trước đã dùng; quét cả truyện thì báo thuật ngữ đang có nhiều cách dịch.
mod common;

use qt_ai_core::commands::init::run_init;
use qt_ai_core::commands::next::run_next;
use qt_ai_core::story_fs::{load_story_config, story_paths};
use qt_ai_core::term_drift::{established_renderings, scan_term_drift};
use std::fs;

/// Câu có 王后 với chữ đứng trước / sau khác nhau (thuật ngữ đứng độc lập), bản dịch tương ứng dùng `queen`.
fn queen_lines(chapter: usize, queen: &str) -> (Vec<String>, Vec<String>) {
    let raw = [
        "侍卫看见王后走进大殿。",
        "国王与王后并肩而立。",
        "老人说王后今天心情很好。",
        "那位王后笑了笑。",
        "众人向王后行礼，王后点头。",
    ];
    let out = [
        format!("Thị vệ thấy {queen} bước vào đại điện."),
        format!("Quốc vương và {queen} đứng sóng vai."),
        format!("Ông lão nói hôm nay {queen} rất vui."),
        format!("Vị {queen} ấy mỉm cười."),
        format!("Mọi người hành lễ với {queen}, {queen} gật đầu."),
    ];
    // Câu đệm (không có 王后) để cách dịch của 王后 tập trung ở đoạn có nó như truyện thật.
    let filler = [
        ("风吹过城墙。", "Gió thổi qua tường thành."),
        ("天色渐渐暗了下来。", "Trời dần tối xuống."),
        ("远处传来钟声。", "Phía xa vọng lại tiếng chuông."),
        ("他沉默了很久。", "Hắn im lặng rất lâu."),
    ];
    let mut raw_lines = vec![format!("第{chapter}章")];
    let mut out_lines = vec![format!("Chương {chapter}")];
    for (r, o) in raw.iter().zip(&out) {
        raw_lines.push(r.to_string());
        out_lines.push(o.clone());
        for (filler_raw, filler_out) in filler.iter().cycle().take(8) {
            raw_lines.push(filler_raw.to_string());
            out_lines.push(filler_out.to_string());
        }
    }
    (raw_lines, out_lines)
}

/// Truyện có các chương đã dịch (raw + out) với cách dịch 王后 cho từng chương, cộng một chương chưa dịch.
fn story(renderings: &[&str]) -> tempfile::TempDir {
    common::isolate_base();
    let dir = tempfile::Builder::new().prefix("qt-ai-drift-").tempdir().unwrap();
    fs::create_dir_all(dir.path().join("raw")).unwrap();
    fs::create_dir_all(dir.path().join("out")).unwrap();
    for (index, queen) in renderings.iter().enumerate() {
        let (raw, out) = queen_lines(index + 1, queen);
        fs::write(dir.path().join("raw").join(format!("{:04}.txt", index + 1)), raw.join("\n\n")).unwrap();
        fs::write(dir.path().join("out").join(format!("{:04}.txt", index + 1)), out.join("\n\n")).unwrap();
    }
    let next = renderings.len() + 1;
    fs::write(dir.path().join("raw").join(format!("{next:04}.txt")), format!("第{next}章\n\n王后走进花园。")).unwrap();
    run_init(dir.path(), "qt-ai").unwrap();
    dir
}

#[test]
fn nho_cach_dich_cac_chuong_truoc_cho_chuong_moi() {
    let dir = story(&["hoàng hậu", "hoàng hậu", "hoàng hậu"]);
    let paths = story_paths(dir.path());
    let story = load_story_config(&paths).unwrap();
    let found = established_renderings(&paths, &story, "0004", "王后走进花园。").unwrap();
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!((found[0].source.as_str(), found[0].rendering.as_str()), ("王后", "hoàng hậu"));
    // Phát chương mới (0001–0003 đã có bản dịch nhưng state chưa chốt: đánh dấu done để next phát 0004).
    let mut state = qt_ai_core::story_fs::load_state(&paths).unwrap();
    for id in ["0001", "0002", "0003"] {
        state.chapters.get_mut(id).unwrap().status = qt_ai_core::story_fs::ChapterStatus::Done;
    }
    qt_ai_core::story_fs::save_state(&paths, &state).unwrap();
    let next = run_next(dir.path()).unwrap();
    assert_eq!(next.chapter_id, "0004");
    assert!(next.chapter_text.contains("王后 → hoàng hậu"), "{}", next.chapter_text);
}

#[test]
fn chua_co_chuong_nao_dich_hoac_da_co_trong_glossary_thi_khong_nhac() {
    let dir = story(&[]);
    let paths = story_paths(dir.path());
    let story = load_story_config(&paths).unwrap();
    assert!(established_renderings(&paths, &story, "0001", "王后走进花园。").unwrap().is_empty());

    let dir = self::story(&["hoàng hậu", "hoàng hậu", "hoàng hậu"]);
    let paths = story_paths(dir.path());
    let mut story = load_story_config(&paths).unwrap();
    story.glossary.entry("common".into()).or_default().insert("王后".into(), "hoàng hậu".into());
    assert!(established_renderings(&paths, &story, "0004", "王后走进花园。").unwrap().is_empty());
    // Cụm chứa khoá glossary (那位王后 chứa 王后… ở đây: 王 là mục khác) — phần đó glossary đã lo, không nhắc.
    let mut story = load_story_config(&paths).unwrap();
    story.glossary.entry("names".into()).or_default().insert("王后".into(), "Hoàng Hậu".into());
    let found = established_renderings(&paths, &story, "0004", "那位王后走进花园。").unwrap();
    assert!(found.iter().all(|e| !e.source.contains("王后")), "{found:?}");
}

#[test]
fn quet_ca_truyen_bao_thuat_ngu_dich_nhieu_kieu() {
    let dir = story(&["vương hậu", "vương hậu", "vương hậu", "hoàng hậu", "hoàng hậu", "hoàng hậu"]);
    let paths = story_paths(dir.path());
    let story = load_story_config(&paths).unwrap();
    let found = scan_term_drift(&paths, &story).unwrap();
    let queen = found.iter().find(|drift| drift.source == "王后").expect("có 王后");
    let renderings: Vec<(&str, usize)> = queen.renderings.iter().map(|r| (r.text.as_str(), r.paragraphs)).collect();
    assert_eq!(renderings, vec![("vương hậu", 15), ("hoàng hậu", 15)]);
    // Mỗi cách một khúc chương liền: gom cụm cao, có cách là âm Hán-Việt.
    assert!(queen.clustering > 0.9 && queen.han_viet, "{queen:?}");
}

#[test]
fn lint_bao_thuat_ngu_dich_nhieu_kieu() {
    let dir = story(&["vương hậu", "vương hậu", "vương hậu", "hoàng hậu", "hoàng hậu", "hoàng hậu"]);
    let paths = story_paths(dir.path());
    let mut state = qt_ai_core::story_fs::load_state(&paths).unwrap();
    for chapter in state.chapters.values_mut().take(6) {
        chapter.status = qt_ai_core::story_fs::ChapterStatus::Done;
    }
    qt_ai_core::story_fs::save_state(&paths, &state).unwrap();
    let report = qt_ai_core::commands::lint::run_lint(dir.path()).unwrap();
    let queen = report.term_drifts.iter().find(|drift| drift.source == "王后").expect("có 王后");
    assert_eq!(queen.renderings, vec![("vương hậu".to_string(), 15), ("hoàng hậu".to_string(), 15)]);
    assert!(report.to_markdown().contains("王后: vương hậu ×15 / hoàng hậu ×15"), "{}", report.to_markdown());
}
