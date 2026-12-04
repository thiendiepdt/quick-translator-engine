//! Tiêu đề chương lặp: chốt lúc accept, khảo sát + chuẩn hoá truyện đã dịch.
mod common;

use std::collections::HashMap;
use qt_ai_core::commands::accept::run_accept;
use qt_ai_core::commands::init::run_init;
use qt_ai_core::commands::next::run_next;
use qt_ai_core::commands::reset::run_reset;
use qt_ai_core::story_fs::{load_state, story_paths, work_file, StoryPaths, WorkKind};
use qt_ai_core::titles::{apply_titles, load_titles, survey_titles, tidy_chapter_title};
use std::fs;
use std::path::Path;

const RAW: [(&str, &str); 6] = [
    ("0001", "第1章 长风原之战（一）"),
    ("0002", "第2章 长风原之战（二）"),
    ("0003", "第3章 长风原之战（完）"),
    ("0004", "第4章 夜雨"),
    ("0005", "第5章 清宫炮灰小宫女1"),
    ("0006", "第6章 清宫炮灰小宫女2"),
];

fn story() -> tempfile::TempDir {
    common::isolate_base();
    let dir = tempfile::Builder::new().prefix("qt-ai-titles-").tempdir().unwrap();
    fs::create_dir_all(dir.path().join("raw")).unwrap();
    for (id, title) in RAW {
        fs::write(dir.path().join("raw").join(format!("{id}.txt")), format!("{title}\n\n她抬起头。\n")).unwrap();
    }
    run_init(dir.path(), "qt-ai").unwrap();
    dir
}

/// Phát chương kế, ghi nháp có dòng tiêu đề `title`, chốt (force: test không quan tâm rule kiểm tra).
fn translate(root: &Path, expect_id: &str, title: &str) {
    let next = run_next(root).unwrap();
    assert_eq!(next.chapter_id, expect_id);
    let paths = story_paths(root);
    fs::write(work_file(&paths, expect_id, WorkKind::Draft), format!("[[1]] {title}\n\n[[2]] Nàng ngẩng đầu.\n")).unwrap();
    run_accept(root, expect_id, true).unwrap();
}

fn title_of(paths: &StoryPaths, id: &str) -> String {
    let text = fs::read_to_string(paths.out_dir.join(format!("{id}.txt"))).unwrap();
    assert!(text.ends_with("\n\nNàng ngẩng đầu.\n"), "thân bài giữ nguyên: {text:?}");
    text.lines().next().unwrap().to_string()
}

#[test]
fn accept_chot_ten_lan_dau_va_ep_cac_chuong_cung_ten() {
    let dir = story();
    let root = dir.path();
    let paths = story_paths(root);
    translate(root, "0001", "Chương 1: Trận chiến Trường Phong Nguyên (Một)");
    translate(root, "0002", "Chương 2: Đại chiến đồng Trường Phong (hai)");
    translate(root, "0003", "Chương 3: Trận Trường Phong Nguyên (kết)");
    translate(root, "0004", "Chương 4: Mưa đêm");
    translate(root, "0005", "Chương 5: Tiểu cung nữ pháo hôi Thanh cung 1");
    translate(root, "0006", "Chương 6: Cung nữ nhỏ bia đỡ đạn cung nhà Thanh 2");

    assert_eq!(title_of(&paths, "0001"), "Chương 1: Trận chiến Trường Phong Nguyên (1)");
    assert_eq!(title_of(&paths, "0002"), "Chương 2: Trận chiến Trường Phong Nguyên (2)");
    assert_eq!(title_of(&paths, "0003"), "Chương 3: Trận chiến Trường Phong Nguyên (hết)");
    assert_eq!(title_of(&paths, "0004"), "Chương 4: Mưa đêm");
    assert_eq!(title_of(&paths, "0005"), "Chương 5: Tiểu cung nữ pháo hôi Thanh cung 1");
    assert_eq!(title_of(&paths, "0006"), "Chương 6: Tiểu cung nữ pháo hôi Thanh cung 2");

    let book = load_titles(&paths);
    assert_eq!(
        book.titles.iter().map(|(source, target)| (source.as_str(), target.as_str())).collect::<Vec<_>>(),
        vec![("长风原之战", "Trận chiến Trường Phong Nguyên"), ("夜雨", "Mưa đêm"), ("清宫炮灰小宫女", "Tiểu cung nữ pháo hôi Thanh cung")]
    );
    assert!(!root.join("titles.json.tmp").exists());

    // Reset truyện: sổ tiêu đề của lần dịch cũ cất sang .bak.
    run_reset(root, "qt-ai").unwrap();
    assert!(!paths.titles_json.exists() && root.join("titles.json.bak").exists());
}

