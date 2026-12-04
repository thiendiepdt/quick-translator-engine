//! Họ đọc khác âm thường (bảng "Họ đọc khác âm thường" của prompt gốc): review 9 truyện 2026-12-04, Thiên Long học
//! 段 → "Đoạn" vào glossary từ chương đầu rồi ~2730 chỗ sai theo. Tên mới khai sai họ thì sửa lúc chốt chương.

use qt_ai_core::prompt::base_prompt;
use qt_ai_core::story::{GenreNames, StoryGenre};
use qt_ai_core::surnames::{fix_name_target, surname_rules};

#[test]
fn bang_ho_doc_tu_prompt_goc_va_sua_ten_sai_ho() {
    let rules = surname_rules(base_prompt(&StoryGenre::default()));
    let fix = |source: &str, target: &str| fix_name_target(&rules, source, target);
    assert_eq!(fix("段正鸿", "Đoạn Chính Hồng").as_deref(), Some("Đoàn Chính Hồng"));
    assert_eq!(fix("段正鸿", "Đoàn Chính Hồng"), None);
    assert_eq!(fix("段", "Đoạn").as_deref(), Some("Đoàn"));
    // Một họ nhiều cách đọc sai.
    assert_eq!(fix("从容", "Tùng Dung").as_deref(), Some("Tòng Dung"));
    assert_eq!(fix("从容", "Thung Dung").as_deref(), Some("Tòng Dung"));
    // Họ kép: cột Đúng / SAI xếp theo thứ tự chữ Hán; họ kép xét trước họ đơn (单于 ≠ 单).
    assert_eq!(fix("长孙无忌", "Trường Tôn Vô Kỵ").as_deref(), Some("Trưởng Tôn Vô Kỵ"));
    assert_eq!(fix("单于", "Đơn Vu").as_deref(), Some("Thiền Vu"));
    assert_eq!(fix("单雄信", "Đơn Hùng Tín").as_deref(), Some("Thiện Hùng Tín"));
}

#[test]
fn khong_phai_ten_nguoi_viet_hoa_thi_khong_dung() {
    let rules = surname_rules(base_prompt(&StoryGenre::default()));
    let fix = |source: &str, target: &str| fix_name_target(&rules, source, target);
    // Chức danh lọt vào names (区长 = khu trưởng), tên gọi lặp (乐乐), chữ đầu không phải họ.
    assert_eq!(fix("区长", "Khu trưởng"), None);
    assert_eq!(fix("乐乐", "Lạc Lạc"), None);
    assert_eq!(fix("段正鸿", "Đoạnh Chính"), None);
    // Truyện tên phương Tây: prompt không có bảng.
    let foreign = StoryGenre { names: GenreNames::Foreign, ..StoryGenre::default() };
    assert!(surname_rules(base_prompt(&foreign)).is_empty());
}
