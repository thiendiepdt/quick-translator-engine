//! Mục glossary có khoá trùng từ thường (阳光, 努力, 十八…) không nằm trong khối "BẮT BUỘC": raw dùng nghĩa thường
//! thì model phải dịch theo câu. Bài học vo-han-ta-van-con-song-duoc: 阳光 → "Ánh Dương" (từ khoá của một nhân vật)
//! bị áp cho mọi chữ "ánh nắng", 努力 → "Nỗ Lực" cho mọi chữ "cố gắng".

use qt_ai_core::cast::Cast;
use qt_ai_core::prompt::{build_chapter_prompt, TranslationGlossary};
use qt_ai_core::story::StoryConfig;
use serde_json::json;

fn story(glossary: serde_json::Value) -> StoryConfig {
    StoryConfig::normalize(&json!({
        "name": "Truyện thử",
        "genre": { "setting": "mixed", "names": "han" },
        "glossary": glossary,
    }))
}

fn section<'a>(prompt: &'a str, heading: &str) -> Option<&'a str> {
    let start = prompt.find(heading)?;
    let rest = &prompt[start + heading.len()..];
    let end = rest.find("\n# ").unwrap_or(rest.len());
    Some(&rest[..end])
}

const STRICT: &str = "\n# Từ điển riêng của truyện\n";
const AMBIGUOUS: &str = "\n# Mục từ điển trùng từ thường\n";

#[test]
fn khoa_trung_tu_thuong_tach_khoi_khoi_bat_buoc() {
    let story = story(json!({
        "names": { "十八": "Thập Bát", "李定国": "Lý Định Quốc" },
        "common": { "阳光": "Ánh Dương", "魔修": "ma tu" },
    }));
    let source = "阳光洒在十八身上，李定国是个魔修。";
    let prompt = build_chapter_prompt(&TranslationGlossary::new(), &story, &Cast::default(), "0001", source);

    let strict = section(&prompt, STRICT).expect("vẫn có khối từ điển bắt buộc");
    assert!(strict.contains("李定国") && strict.contains("魔修"), "{strict}");
    assert!(!strict.contains("阳光") && !strict.contains("十八"), "{strict}");

    let ambiguous = section(&prompt, AMBIGUOUS).expect("có khối mục trùng từ thường");
    assert!(ambiguous.contains("- 阳光 → Ánh Dương") && ambiguous.contains("- 十八 → Thập Bát"), "{ambiguous}");
    assert!(!ambiguous.contains("李定国") && !ambiguous.contains("魔修"), "{ambiguous}");
    // Không chặn tên thật trùng từ thường: dặn dùng target khi raw dùng làm tên riêng / từ khoá.
    assert!(ambiguous.contains("tên riêng") && ambiguous.contains("nghĩa thường"), "{ambiguous}");
}

#[test]
fn khoi_trung_tu_thuong_dung_ngay_sau_tu_dien_truoc_phan_nhan_vat() {
    let story = story(json!({ "names": { "李定国": "Lý Định Quốc" }, "common": { "努力": "Nỗ Lực" } }));
    let prompt = build_chapter_prompt(&TranslationGlossary::new(), &story, &Cast::default(), "0001", "李定国很努力。");
    let strict = prompt.find(STRICT).unwrap();
    let ambiguous = prompt.find(AMBIGUOUS).unwrap();
    assert!(strict < ambiguous);
    if let Some(cast) = prompt.find("\n# Nhân vật và xưng hô trong chương\n") {
        assert!(ambiguous < cast);
    }
}

#[test]
fn chi_co_muc_trung_tu_thuong_thi_khong_in_khoi_bat_buoc_rong() {
    let story = story(json!({ "common": { "努力": "Nỗ Lực" } }));
    let prompt = build_chapter_prompt(&TranslationGlossary::new(), &story, &Cast::default(), "0001", "他很努力。");
    assert!(!prompt.contains(STRICT), "{prompt}");
    assert!(section(&prompt, AMBIGUOUS).is_some_and(|s| s.contains("- 努力 → Nỗ Lực")));
}

#[test]
fn chuong_khong_cham_khoa_trung_tu_thuong_thi_khong_co_khoi() {
    let story = story(json!({ "names": { "李定国": "Lý Định Quốc" }, "common": { "努力": "Nỗ Lực" } }));
    let prompt = build_chapter_prompt(&TranslationGlossary::new(), &story, &Cast::default(), "0001", "李定国走了。");
    assert!(prompt.contains(STRICT));
    assert!(!prompt.contains(AMBIGUOUS));
}

/// JSON thụt lề tốn ~1/3 khối từ điển cho ngoặc, nháy, thụt đầu dòng (Kiếm Lai: 19,9k → 13,2k ký tự):
/// mỗi mục một dòng `khoá → target`, chia theo nhóm.
#[test]
fn khoi_bat_buoc_moi_muc_mot_dong_theo_nhom_khong_phai_json() {
    let story = story(json!({
        "names": { "李定国": "Lý Định Quốc", "赵静文": "Triệu Tĩnh Văn" },
        "places": { "落霞镇": "Lạc Hà Trấn" },
        "common": { "魔修": "ma tu" },
    }));
    let prompt = build_chapter_prompt(&TranslationGlossary::new(), &story, &Cast::default(), "0001", "李定国和赵静文在落霞镇见到魔修。");
    let strict = section(&prompt, STRICT).expect("có khối từ điển bắt buộc");
    for line in ["李定国 → Lý Định Quốc", "赵静文 → Triệu Tĩnh Văn", "落霞镇 → Lạc Hà Trấn", "魔修 → ma tu"] {
        assert!(strict.lines().any(|l| l == line), "thiếu dòng {line}: {strict}");
    }
    assert!(!strict.contains('{') && !strict.contains("\"李定国\""), "{strict}");
    let names = strict.find("## Tên nhân vật").expect("nhóm tên");
    let places = strict.find("## Địa danh").expect("nhóm địa danh");
    assert!(names < strict.find("李定国 →").unwrap() && places < strict.find("落霞镇 →").unwrap(), "{strict}");
}