#[test]
fn tieu_de_mot_dinh_dang_va_bo_loi_xin_phieu() {
    assert_eq!(tidy_chapter_title("Chương 146 Hoàn thành nhiệm vụ"), "Chương 146: Hoàn thành nhiệm vụ");
    assert_eq!(tidy_chapter_title("Chương 12. Mưa đêm"), "Chương 12: Mưa đêm");
    assert_eq!(tidy_chapter_title("Chương 12 - Mưa đêm"), "Chương 12: Mưa đêm");
    assert_eq!(tidy_chapter_title("Chương 467-468：Hợp chương"), "Chương 467-468: Hợp chương");
    assert_eq!(tidy_chapter_title("Chương 99: Tên xấu xa! (Cầu xin đặt mua!!)"), "Chương 99: Tên xấu xa!");
    assert_eq!(
        tidy_chapter_title("Chương 70: Quầy hàng quỷ【Thêm chương cho “Đạo hàm bậc một”】(cầu nguyệt phiếu!)"),
        "Chương 70: Quầy hàng quỷ"
    );
    assert_eq!(tidy_chapter_title("Chương 5: (Thêm chương)"), "Chương 5");
    // Đã đúng, không có tên, ngoặc là một phần tên, không phải tiêu đề → giữ nguyên.
    for line in ["Chương 4: Mưa đêm", "Chương 7", "Chương 8: Ngoại truyện (1)", "Chương 12.5 Lỡ hẹn", "Xin nghỉ một ngày nha..."] {
        assert_eq!(tidy_chapter_title(line), line);
    }
}

#[test]
fn accept_sua_dinh_dang_tieu_de_truoc_khi_ghi_so() {
    let dir = story();
    let root = dir.path();
    let paths = story_paths(root);
    translate(root, "0001", "Chương 1 Trận chiến Trường Phong Nguyên (Một) (Cầu phiếu tháng!)");
    assert_eq!(title_of(&paths, "0001"), "Chương 1: Trận chiến Trường Phong Nguyên (1)");
    assert_eq!(load_titles(&paths).titles["长风原之战"], "Trận chiến Trường Phong Nguyên");
}

