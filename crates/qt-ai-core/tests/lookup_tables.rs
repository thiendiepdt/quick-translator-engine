//! Bảng tra theo chữ Hán của luật dịch (mục 2 thuật ngữ thể loại, 5 từ vựng, 6 khẩu ngữ) chỉ đưa vào prompt chương
//! những dòng có khoá xuất hiện trong raw, đặt ở phần riêng của chương: dòng chương không chạm tới thì model đằng
//! nào cũng không dùng, còn phần luật đứng trước giữ y hệt giữa các chương (cache được, và lượt agy chỉ cần đọc
//! luật một lần). Bảng mẫu chống convert dạy cách viết câu chứ không phải tra từ → giữ nguyên trong luật.

use qt_ai_core::cast::Cast;
use qt_ai_core::lookup_tables::{chapter_section, split, LOOKUP_HEADING};
use qt_ai_core::prompt::{build_chapter_prompt, build_chapter_prompt_parts, TranslationGlossary};
use qt_ai_core::story::StoryConfig;
use serde_json::json;

fn story(setting: &str) -> StoryConfig {
    StoryConfig::normalize(&json!({ "name": "Truyện thử", "genre": { "setting": setting, "names": "han" } }))
}

fn prompt(setting: &str, source: &str) -> String {
    build_chapter_prompt(&TranslationGlossary::new(), &story(setting), &Cast::default(), "0001", source)
}

#[test]
fn bang_tra_chi_giu_dong_raw_co_va_nam_sau_phan_luat() {
    let got = prompt("ancient", "他终于筑基了，妈的，真不容易。");
    let lookup = got.find(LOOKUP_HEADING).expect("có mục bảng tra của chương");
    // Dòng có trong raw: đúng một lần, nằm trong mục của chương (sau phần luật), kèm tên bảng và dòng tiêu đề bảng.
    for row in ["| 筑基   | Trúc Cơ         |", "| 妈的 | Mẹ nó / Mẹ kiếp |"] {
        assert_eq!(got.matches(row).count(), 1, "{row}");
        assert!(got.find(row).unwrap() > lookup, "{row} phải nằm trong mục của chương");
    }
    let section = &got[lookup..];
    assert!(section.contains("## Cảnh giới & Tu luyện\n| Trung  | Việt (Hán-Việt) |\n| ------ | --------------- |\n| 筑基"), "{section}");
    // Dòng raw không có: không còn ở đâu trong prompt.
    for absent in ["| 元婴   | Nguyên Anh      |", "| 开挂 | bật hack |"] {
        assert!(!got.contains(absent), "{absent}");
    }
    // Bảng mẫu chống convert và bảng "Tránh dùng" (cột đầu tiếng Việt) giữ nguyên trong luật dù raw không có khoá.
    let rules = &got[..lookup];
    assert!(rules.contains("| 幽幽叹息 | khẽ thở dài / thở dài | u u thở dài |"));
    assert!(rules.contains("| bi thê / u thê | bi thương / u sầu |"));
    // Chỗ bảng bị rút để lại một dòng trỏ, model biết bảng đã chuyển xuống.
    assert!(rules.contains("### Cảnh giới & Tu luyện\n\n_(bảng tra"), "{}", &rules[rules.find("### Cảnh giới").unwrap()..][..200]);
}

#[test]
fn raw_khong_cham_dong_nao_thi_khong_co_muc_bang_tra() {
    let got = prompt("modern", "风吹过。");
    assert!(!got.contains(LOOKUP_HEADING), "{got}");
}

#[test]
fn phan_luat_giong_het_giua_cac_chuong_phan_chuong_mang_bang_tra() {
    let story = story("mixed");
    let parts = |source: &str| build_chapter_prompt_parts(&TranslationGlossary::new(), &story, &Cast::default(), "0001", source);
    let (a, b) = (parts("他终于筑基了。"), parts("元婴老怪笑了，哈哈。"));
    assert_eq!(a.rules, b.rules, "luật không phụ thuộc raw của chương");
    assert!(a.chapter.contains("| 筑基") && !a.chapter.contains("| 元婴"));
    assert!(b.chapter.contains("| 元婴") && !b.chapter.contains("| 筑基"));
    // Prompt đầy đủ = luật + phần chương, đúng thứ tự.
    assert_eq!(build_chapter_prompt(&TranslationGlossary::new(), &story, &Cast::default(), "0001", "他终于筑基了。"), format!("{}{}", a.rules, a.chapter));
}

