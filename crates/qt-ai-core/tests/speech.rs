//! Truyện hỗn hợp mặc định tự xưng theo cảnh: cảnh hiện đại theo quan hệ (`tôi`, `em`, `tớ`…), cảnh cổ đại `ta`.
//! Review vo-han-ta-van-con-song-duoc: 391 chương phó bản, "ta" 2112 lần trong thoại hiện đại. `genre.speech = "ta"`
//! giữ luật cũ `ta` mọi cảnh (đô thị tu tiên — fix a16b87e). Chỗ gọi kiểu port truyền `GenreSetting` trần vẫn là
//! luật của qt-web (`ta` mọi cảnh) để golden không đổi.
mod common;

use qt_ai_core::cast::{addressing_rules_section, filter_new_pairs, legacy_self_pairs, Cast};
use qt_ai_core::check::check_violations;
use qt_ai_core::glossary::ExtractedPair;
use qt_ai_core::prompt::{build_chapter_prompt, TranslationGlossary};
use qt_ai_core::story::{GenreSetting, StoryConfig, StorySpeech};
use serde_json::json;
use std::collections::HashSet;

fn story(setting: &str, speech: Option<&str>) -> StoryConfig {
    let mut genre = json!({ "setting": setting, "names": "han" });
    if let Some(speech) = speech {
        genre["speech"] = json!(speech);
    }
    StoryConfig::normalize(&json!({ "name": "Truyện thử", "genre": genre }))
}

#[test]
fn hon_hop_mac_dinh_theo_canh_ghi_ta_thi_giu_luat_cu() {
    // Chưa chọn = theo cảnh, không ghi field (story.json cũ giữ nguyên dạng); giá trị lạ coi như chưa chọn.
    let plain = story("mixed", None);
    assert!(plain.genre.scene_speech());
    assert!(serde_json::to_value(plain.genre).unwrap().get("speech").is_none());
    assert_eq!(story("mixed", Some("lạ")).genre.speech, None);
    assert!(story("mixed", Some("lạ")).genre.scene_speech());
    assert!(story("mixed", Some("scene")).genre.scene_speech());

    let ta = story("mixed", Some("ta"));
    assert_eq!(ta.genre.speech, Some(StorySpeech::Ta));
    assert!(!ta.genre.scene_speech());
    assert_eq!(serde_json::to_value(ta.genre).unwrap()["speech"], json!("ta"));

    // Bối cảnh khác hỗn hợp: không có tác dụng.
    assert!(!story("modern", Some("scene")).genre.scene_speech());
    assert!(!story("ancient", Some("scene")).genre.scene_speech());
}

fn prompt_of(story: &StoryConfig) -> String {
    build_chapter_prompt(&TranslationGlossary::new(), story, &Cast::default(), "0001", "她说：“我先走了。”")
}

#[test]
fn prompt_hon_hop_theo_canh_cho_tu_xung_hien_dai_theo_quan_he() {
    common::isolate_base();
    for names in ["han", "foreign", "mixed"] {
        let mut scene = story("mixed", None);
        scene.genre = StoryConfig::normalize(&json!({ "genre": { "setting": "mixed", "names": names } })).genre;
        let mut ta = scene.clone();
        ta.genre.speech = Some(StorySpeech::Ta);
        let (default, scene) = (prompt_of(&ta), prompt_of(&scene));

        assert!(default.contains("Riêng tự xưng thì cảnh nào cũng vậy"), "{names}");
        assert!(default.contains("cảnh hiện đại cũng vậy"), "{names}");
        assert!(!scene.contains("Riêng tự xưng thì cảnh nào cũng vậy"), "{names}");
        assert!(!scene.contains("cảnh hiện đại cũng vậy"), "{names}");
        assert!(!scene.contains("không còn `tôi`/`mình` tự xưng trong thoại ở bất kỳ cảnh nào"), "{names}");
        assert!(!scene.contains("tự xưng `ta` ở mọi cảnh"), "{names}");
        assert!(scene.contains("Tự xưng cũng theo cảnh"), "{names}");
        assert!(scene.contains("| 我          | **ta** (lời kể ngôi một); trong thoại theo quan hệ (tôi, anh, em, tớ, tao)"), "{names}");
        assert!(scene.contains("| 我们        | **chúng tôi** / **chúng ta** / **bọn tôi** | bọn ta |"), "{names}");
        // Bảng cổ đại không đổi.
        assert!(scene.contains("| 我          | **ta**                           | tôi, mình      |"), "{names}");
    }
    // Bối cảnh khác hỗn hợp: speech không đổi prompt.
    let modern = story("modern", None);
    let mut modern_scene = modern.clone();
    modern_scene.genre.speech = Some(StorySpeech::Scene);
    assert_eq!(prompt_of(&modern), prompt_of(&modern_scene));
}

#[test]
fn check_hon_hop_theo_canh_khong_bat_toi_trong_thoai() {
    common::isolate_base();
    let line = "“Tôi tới trước!” Trương Oánh Oánh nói.";
    let flagged = |violations: Vec<qt_ai_core::check::Violation>| violations.iter().any(|v| v.message.contains("không `tôi`"));
    assert!(flagged(check_violations(line, &[], GenreSetting::Mixed)));
    assert!(flagged(check_violations(line, &[], &story("mixed", Some("ta")).genre)));
    assert!(!flagged(check_violations(line, &[], &story("mixed", None).genre)));
}

fn pair(source: &str, target: &str) -> ExtractedPair {
    ExtractedPair { source: source.into(), target: target.into(), category: "addressing".into() }
}

#[test]
fn cast_hon_hop_theo_canh_hoc_cap_toi_va_khong_dua_ra_xet_lai() {
    let names: HashSet<String> = ["毕夏", "张莹莹"].iter().map(|s| s.to_string()).collect();
    let pairs = vec![pair("张莹莹→毕夏", "tôi–chị")];
    let cast = Cast::default();
    assert!(filter_new_pairs(pairs.clone(), &names, &cast, GenreSetting::Mixed).is_empty());
    assert!(filter_new_pairs(pairs.clone(), &names, &cast, &story("mixed", Some("ta")).genre).is_empty());
    assert_eq!(filter_new_pairs(pairs, &names, &cast, &story("mixed", None).genre).len(), 1);

    let current: qt_ai_core::story::StringMap =
        [("张莹莹→毕夏".to_string(), "tôi–chị".to_string())].into_iter().collect();
    assert_eq!(legacy_self_pairs(&current, &cast, GenreSetting::Mixed, &[]).len(), 1);
    assert_eq!(legacy_self_pairs(&current, &cast, &story("mixed", Some("ta")).genre, &[]).len(), 1);
    assert!(legacy_self_pairs(&current, &cast, &story("mixed", None).genre, &[]).is_empty());
}

#[test]
fn luat_xung_ho_hon_hop_theo_canh_doc_thoai_hien_dai_xung_minh() {
    let default = addressing_rules_section(GenreSetting::Mixed);
    let ta = addressing_rules_section(&story("mixed", Some("ta")).genre);
    let scene = addressing_rules_section(&story("mixed", None).genre);
    assert!(default.contains("mặc định `ta`;") && ta.contains("mặc định `ta`;"));
    assert!(scene.contains("`ta` ở cảnh cổ đại, `mình` ở cảnh hiện đại"), "{scene}");
}