#[test]
fn khao_sat_va_chuan_hoa_truyen_da_dich_theo_da_so_hoac_ban_nguoi_dung_chot() {
    let dir = story();
    let root = dir.path();
    let paths = story_paths(root);
    translate(root, "0001", "Chương 1: Trận chiến Trường Phong Nguyên (1)");
    translate(root, "0002", "Chương 2: Trận chiến Trường Phong Nguyên (2)");
    translate(root, "0003", "Chương 3: Trận chiến Trường Phong Nguyên (hết)");
    translate(root, "0004", "Chương 4: Mưa đêm");
    translate(root, "0005", "Chương 5: Tiểu cung nữ pháo hôi Thanh cung 1");
    // Giả truyện dịch từ trước khi có sổ: bỏ sổ, viết lại vài dòng tiêu đề cho lệch nhau. 0006 chưa dịch.
    fs::remove_file(&paths.titles_json).unwrap();
    let rewrite = |id: &str, title: &str| {
        fs::write(paths.out_dir.join(format!("{id}.txt")), format!("{title}\n\nNàng ngẩng đầu.\n")).unwrap();
    };
    rewrite("0002", "Chương 2: Trận chiến Trường Phong Nguyên (hai)");
    rewrite("0003", "Chương 3: Đại chiến đồng Trường Phong (kết)");

    let state = load_state(&paths).unwrap();
    let (survey, fixes) = survey_titles(&paths, &state, &load_titles(&paths)).unwrap();
    // "夜雨" chỉ có một chương nên không thành nhóm.
    assert_eq!(survey.groups.iter().map(|g| g.source.as_str()).collect::<Vec<_>>(), vec!["长风原之战", "清宫炮灰小宫女"]);
    let battle = &survey.groups[0];
    assert_eq!((battle.chapters, battle.translated, battle.pending, battle.settled), (3, 3, 2, false));
    assert_eq!(battle.target, "Trận chiến Trường Phong Nguyên");
    assert_eq!(
        battle.variants.iter().map(|v| (v.text.as_str(), v.count)).collect::<Vec<_>>(),
        vec![("Trận chiến Trường Phong Nguyên", 2), ("Đại chiến đồng Trường Phong", 1)]
    );
    let maid = &survey.groups[1];
    assert_eq!((maid.chapters, maid.translated, maid.pending), (2, 1, 0));
    assert_eq!(fixes.iter().map(|f| f.chapter_id.as_str()).collect::<Vec<_>>(), vec!["0002", "0003"]);
    assert_eq!(title_of(&paths, "0003"), "Chương 3: Đại chiến đồng Trường Phong (kết)", "khảo sát không ghi gì");

    // Áp dụng không kèm bản chốt nào: theo đa số, đuôi về đúng luật.
    assert_eq!(apply_titles(&paths, &state, &HashMap::new()).unwrap(), 2);
    assert_eq!(title_of(&paths, "0002"), "Chương 2: Trận chiến Trường Phong Nguyên (2)");
    assert_eq!(title_of(&paths, "0003"), "Chương 3: Trận chiến Trường Phong Nguyên (hết)");
    assert_eq!(load_titles(&paths).titles["长风原之战"], "Trận chiến Trường Phong Nguyên");
    let (after, none) = survey_titles(&paths, &state, &load_titles(&paths)).unwrap();
    assert!(none.is_empty() && after.groups[0].settled && after.groups[0].variants.len() == 1);

    // Người dùng chốt bản khác (kể cả cho tên chưa dịch xong): mọi chương đã dịch đổi theo, chương sau dùng luôn.
    let mut targets = HashMap::new();
    targets.insert("长风原之战".to_string(), " Trận Trường Phong Nguyên ".to_string());
    targets.insert("清宫炮灰小宫女".to_string(), "Cung nữ pháo hôi Thanh cung".to_string());
    targets.insert("夜雨".to_string(), "  ".to_string());
    assert_eq!(apply_titles(&paths, &state, &targets).unwrap(), 4);
    assert_eq!(title_of(&paths, "0001"), "Chương 1: Trận Trường Phong Nguyên (1)");
    assert_eq!(title_of(&paths, "0003"), "Chương 3: Trận Trường Phong Nguyên (hết)");
    assert_eq!(title_of(&paths, "0005"), "Chương 5: Cung nữ pháo hôi Thanh cung 1");
    assert_eq!(title_of(&paths, "0004"), "Chương 4: Mưa đêm");
    translate(root, "0006", "Chương 6: Tiểu cung nữ pháo hôi Thanh cung 2");
    assert_eq!(title_of(&paths, "0006"), "Chương 6: Cung nữ pháo hôi Thanh cung 2");
}

#[test]
fn tieu_de_so_kem_nga_va_loi_xin_phieu() {
    assert_eq!(tidy_chapter_title("42~ Mở lòng"), "Chương 42: Mở lòng");
    assert_eq!(tidy_chapter_title("Chương 27: Trận đầu (Thứ Hai cầu phiếu)"), "Chương 27: Trận đầu");
    assert_eq!(tidy_chapter_title("Chương 5: Gặp lại (5200 chữ)"), "Chương 5: Gặp lại");
}

// ---- Số khoanh tròn và loạt tiêu đề có số giữa tên (vo-han-ta-van-con-song-duoc) ----

