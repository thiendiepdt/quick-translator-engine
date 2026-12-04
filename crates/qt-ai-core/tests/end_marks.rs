//! Dấu kết chương đứng riêng bỏ khỏi raw trước khi dịch; lời tác giả (cảm ngôn, xin nghỉ, quảng cáo sách mới, PS)
//! giữ nguyên — nền tảng phát hành yêu cầu dịch đủ (2026-12-05).

use qt_ai_core::commands::init::run_init;
use qt_ai_core::end_marks::{is_end_mark, strip_end_marks};
use qt_ai_core::story_fs::story_paths;
use std::fs;

fn story(raw: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("raw")).unwrap();
    fs::write(dir.path().join("raw").join("0001.txt"), raw).unwrap();
    run_init(dir.path(), "qt-ai").unwrap();
    dir
}

#[test]
fn nhan_dau_ket_chuong_khong_nhan_cau_truyen() {
    for mark in ["（本章完）", "(本章完)", "（完）", "未完待续", "(未完待续)", "待续"] {
        assert!(is_end_mark(mark), "{mark}");
    }
    for story in ["完了，全完了。", "本章完结撒花，求月票！", "他说：“未完待续。”", "第2章 完"] {
        assert!(!is_end_mark(story), "{story}");
    }
}

#[test]
fn bo_dau_ket_chuong_giu_ps_va_loi_tac_gia() {
    let dir = story("第2章 出关\n\n叶凡缓缓睁开双眼。\n\n（本章完）\n\nPS：爆更两章！求推荐票！\n");
    let paths = story_paths(dir.path());
    assert_eq!(strip_end_marks(&paths, "0001").unwrap(), 1);
    let raw = fs::read_to_string(dir.path().join("raw/0001.txt")).unwrap();
    assert!(!raw.contains("本章完"), "{raw}");
    assert!(raw.contains("叶凡缓缓睁开双眼。") && raw.contains("PS：爆更两章！求推荐票！"), "PS là lời tác giả: giữ để dịch");
    assert_eq!(fs::read_to_string(dir.path().join("notes/0001.txt")).unwrap(), "（本章完）\n");
}

#[test]
fn chuong_toan_loi_tac_gia_giu_nguyen_tieu_de_khong_bi_bo() {
    // Cảm ngôn hoàn truyện: dịch đủ, chỉ bỏ dấu kết chương. Tiêu đề "完本感言" / "完" không bao giờ bị bỏ.
    let dir = story("完本感言\n\n恭贺本书完本！\n\n感谢小伙伴们一路以来的陪伴。\n\n(本章完)");
    let paths = story_paths(dir.path());
    assert_eq!(strip_end_marks(&paths, "0001").unwrap(), 1);
    assert_eq!(fs::read_to_string(dir.path().join("raw/0001.txt")).unwrap(), "完本感言\n\n恭贺本书完本！\n\n感谢小伙伴们一路以来的陪伴。\n");

    let untouched = "完\n\n全书完，感谢阅读。";
    let dir = story(untouched);
    assert_eq!(strip_end_marks(&story_paths(dir.path()), "0001").unwrap(), 0);
    assert_eq!(fs::read_to_string(dir.path().join("raw/0001.txt")).unwrap(), untouched, "không có gì bỏ thì không ghi file");
    assert!(!dir.path().join("notes").exists());
}
