//! Tên glossary lệch hoa/thường giữa câu (review 9 truyện 2026-12-04: Tokyo "judo" ×20 cạnh "Judo", Quyền Thần
//! "Cấm vệ quân" / "cấm vệ quân", Thiên Long "Ba Tư không"): glossary là chuẩn, accept tự sửa như tên lệch dấu.

use qt_ai_core::check::fix_glossary_case;
use qt_ai_core::story::Glossary;

fn glossary(entries: &[(&str, &str, &str)]) -> Glossary {
    let mut glossary = Glossary::new();
    for (group, source, target) in entries {
        glossary.entry(group.to_string()).or_default().insert(source.to_string(), target.to_string());
    }
    glossary
}

fn run(raw: &[&str], out: &[&str], glossary: &Glossary) -> (Vec<String>, Vec<String>) {
    let raw: Vec<String> = raw.iter().map(|s| s.to_string()).collect();
    let mut out: Vec<Option<String>> = out.iter().map(|s| Some(s.to_string())).collect();
    let notes = fix_glossary_case(&raw, &mut out, glossary);
    (out.into_iter().flatten().collect(), notes)
}

#[test]
fn sua_hoa_thuong_giua_cau_theo_glossary_giu_dau_cau() {
    let g = glossary(&[("common", "禁卫军", "cấm vệ quân"), ("names", "巴司空", "Ba Tư Không"), ("names", "钟灵", "Chung Linh")]);
    let (out, notes) = run(
        &["禁卫军来了，禁卫军很多。", "巴司空笑了。", "禁卫军到了。", "他看着钟灵。"],
        &["Cấm vệ quân tới rồi, Cấm vệ quân rất đông.", "Lúc ấy Ba Tư không cười.", "cấm vệ quân đã tới.", "Hắn nhìn chung linh."],
        &g,
    );
    assert_eq!(
        out,
        vec!["Cấm vệ quân tới rồi, cấm vệ quân rất đông.", "Lúc ấy Ba Tư Không cười.", "Cấm vệ quân đã tới.", "Hắn nhìn Chung Linh."]
    );
    assert_eq!(notes, vec!["Cấm vệ quân → cấm vệ quân", "Ba Tư không → Ba Tư Không", "cấm vệ quân → Cấm vệ quân", "chung linh → Chung Linh"]);
}

#[test]
fn muc_khong_phai_ten_nguoi_thi_khong_tu_viet_hoa() {
    // 恶贯满盈 là biệt hiệu "Ác Quán Mãn Doanh" của Đoàn Diên Khánh nhưng cũng là thành ngữ thường (恶贯满盈的段正鸿):
    // chữ thường có thể đúng. Chỉ tên người (names) mới chắc chắn phải viết hoa.
    let g = glossary(&[("common", "恶贯满盈", "Ác Quán Mãn Doanh"), ("common", "柔道", "Judo")]);
    let (out, notes) = run(
        &["只为诛杀恶贯满盈的段正鸿！", "他学过柔道。"],
        &["Chỉ để giết kẻ ác quán mãn doanh là Đoàn Chính Hồng!", "Hắn từng học judo."],
        &g,
    );
    assert_eq!(out, vec!["Chỉ để giết kẻ ác quán mãn doanh là Đoàn Chính Hồng!", "Hắn từng học judo."]);
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn khoa_la_tu_thuong_hoac_nhieu_cho_hon_raw_thi_khong_dung() {
    // 不死 là từ thường: "bất tử" viết thường có thể là nghĩa thường (thân thể bất tử), không phải tên.
    let g = glossary(&[("common", "不死", "Bất Tử"), ("common", "柔道", "Judo")]);
    let (out, notes) = run(
        &["不死之身。", "他学过柔道。"],
        &["Thân thể bất tử.", "Hắn học judo, còn em gái học judo nghệ thuật."],
        &g,
    );
    assert_eq!(out, vec!["Thân thể bất tử.", "Hắn học judo, còn em gái học judo nghệ thuật."]);
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn cho_khong_ro_dau_hay_giua_cau_thi_de_nguyen() {
    let g = glossary(&[("common", "柔道", "Judo"), ("common", "禁卫军", "cấm vệ quân")]);
    let (out, notes) = run(
        &["他说：柔道。", "——禁卫军。"],
        &["Hắn nói: judo.", "— Cấm vệ quân."],
        &g,
    );
    assert_eq!(out, vec!["Hắn nói: judo.", "— Cấm vệ quân."]);
    assert!(notes.is_empty(), "{notes:?}");
}