#[test]
fn so_khoanh_tron_trong_tieu_de_doi_ra_so_thuong() {
    // Raw `番外——毕尚特殊cg①①` (tác giả ghép hai số ① thành 11): model chép nguyên ký tự.
    assert_eq!(
        tidy_chapter_title("Chương 497: Ngoại truyện — CG đặc biệt của Tất Thượng ①①"),
        "Chương 497: Ngoại truyện — CG đặc biệt của Tất Thượng 11"
    );
    assert_eq!(tidy_chapter_title("Chương 496: Ngoại truyện ⑩"), "Chương 496: Ngoại truyện 10");
    assert_eq!(tidy_chapter_title("Chương 487: Ngoại truyện — CG ①"), "Chương 487: Ngoại truyện — CG 1");
    // Số khoanh dính chữ phía trước thì cách ra một dấu cách.
    assert_eq!(tidy_chapter_title("Chương 12: Phần②"), "Chương 12: Phần 2");
}

#[test]
fn goi_y_loat_tieu_de_khac_moi_phan_so() {
    use qt_ai_core::titles::{series_hint, TitleBook};
    let mut book = TitleBook::default();
    book.titles.insert("沧澜爽一把".into(), "Quậy một phen sướng tay ở Thương Lan".into());
    book.titles.insert("沧澜爽五把".into(), "Quậy năm phen sướng tay ở Thương Lan".into());
    book.titles.insert("夜雨".into(), "Mưa đêm".into());

    // Lấy tiêu đề gần nhất cùng khuôn.
    let hint = series_hint(&book, "481 沧澜爽六把").expect("cùng loạt");
    assert!(hint.contains("沧澜爽五把") && hint.contains("Quậy năm phen sướng tay ở Thương Lan"), "{hint}");
    assert!(!hint.contains("沧澜爽一把"), "{hint}");

    // Số khoanh tròn, số Ả Rập cũng là phần số.
    book.titles.insert("番外——毕尚特殊cg⑩".into(), "Ngoại truyện — CG đặc biệt của Tất Thượng 10".into());
    assert!(series_hint(&book, "497 番外——毕尚特殊cg①①").is_some_and(|hint| hint.contains("cg⑩")));
    assert!(series_hint(&book, "第3章 三月计划").is_none());

    // Không cùng khuôn, tên đã có trong sổ (đã có cách ép riêng), hay không có số → không gợi ý.
    assert!(series_hint(&book, "482 夜雨").is_none());
    assert!(series_hint(&book, "480 沧澜爽五把").is_none());
    assert!(series_hint(&book, "483 夜风").is_none());
    // Khuôn còn quá ít chữ ngoài phần số thì không tính là loạt.
    book.titles.insert("第一".into(), "Thứ nhất".into());
    assert!(series_hint(&book, "484 第二").is_none());
}

#[test]
fn prompt_chuong_ke_co_goi_y_loat_tieu_de() {
    common::isolate_base();
    let dir = tempfile::Builder::new().prefix("qt-ai-titles-series-").tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("raw")).unwrap();
    for (id, title) in [("0001", "476 沧澜爽一把"), ("0002", "477 沧澜爽两把")] {
        fs::write(root.join("raw").join(format!("{id}.txt")), format!("{title}\n\n她抬起头。\n")).unwrap();
    }
    run_init(root, "qt-ai").unwrap();
    translate(root, "0001", "Chương 476: Quậy một phen sướng tay ở Thương Lan");

    let next = run_next(root).unwrap();
    assert_eq!(next.chapter_id, "0002");
    let prompt = fs::read_to_string(&next.prompt_path).unwrap();
    let hint = prompt.find("\n# Tiêu đề chương\n").expect("có gợi ý loạt tiêu đề");
    assert!(prompt[hint..].contains("Quậy một phen sướng tay ở Thương Lan"));
    // Nằm trong phần system, trước lời dặn dịch cuối và trước raw.
    assert!(hint < prompt.find(qt_ai_core::prompt::prompt_suffix()).unwrap());
}

// ---- Txt Tấn Giang: tiêu đề `[N]tên:câu dẫn`, không có 第N章 (thoi-mo-toi-tay-chau) ----

