//! Lời tác giả trong raw không phải nội dung truyện: dịch ra rồi lọt vào bản phát hành (review 9 truyện 2026-12-04:
//! Già Thiên 40 chương có khối xin phiếu / quảng cáo, Thiên Ma 9 chương toàn lời tác giả + "(Hết chương)" mọi chương,
//! Thiên Long 2 file thông báo). Nhận diện chặt để không ăn nhầm truyện: 第12章 请假 trong truyện học đường, tính năng
//! "打赏" trong truyện livestream là nội dung thật.

use qt_ai_core::author_notes::{detect, RawNotes};

fn paras(text: &str) -> Vec<String> {
    text.split("\n\n").map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect()
}

#[test]
fn chuong_toan_loi_tac_gia() {
    let notice = paras("第91章 上架感言：\n\n这本书也写了一个多月，明日总算要上架了。\n\n感谢很多书友在看书的过程中给出的建议。\n\n在此求一波首订！\n\n由于本人是兼职，每日四千其实不少。");
    assert!(matches!(detect(&notice), RawNotes::WholeChapter(_)));
    let leave = paras("请假\n\n今天家里有事，断更一天，明天加更补上，书友们见谅。");
    assert!(matches!(detect(&leave), RawNotes::WholeChapter(_)));
    // Tiêu đề không có dấu hiệu nhưng cả chương là tác giả nói với độc giả.
    let rant = paras("被女朋友踹了\n\n各位书友，今天心情不好，只更一章。\n\n明天恢复更新，求月票求推荐票。");
    assert!(matches!(detect(&rant), RawNotes::WholeChapter(_)));
}

#[test]
fn tieu_de_giong_loi_tac_gia_ma_la_truyen_thi_giu() {
    let school = paras("第12章 请假\n\n周牧向老师请假，说家里有事。\n\n老师点了点头，让他早点回来。\n\n他背起书包走出了教室。");
    assert_eq!(detect(&school), RawNotes::Clean);
    let system = paras("第5章 系统通知\n\n【叮！恭喜宿主获得新手大礼包。】\n\n周牧愣了一下。");
    assert_eq!(detect(&system), RawNotes::Clean);
}

#[test]
fn khoi_loi_tac_gia_cuoi_chuong() {
    let chapter = paras("第10章 出关\n\n叶凡缓缓睁开双眼。\n\n他一步踏出，天地变色。\n\n（本章完）\n\nPS：爆更两章！求推荐票！\n\n感谢书友“青山”的打赏！");
    assert_eq!(detect(&chapter), RawNotes::Trailing(3));
    // Chỉ dấu kết chương.
    let end = paras("第2章 风雨\n\n雨下了一夜。\n\n（本章完）");
    assert_eq!(detect(&end), RawNotes::Trailing(2));
}

#[test]
fn truyen_co_tinh_nang_tang_thuong_khong_bi_cat() {
    // Đấu La phát triển app: 打赏 / 月票 là tính năng trong truyện, không phải tác giả xin phiếu.
    let story = paras("第67章 打赏\n\n唐三打开直播间，屏幕上弹出一条打赏消息。\n\n【斗罗荣耀：宁荣荣打赏了一万金魂币。】\n\n弹幕刷得飞快，月票榜也跟着变了。");
    assert_eq!(detect(&story), RawNotes::Clean);
}

#[test]
fn khoi_tac_gia_noi_chuyen_khong_co_chu_cau_phieu() {
    // Già Thiên: khối cuối chương không có 求…票 nhưng rõ là tác giả nói với độc giả (养书, 催更, 追读, 评论区, 本书首发…).
    let tryout = paras("第10章 九秘\n\n帝尊目光深邃，看得更远。\n\n爆更两章！\n\n本书处于试水阶段！\n\n试水阶段决定本书命运啊！\n\n希望大家不要养书，多多追读！当然有推荐票更好了！");
    assert_eq!(detect(&tryout), RawNotes::Trailing(2));
    let comments = paras("第14章 尸身\n\n“虚空大帝，这便是那位圣体的尸身。”\n\n大家一定要每天都接着看啊！不要养书！\n\n欢迎大家积极评论！有什么建议的，我会参考的！\n\n每天看就行，或者点一下催更！在评论区评论也行！");
    assert_eq!(detect(&comments), RawNotes::Trailing(2));
    let tomorrow = paras("第87章 岳父\n\n但看天幕中自己女儿似乎对叶凡不讨厌，那就好办了。\n\n明天更新，叶凡修罗场！");
    assert_eq!(detect(&tomorrow), RawNotes::Trailing(2));
    let platform = paras("第253章 母界\n\n“是啊！母界有救了啊！”\n\n关于多更：大佬们，本书首发在Q阅，多更是会影响本书读完率的。\n\n现在的完读率都只有百分之十一了！");
    assert_eq!(detect(&platform), RawNotes::Trailing(2));
}

#[test]
fn cau_ket_chuong_cua_truyen_khong_bi_cat() {
    // Lời thoại / lời kể cuối chương trùng chữ với lời tác giả vẫn là truyện.
    let contract = paras("第30章 合同\n\n经纪人把合同推了过来。\n\n“签约吧，明天就上架你的新专辑。”");
    assert_eq!(detect(&contract), RawNotes::Clean);
    let book = paras("第8章 古籍\n\n他翻开古籍。\n\n本书记载，上古有九秘，得之可证大帝。");
    assert_eq!(detect(&book), RawNotes::Clean);
    // Câu truyện ngay trước khối lời tác giả không bị kéo theo.
    let before = paras("第9章 杀阵\n\n杀阵亮起。\n\n“大家小心！”\n\n求追读，求推荐票！");
    assert_eq!(detect(&before), RawNotes::Trailing(3));
}

#[test]
fn chuong_xin_nghi_mot_doan_va_tu_thuong_trung_chu() {
    let leave = paras("第47章 请假\n\n小伙伴们，今天真的很抱歉啦，我现在要出发去机场接人，回来码字的话可能会到凌晨了。\n\n(本章完)");
    assert!(matches!(detect(&leave), RawNotes::WholeChapter(_)));
    // 新书包 (cặp sách mới) không phải "sách mới" của tác giả.
    let bag = paras("第828章 书包\n\n她把钱塞给弟弟。\n\n她说明天去买个新书包，那书包背了两年了。");
    assert_eq!(detect(&bag), RawNotes::Clean);
}