#[test]
fn split_chi_rut_bang_tra_han_trong_muc_2_5_6() {
    let rules = "# Quy tắc dịch thuật\n\n## 1. Đại từ nhân xưng\n\n| Tiếng Trung | Dùng |\n| --- | --- |\n| 我 | ta |\n\n\
## 2. Thuật ngữ\n\n### Chống văn convert máy móc\n\n| Raw | Tự nhiên |\n| --- | --- |\n| 幽幽叹息 | khẽ thở dài |\n\n\
### Vật phẩm\n\nDùng bảng sau:\n\n| Trung | Việt |\n| --- | --- |\n| 灵石 | linh thạch |\n| 丹药 | đan dược |\n\n\
## 5. Từ vựng\n\n### Tránh dùng\n\n| Tránh | Dùng thay |\n| --- | --- |\n| bi thê | bi thương |\n| 脑海里 | trong đầu |\n\n\
## 8. Biên tập\n\n| Trung | Việt |\n| --- | --- |\n| 灵石 | linh thạch |\n";
    let got = split(rules);
    // Mục 1 và mục 8 không đụng; bảng convert và bảng cột đầu tiếng Việt giữ nguyên.
    assert!(got.rules.contains("| 我 | ta |") && got.rules.contains("| 幽幽叹息 | khẽ thở dài |"));
    assert!(got.rules.contains("| bi thê | bi thương |") && got.rules.contains("## 8. Biên tập\n\n| Trung | Việt |\n| --- | --- |\n| 灵石"));
    assert!(got.rules.contains("### Vật phẩm\n\nDùng bảng sau:\n\n_(bảng tra"), "{}", got.rules);
    assert!(!got.rules.contains("| 丹药"), "{}", got.rules);
    // Một bảng rút (Vật phẩm) + bảng convert chỉ để nhắc lại.
    let reminders: Vec<bool> = got.tables.iter().map(|table| table.reminder).collect();
    assert_eq!(reminders, vec![true, false]);
    assert_eq!(chapter_section(&got.tables, "没有关键词"), "");
    let section = chapter_section(&got.tables, "他拿出一块灵石。");
    assert!(section.contains("## Vật phẩm\n| Trung | Việt |\n| --- | --- |\n| 灵石 | linh thạch |\n") && !section.contains("丹药"), "{section}");
    // Luật không có mục 2/5/6 (base sửa tay, prompt riêng của truyện): giữ nguyên.
    let custom = "Dịch sát nghĩa.\n\n| Trung | Việt |\n| --- | --- |\n| 灵石 | linh thạch |\n";
    assert_eq!(split(custom).rules, custom);
    assert!(split(custom).tables.is_empty());
}

/// Bảng mẫu chống convert ở lại trong luật (dạy cách viết câu), nhưng luật chỉ đọc một lần đầu lượt agy: A/B
/// 2026-12-02 bản đọc luật một lần dịch 半点 thành "nửa điểm" ở chương thứ 4 của lượt, bản đọc cả prompt mỗi chương
/// không. Dòng nào raw có mẫu thì nhắc lại ở phần riêng của chương; dòng mẫu câu nhiều cụm chỉ nhắc khi raw đủ mọi cụm.
#[test]
fn dong_chong_convert_raw_co_mau_thi_nhac_lai_o_phan_chuong() {
    let story = story("ancient");
    let parts = |source: &str| build_chapter_prompt_parts(&TranslationGlossary::new(), &story, &Cast::default(), "0001", source);
    let row = "| 半点 (phủ định) | chút nào / mảy may | nửa điểm |";
    let pattern = "| 还没……半点，反而…… |";

    let got = parts("那里没有半点星光。");
    assert!(got.rules.contains(row), "bảng đầy đủ vẫn ở luật");
    let lookup = &got.chapter[got.chapter.find(LOOKUP_HEADING).expect("có mục bảng tra")..];
    assert!(lookup.contains("## Chống văn convert máy móc (nhắc lại") && lookup.contains(row), "{lookup}");
    assert!(!lookup.contains(pattern), "mẫu câu thiếu 还没 / 反而 thì không nhắc: {lookup}");

    let got = parts("他还没出半点力，反而先倒下了。");
    assert!(got.chapter.contains(pattern), "{}", got.chapter);
    // Không có mẫu nào thì không nhắc gì.
    assert!(!parts("风吹过。").chapter.contains("Chống văn convert"));
}

/// Mục "Suy nghĩ trước khi dịch" (bắt model nghĩ từng đoạn: ai nói với ai, xưng hô thế nào) nằm ở phần riêng của
/// chương: A/B Vô Hạn 2026-12-02, bản đọc luật một lần mỗi lượt nghĩ 3,5–5k token ở chương 2–4 của lượt (bản đọc
/// cả prompt: 9–17k) và sai 3 cặp xưng hô đã chốt, đều ở những chương đó.
#[test]
fn muc_suy_nghi_truoc_khi_dich_nam_o_phan_chuong_dung_mot_lan() {
    let story = story("mixed");
    let parts = build_chapter_prompt_parts(&TranslationGlossary::new(), &story, &Cast::default(), "0001", "他笑了。");
    let heading = "# Suy nghĩ trước khi dịch\n";
    assert!(!parts.rules.contains(heading), "luật không còn mục này");
    assert!(parts.chapter.starts_with(&format!("\n{heading}")), "{}", &parts.chapter[..200.min(parts.chapter.len())]);
    assert!(parts.chapter.contains("ai đang nói với ai và xưng hô thế nào"));
    let full = format!("{}{}", parts.rules, parts.chapter);
    assert_eq!(full.matches(heading).count(), 1);
    // Mục kế tiếp của luật vẫn nối liền như cũ.
    assert!(parts.rules.contains("# Ngữ cảnh tác vụ chuyển ngữ") && parts.rules.contains("# Ràng buộc hệ thống"));
}