#[test]
fn tieu_de_tan_giang_ngoac_vuong_ve_chuong_n() {
    // Model lúc viết "Chương 21:", lúc giữ "[21]" của raw; số trong ngoặc lúc là chữ.
    assert_eq!(
        tidy_chapter_title("[21] Phệ Nhân trạch (mười bảy): “Bọn ta đã đính hôn.”"),
        "Chương 21: Phệ Nhân trạch (17): “Bọn ta đã đính hôn.”"
    );
    assert_eq!(tidy_chapter_title("[3]Trùng phùng: Từ nay"), "Chương 3: Trùng phùng: Từ nay");
    assert_eq!(tidy_chapter_title("【12】 Mưa đêm"), "Chương 12: Mưa đêm");
    assert_eq!(tidy_chapter_title("Chương 5: Phệ Nhân trạch (hai mươi mốt): x"), "Chương 5: Phệ Nhân trạch (21): x");
    assert_eq!(tidy_chapter_title("Chương 6: Phệ Nhân trạch (Hai mươi lăm)"), "Chương 6: Phệ Nhân trạch (25)");
    assert_eq!(tidy_chapter_title("Chương 7: Tâm sự (ba mươi tư)"), "Chương 7: Tâm sự (34)");
    assert_eq!(tidy_chapter_title("Chương 8: Tâm sự (mười)"), "Chương 8: Tâm sự (10)");
    // Ngoặc không phải số giữ nguyên; số đã là chữ số giữ nguyên.
    assert_eq!(tidy_chapter_title("Chương 9: Trận chiến (thượng)"), "Chương 9: Trận chiến (thượng)");
    assert_eq!(tidy_chapter_title("Chương 10: Một ngày (mười hai con giáp)"), "Chương 10: Một ngày (mười hai con giáp)");
    // Thân bài mở đầu bằng [n] mà không phải tiêu đề chương thì không đụng (chỉ đổi khi là dòng tiêu đề kiểu [n]).
    assert_eq!(tidy_chapter_title("[Bình luận] Hay quá"), "[Bình luận] Hay quá");
}

#[test]
fn raw_tan_giang_ngoac_vuong_la_danh_so_chuong() {
    use qt_ai_core::titles::parse_source_title;
    let parsed = parse_source_title("[21]噬人宅（十七）:海潮没想到他胳膊肘朝外拐").expect("là tiêu đề");
    assert_eq!(parsed.number, Some(21));
    assert_eq!(parse_source_title("【5】 夜雨").expect("là tiêu đề").number, Some(5));
}

#[test]
fn khoang_so_trong_tieu_de_khong_phai_duoi_so_phan() {
    // Homelander ch41 "2005-2013": "-2013" bị coi là đuôi phần, khoá "2005", bản dịch thành "2005 2013".
    use qt_ai_core::titles::{parse_source_title, Tail};
    let range = parse_source_title("第41章 2005-2013").expect("là tiêu đề");
    assert_eq!((range.name.as_str(), range.tail), ("2005-2013", Tail::None));
    let dates = parse_source_title("第42章 1998.7.12").expect("là tiêu đề");
    assert_eq!((dates.name.as_str(), dates.tail), ("1998.7.12", Tail::None));
    // Đuôi phần thật vẫn tách.
    let part = parse_source_title("第43章 血战-2").expect("là tiêu đề");
    assert_eq!((part.name.as_str(), part.tail), ("血战", Tail::Number { n: 2, bracket: false }));
}

/// Sổ tiêu đề với các mục `tên gốc → tên đã dịch`, cho các test gợi ý tiêu đề.
fn book_story(entries: &[(&str, &str)]) -> (tempfile::TempDir, StoryPaths) {
    common::isolate_base();
    let dir = tempfile::Builder::new().prefix("qt-ai-titles-hint-").tempdir().unwrap();
    let titles: serde_json::Map<String, serde_json::Value> =
        entries.iter().map(|(k, v)| (k.to_string(), serde_json::Value::String(v.to_string()))).collect();
    fs::write(dir.path().join("titles.json"), serde_json::json!({"version": 1, "titles": titles}).to_string()).unwrap();
    let paths = story_paths(dir.path());
    (dir, paths)
}

/// Hậu tố trong ngoặc lặp nhiều chương (`（大学if线）`, `（甜蜜日常）`) nằm trong tên nên sổ không chốt được: mỗi lượt
/// agy dịch lại một kiểu (Bạn Học Số Bảy 2026-12-03: 5 kiểu, đổi đúng ranh giới lượt 4 chương). Gợi ý kiểu đa số.
#[test]
fn hau_to_lap_trong_ngoac_goi_y_cach_da_dich_o_chuong_truoc() {
    let (_dir, paths) = book_story(&[
        ("第八十一章:你躲什么（大学if线）", "Cậu trốn gì thế (Tuyến IF đại học)"),
        ("第八十二章:怎么才能和你熟一点？（大学if线）", "Làm sao để thân với cậu hơn một chút? (tuyến if đại học)"),
        ("第八十三章:见面吧，就现在（大学if线）", "Gặp mặt đi, ngay bây giờ (tuyến if đại học)"),
        ("第七十三章:喜欢凶的？（甜蜜日常）", "Thích kiểu dữ dằn à? (đời thường ngọt ngào)"),
    ]);
    let hint = qt_ai_core::titles::title_hint_for(&paths, "[84]第八十四章:我们有约了（大学if线）\n\n他笑了。");
    assert!(hint.contains("（大学if线）") && hint.contains("`(tuyến if đại học)`"), "{hint}");
    assert!(!hint.contains("Tuyến IF"), "lấy kiểu đa số: {hint}");
    // Không có hậu tố, hoặc hậu tố chưa chương nào dịch → không gợi ý.
    assert_eq!(qt_ai_core::titles::title_hint_for(&paths, "[85]第八十五章:想和你多待一会\n\n他笑了。"), "");
    assert_eq!(qt_ai_core::titles::title_hint_for(&paths, "[86]第八十六章:牵手手（番外）\n\n他笑了。"), "");
}

#[test]
fn hau_to_ma_cac_chuong_truoc_da_bo_thi_dan_bo_luon() {
    // （已修） là ghi chú sửa bài của tác giả: các chương trước đã bỏ khỏi tên dịch.
    let (_dir, paths) = book_story(&[
        ("第一章:你好，陈西繁（已修）", "Chào cậu, Trần Tây Phồn"),
        ("第二章:找到你了，七号同学（已修）", "Tìm thấy cậu rồi, bạn học số bảy"),
    ]);
    let hint = qt_ai_core::titles::title_hint_for(&paths, "[3]第三章:喜欢上某个人（已修）\n\n她笑了。");
    assert!(hint.contains("（已修）") && hint.contains("bỏ"), "{hint}");
}

#[test]
fn tidy_bo_ghi_chu_sua_bai_cua_tac_gia_o_cuoi_tieu_de() {
    assert_eq!(tidy_chapter_title("Chương 70: Tôi kết hôn rồi (sửa nhẹ đoạn kết)"), "Chương 70: Tôi kết hôn rồi");
    assert_eq!(tidy_chapter_title("Chương 7: Vẻ gợi cảm vừa vặn (bắt sâu)"), "Chương 7: Vẻ gợi cảm vừa vặn");
    assert_eq!(tidy_chapter_title("Chương 32: Ngã vào lòng hắn (Sửa lớn, mời đọc lại)"), "Chương 32: Ngã vào lòng hắn");
    assert_eq!(tidy_chapter_title("Chương 1: Chào cậu (đã sửa)"), "Chương 1: Chào cậu");
    // Ngoặc là một phần tên thì giữ.
    assert_eq!(tidy_chapter_title("Chương 9: Sửa xe (phần 1)"), "Chương 9: Sửa xe (phần 1)");
    assert_eq!(tidy_chapter_title("Chương 80: Khai giảng (tuyến if đại học)"), "Chương 80: Khai giảng (tuyến if đại học)");
}
