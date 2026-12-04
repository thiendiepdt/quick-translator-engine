//! Port `checkAiTranslationViolations` của qt-web. Rule là regex JS lưu trong story.json;
//! dịch sang cú pháp fancy-regex trước khi compile.

use crate::paragraphs::split_lines;
use crate::story::{CheckRule, GenreSetting, StoryGenre, StoryPov};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Violation {
    pub line: usize,
    pub message: String,
    pub text: String,
}

/// JS `\b` với ký tự từ chỉ là [A-Za-z0-9_] — viết tường minh bằng lookaround.
const ASCII_WORD_BOUNDARY: &str =
    "(?:(?<![A-Za-z0-9_])(?=[A-Za-z0-9_])|(?<=[A-Za-z0-9_])(?![A-Za-z0-9_]))";

/// Dịch regex JS (source + flags) sang fancy-regex. Chỉ xử các construct web đang dùng.
pub fn js_regex_to_rust(pattern: &str, flags: &str) -> String {
    let mut out = String::new();
    if flags.contains('i') {
        out.push_str("(?i)");
    }
    let mut chars = pattern.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('b') => out.push_str(ASCII_WORD_BOUNDARY),
            Some('d') => out.push_str("[0-9]"),
            Some('w') => out.push_str("[A-Za-z0-9_]"),
            Some('p') => {
                let mut name = String::new();
                if chars.peek() == Some(&'{') {
                    chars.next();
                    for inner in chars.by_ref() {
                        if inner == '}' {
                            break;
                        }
                        name.push(inner);
                    }
                }
                let mapped = match name.as_str() {
                    "Script=Han" | "sc=Han" => "Han",
                    other => other,
                };
                out.push_str(&format!("\\p{{{mapped}}}"));
            }
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

/// Copy nguyên văn `CHECK_RULES` của qt-web (pattern.source, flags, message, bối cảnh) — golden test
/// so với `defaultAiCheckRules(setting)` nên gõ sai một ký tự là đỏ. `None` = trung lập, chạy mọi truyện.
pub const DEFAULT_RULES: &[(&str, &str, &str, Option<&str>)] = &[
    (r"[，。、；：？！]", "", "Dấu câu tiếng Trung còn sót → dùng dấu câu thường", None),
    (r#"(^|[.!?]\s+|[【(])["“']?(?:but|and|the|in|on|at|from|with)\b"#, "i", "Từ nối tiếng Anh lọt vào bản dịch → dịch sang tiếng Việt hoặc chỉ giữ khi có căn cứ", None),
    (r"(?<!\p{L})(?:vợ|chồng)(?!\p{L})", "iu", "Dùng vợ/chồng → thay bằng thê tử/phu quân", Some("ancient")),
    (r"(?<!\p{L})(?:đàn ông|đàn bà|phụ nữ)(?!\p{L})", "iu", "Từ chỉ người đời thường trong bối cảnh cổ → nam nhân/nữ nhân (nam tử/nữ tử)", Some("ancient")),
    (r"(?<!\p{L})(?:cậu|cô) (?:bé|nhóc)(?!\p{L})", "iu", "男孩 / 女孩 / 小姑娘 trong bối cảnh cổ → thằng bé / con bé / tiểu cô nương (raw có 一个: một đứa bé trai / gái), không cậu bé / cô bé", Some("ancient")),
    (r"(?<!\p{L})(?:nam|nữ) hài(?!\p{L})", "iu", "男孩子 / 女孩子 chỉ giới → con trai / con gái; 男孩 / 女孩 → thằng bé / con bé; không nam hài / nữ hài", Some("ancient")),
    (r"\banh ấy\b|\banh ta\b|\bcô ấy\b|\bchị ấy\b|\bcậu ta\b|\bcậu ấy\b", "i", "Đại từ sai → dùng hắn/nàng", Some("ancient")),
    // Vai vế chặt (sư phụ / phụ thân / chủ nhân / lão sư) là lỗi cứng; mày / tao trong thoại cổ đại; 你 phiếm chỉ trong lời kể.
    (r#"[“"](?:Sư phụ|Sư tôn|Phụ thân|Mẫu thân|Chủ nhân|Lão sư)[,!.…][^”"]{0,160}(?<!\p{L})(?:các )?ngươi(?!\p{L})"#, "iu", "Gọi sư phụ / phụ thân / chủ nhân mà xưng ngươi → ngài / người hoặc danh xưng (mục Vai vế trong thoại)", Some("ancient")),
    (r#"[“"](?:Sư phụ|Sư tôn|Phụ thân|Mẫu thân|Chủ nhân|Lão sư)[,!.…][^”"]{0,160}(?<!chúng )(?<!bọn )(?<!người )(?<!\p{L})ta(?!\p{L})"#, "iu", "Gọi sư phụ / phụ thân / chủ nhân mà tự xưng ta → đệ tử / con / nô tỳ / thuộc hạ (mục Vai vế trong thoại)", Some("ancient")),
    (r#"[“"][^”"]*(?<!\p{L})(?<!lông )(?<!mặt )(?<!chân )(?:mày|tao|chúng mày)(?!\p{L})(?! (?:mò|râu|nhã|nhân|khách|đàn|ngộ|loạn|động)(?!\p{L}))"#, "iu", "Cổ đại không xưng mày / tao trong thoại → ngươi / ta (chửi thì ngươi / lão tử)", Some("ancient")),
    (r#"^(?![【\[])[^“”"]*(?<!\p{L})(?:khi|lúc|nếu|dù|chỉ cần|hễ)\s+ngươi(?!\p{L})"#, "iu", "你 phiếm chỉ trong lời kể (khi / nếu ngươi …) → lược chủ ngữ hoặc người ta", Some("ancient")),
    (r#"^(?![【\[])[^“”"]*(?<!\p{L})(?:khi|lúc|nếu|dù|chỉ cần|hễ)\s+ngươi(?!\p{L})"#, "iu", "你 phiếm chỉ trong lời kể (khi / nếu ngươi …) → lược chủ ngữ hoặc người ta", Some("mixed")),
    (r"(?<!\p{L})(?:ông ta|ông ấy|bà ta|bà ấy)(?!\p{L})", "iu", "ông ta/bà ta cho nhân vật lớn tuổi trong bối cảnh cổ → hắn/lão, nàng/bà", Some("ancient")),
    (r#"(^|[“"']|,\s+)mình(?:\s|[,.!?…])"#, "i", "Dùng mình làm đại từ → ta, hoặc tự xưng theo thân phận (tiểu nhân/nô tỳ/thuộc hạ/đệ tử/con)", Some("ancient")),
    // `tôi` ở mọi chỗ trong ngoặc kép (chúng tôi, nhà tôi giữa câu), đầu đoạn, sau dấu phẩy; bỏ qua danh từ bề tôi/bầy tôi/vua tôi,
    // tôi tớ/tôi đòi và động từ 淬 (tôi luyện/tôi rèn/tôi thể).
    (r#"(?:^|,\s+|[“"][^”"]*)(?<!\p{L})(?<!bề )(?<!bầy )(?<!vua )tôi(?!\p{L})(?!\s+(?:luyện|rèn|thể|tớ|đòi)(?!\p{L}))"#, "iu", "Dùng tôi/chúng tôi tự xưng → ta/chúng ta, hoặc tự xưng theo thân phận (tiểu nhân/nô tỳ/thuộc hạ/đệ tử/con)", Some("ancient")),
    (r"tinh thần đại chấn", "", "精神大振 → dùng tinh thần phấn chấn hẳn lên", None),
    (r"mơ hồ nghiệm ra|mùi vị không bình thường", "", "品出意味 → dùng nhận ra/nhận thấy điều bất thường", None),
    (r"bình loạn bắt sống", "", "平叛生擒 → dùng dẹp loạn, bắt sống", None),
    (r"không có rèm che chuyên biệt", "", "四面无帷 → dùng không rèm che bốn phía", None),
    (r"nóng bóng", "", "Lỗi chính tả → nóng bỏng", None),
    (r"ta vất vả một chút", "", "我辛苦点 → dùng ta chịu khó một chút", None),
    (r"đẳng tước vị quân công", "", "二十等军功爵 → dùng hai mươi bậc tước quân công", None),
    (r"vệt đỏ đắc ý", "", "一抹得意的红晕 → dùng vệt ửng đỏ vì đắc ý", None),
    (r"toàn bộ người nghênh đón có mặt đều", "", "Tránh chồng chủ thể/lượng từ", None),
    (r"đã thưởng Minh chủ", "", "感谢 X 打赏的盟主 → dùng cảm ơn minh chủ X đã thưởng/ủng hộ", None),
    (r"não hải", "", "não hải → đầu óc / tâm trí", None),
    (r"(?<!\p{L})kiểm trắc(?!\p{L})", "iu", "检测 → phát hiện / quét thấy / kiểm tra, không dùng kiểm trắc", None),
    (r"(?<!\p{L})[Cc]hiêu lãm(?!\p{L})", "u", "招揽 → chiêu mộ / lôi kéo / kéo khách theo cảnh, không dùng chiêu lãm", None),
    (r"không tiền khoáng hậu", "iu", "空前绝后 → vô tiền khoáng hậu, không dùng không tiền khoáng hậu", None),
    (r"(?<!\p{L})liếm chó(?!\p{L})", "iu", "舔狗 → liếm cẩu, không dùng liếm chó", None),
    (r"Ơ\s*[?!,.…]", "", "Thán từ Ơ → dùng A trong bối cảnh cổ đại/huyền huyễn", Some("ancient")),
    (r"\bthập phần\b", "", "thập phần → vô cùng / hết sức", None),
    (r"(?<!\p{L})đắc được(?!\p{L})", "iu", "得到 / 深得 → được / nhận được / học được, không \"đắc được\"", None),
    (r"(?<!\p{L})đắc thủ(?!\p{L})", "iu", "得手 → thành công / ra tay trót lọt, không \"đắc thủ\"", None),
    (r"(?<!\p{L})thu hoạch được(?!\p{L})", "iu", "有收获 → thu được / tìm được gì, không \"thu hoạch được\"", None),
    (r"(?<!\p{L})có biệt(?!\p{L})(?!\s*(?:hiệu|xưng|danh))", "iu", "有别 → hữu biệt / khác biệt, không \"có biệt\"", None),
    (r"\bsong doanh\b", "", "song doanh → đôi bên cùng có lợi", None),
    (r"còn đừng nói", "i", "还别说 → Mà phải nói / Không ngờ thật", None),
    (r"phụ thân (ở|vào|lên|trong)", "", "附身 → nương thân/bám vào", None),
    (r"kho tàng|kho báu", "", "kho tàng/báu → bảo khố", Some("ancient")),
    (r"phát xạ", "", "phát xạ → phóng ra", None),
    (r"thích dụng", "", "thích dụng → áp dụng", None),
    (r"thúc động", "", "thúc động → thôi động", None),
    (r"tiền xa", "", "tiền xa → vết xe đổ", None),
    (r"lãnh tình", "", "lãnh tình → cảm kích", None),
    (r"đại động can qua", "", "đại động can qua → làm to chuyện", None),
    (r"nước thu\b", "", "nước thu → thu thủy", None),
    (r"là tính là", "", "là tính là → xem như", None),
    (r"\bthê tử danh nghĩa\b", "", "Sai vị trí → trên danh nghĩa thê tử", Some("ancient")),
    (r"(?<!\p{L})đặc ý(?!\p{L})", "iu", "đặc ý → cố ý", None),
    (r"\bvô ý trung\b", "", "vô ý trung → trong lúc vô tình", None),
    (r"(?<!\p{L})bi thê(?!\p{L})", "iu", "bi thê → bi thương", None),
    (r"(?<!\p{L})u thê(?!\p{L})", "iu", "u thê → u sầu", None),
    (r"(?<!\p{L})vô ngữ(?!\p{L})", "iu", "vô ngữ → bó tay", None),
    (r"(?<!\p{L})địch phương(?!\p{L})", "iu", "địch phương → quân địch", None),
    (r"\bhữu phương\b|\bhữu quân\b", "", "hữu phương/quân → phe bạn", None),
    (r"quả thực đúng là", "", "quả thực đúng là → chọn quả thực hoặc đúng là", None),
    (r"cư nhiên", "", "cư nhiên → lại / dám / không ngờ", None),
    (r"\bkhấp huyết\b", "i", "泣血 → nhuộm máu / đẫm máu", None),
    (r"\bma diệt\b", "i", "抹杀 → xóa sổ / mạt sát", None),
    (r"lãnh di[êễ]m", "i", "冷艳 → lạnh lùng sắc sảo / lạnh lùng kiêu sa", None),
    (r"\bthị phạm\b", "i", "示范 → làm mẫu", None),
    (r"\bchồng cộng\b", "i", "叠加 → chồng lên nhau / kết hợp", None),
    (r"nửa xẻ", "i", "衣衫半解 → y phục bán khai / xiêm y cởi dở", None),
    (r"vỏ dao|rút dao|thanh dao\b", "i", "刀 là đao → vỏ đao / rút đao / thanh đao", Some("ancient")),
    (r"bom khói", "i", "烟雾弹 trong bối cảnh cổ → màn khói / hỏa mù", Some("ancient")),
    (r"đông cứng thành", "i", "凝成 → ngưng tụ thành", None),
    (r"phụ lòng tạo hóa", "i", "暴殄天物 → phí phạm của quý", None),
    (r"nhìn theo bụi", "i", "望尘莫及 → không sao theo kịp / tự thẹn không bằng", None),
    (r"đẹp đến nghẹt thở", "i", "惊心动魄 → đẹp đến kinh tâm động phách", None),
    (r"ngón.{0,20}mảnh khảnh", "i", "mảnh khảnh chỉ tả người → ngón tay dùng thon / thon dài", None),
    (r"trời sinh [A-Z]", "", "Danh xưng lai nửa Việt nửa Hán → dùng Hán-Việt cả cụm (Thiên Sinh ...)", None),
    (r"…", "", "Còn ký tự … → chuẩn hóa thành dấu chấm ASCII, giữ số lượng (… → ..., …… → ......)", None),
    (r"(?<!\p{L})(?<!con )(?<!cô )(?:ngươi|nàng|bọn ta|các ngươi)(?!\p{L})(?!\s(?:thơ|dâu|tiên)(?!\p{L}))", "iu", "Xưng hô cổ trang trong truyện hiện đại → hắn/cô trong lời kể, tôi/anh/em trong thoại", Some("modern")),
    (r"(?<!\p{L})(?:thê tử|phu quân|lang quân|phụ thân|mẫu thân)(?!\p{L})", "iu", "Từ gia đình cổ trang → vợ/chồng/cha/mẹ", Some("modern")),
    // Hỗn hợp: tự xưng `ta` mọi cảnh. Bắt `tôi` nằm trong ngoặc kép; bỏ qua động từ 淬 (tôi luyện/tôi rèn/tôi thể).
    (r#"[“"][^”"]*(?<!\p{L})tôi(?!\p{L})(?!\s+(?:luyện|rèn|thể)(?!\p{L}))"#, "iu", MIXED_TOI_MESSAGE, Some("mixed")),
    // Lời kể (đầu dòng hoặc sau ngoặc đóng), bỏ dòng 【】 / [ ], dòng "Tên: …" và dòng ý nghĩ thầm nghĩ.
    (r#"(?:^(?![【\[])(?!.*(?:thầm nghĩ|nghĩ thầm|thầm nhủ|nghĩ bụng))(?![^:："“”]{1,40}[:：])|”)[^“”"]*?(?<!\p{L})(?:cậu ta|cậu ấy|anh ta|anh ấy|cô ấy|chị ấy|ông ta|ông ấy|bà ta|bà ấy)(?!\p{L})"#, "iu", "Lời kể ngôi ba hiện đại dùng hắn / cô, không cậu ta / anh ấy / cô ấy / ông ta (trong thoại thì được)", Some("modern")),
    (r#"(?:^(?![【\[])(?!.*(?:thầm nghĩ|nghĩ thầm|thầm nhủ|nghĩ bụng))(?![^:："“”]{1,40}[:：])|”)[^“”"]*?(?<!\p{L})(?:cậu ta|cậu ấy|anh ta|anh ấy|cô ấy|chị ấy|ông ta|ông ấy|bà ta|bà ấy)(?!\p{L})"#, "iu", "Lời kể ngôi ba hiện đại dùng hắn / cô, không cậu ta / anh ấy / cô ấy / ông ta (trong thoại thì được)", Some("mixed")),
    (r"(?<!\p{L})tổng tài(?!\p{L})", "iu", "tổng tài → tổng giám đốc", Some("modern")),
    (r"nói đạo", "i", "说道 → nói / đáp, không \"nói đạo\"", Some("modern")),
];

/// Rule hỗn hợp bắt `tôi` trong ngoặc kép — bỏ khi truyện chọn tự xưng theo cảnh (`StoryGenre::scene_speech`).
pub const MIXED_TOI_MESSAGE: &str =
    "Truyện hỗn hợp tự xưng `ta` trong thoại (hoặc theo quan hệ, thân phận: anh/em, con, vãn bối…), không `tôi`";

/// Luật người kể ngôi một xưng `ta` của ADVISORY_RULES (dòng kể không ngoặc kép mà có `tôi`) — `advisory_violations_for`
/// bỏ khi hồ sơ chọn ngôi ba hoặc ngôi một xưng `tôi`.
pub const NARRATOR_TA_MESSAGE: &str = "Người kể ngôi một xưng tôi → ta (truyện kể ngôi ba thì bỏ qua)";

/// Ngôi kể `first-toi`: dòng kể (không ngoặc kép, không phải ý nghĩ có dẫn) còn `ta` tự xưng. Bỏ `người ta`,
/// `chúng ta`, `bọn ta` và `X ta` chỉ người khác (`cô ta`, `anh ta`, `hắn ta`…), `ta-xi`.
pub const NARRATOR_TOI_RULE: (&str, &str, &str) = (
    r#"^(?!Chương \d)(?![【『])(?!\[)(?!.*(?:thầm nghĩ|nghĩ thầm|thầm nhủ|nghĩ bụng))(?![^:："“”]{1,40}[:：])[^"“”『』]*(?<!\p{L})(?<!người )(?<!chúng )(?<!bọn )(?<!cô )(?<!anh )(?<!chị )(?<!ông )(?<!bà )(?<!cậu )(?<!hắn )(?<!nàng )(?<!lão )(?<!mụ )(?<!ả )(?<!gã )(?<!thằng )(?<!con )(?<!em )ta(?![\p{L}-])[^"“”『』]*$"#,
    "iu",
    "Hồ sơ chọn ngôi kể \"Ngôi một — xưng tôi\" mà lời kể còn tự xưng ta → tôi",
);

/// Copy `ADVISORY_CHECK_RULES` của qt-web: rule chỉ cảnh báo — không đẩy chương vào vòng soát,
/// accept ghi vào warnings. Dành cho mẫu hay sai nhưng cũng có lúc đúng (tên riêng trùng chữ…).
pub const ADVISORY_RULES: &[(&str, &str, &str, Option<&str>)] = &[
    (r#"(?:^|[“"'(—]|[.!?…]\s+)Ân(?![,.…\s]*ân (?:công|nhân|tình|huệ))(?=\s*[,.!?~…])"#, "u", "嗯 → Ừ/Ừm/Ưm/Hả theo bảng Thán từ, không phiên âm Ân", None),
    (r#"(?<!\p{L})["“]?[Ââ]n["”]? một tiếng"#, "u", "ân một tiếng → ừm một tiếng", None),
    (r"(?<!\p{L})bản thân (?:hắn|nàng|cô|y|lão|gã|nó)(?!\p{L})", "iu", "自己 → hắn/nàng/cô hoặc lược, không ghép bản thân + đại từ", None),
    (r#"^(?!Chương \d)(?![【『])(?!\[)(?!.*(?:thầm nghĩ|nghĩ thầm|thầm nhủ|nghĩ bụng))(?![^:："“”]{1,40}[:：])[^"“”『』]*(?<!\p{L})tôi(?!\p{L})[^"“”『』]*$"#, "iu", NARRATOR_TA_MESSAGE, Some("modern")),
    (r#"[“"](?:Thiếu gia|Lão gia|Đại nhân|Điện hạ|Bệ hạ|Tiền bối|Phụ hoàng|Mẫu hậu|Giáo sư|Chưởng giáo|Sư thúc|Sư bá)[,!.…][^”"]{0,160}(?<!\p{L})(?:các )?ngươi(?!\p{L})"#, "iu", "Gọi bề trên bằng danh xưng mà xưng ngươi → ngài/người hoặc danh xưng (mục Vai vế trong thoại)", Some("ancient")),
    (r#"[“"](?:Thiếu gia|Lão gia|Đại nhân|Điện hạ|Bệ hạ|Tiền bối|Phụ hoàng|Mẫu hậu|Giáo sư|Chưởng giáo|Sư thúc|Sư bá)[,!.…][^”"]{0,160}(?<!chúng )(?<!bọn )(?<!người )(?<!\p{L})ta(?!\p{L})"#, "iu", "Gọi bề trên bằng danh xưng mà tự xưng ta → tiểu nhân/nô tỳ/thuộc hạ/đệ tử/vãn bối/con (mục Vai vế trong thoại)", Some("ancient")),
    (r"(?<!\p{L})(?:\d[\d.,]*|một|hai|ba|bốn|năm|sáu|bảy|tám|chín|mười|mươi|trăm|nghìn|ngàn|vạn|mấy|vài)\s*ức(?!\p{L})(?!\s+(?:vạn|hiếp))", "iu", "亿 → trăm triệu / tỷ (百亿 = 10 tỷ, 千亿 = 100 tỷ), không viết ức", None),
    (r"(?<!\p{L})(?:\d[\d.,]*|một|hai|ba|bốn|năm|sáu|bảy|tám|chín|mười|mấy|vài)\s*vạn(?!\p{L})(?!\s+(?:tuế|vật|nhất|sự|năng|phần))", "iu", "万 trong truyện hiện đại → nghìn / triệu (20万 = 200 nghìn), không viết vạn", Some("modern")),
    (r#"(?:^|[.!?…]\s+|[“"])Bản thân(?!\s+(?:là|hắn|nàng|cô|y|lão|gã|nó)(?!\p{L}))(?!\p{L})"#, "u", "自己 làm chủ ngữ → hắn/nàng/cô hoặc lược, không mở câu bằng Bản thân", None),
    (r#"chiếm (?:hết )?tiện nghi"#, "iu", "占便宜 → lợi dụng / sàm sỡ / bắt nạt theo cảnh, không chiếm tiện nghi", None),
    (r#"tổng không thể"#, "iu", "总不能 → đâu thể / chẳng lẽ, không tổng không thể", None),
    // Cấu trúc convert ít gặp nhưng gần như luôn sai; "đối với X mà nói" (12% chương) chỉ nằm ở prompt.
    (r"(?<!\p{L})đem ánh mắt(?!\p{L})", "iu", "把目光 → đưa mắt nhìn / hướng mắt về, không đem ánh mắt", None),
    (r"(?<!\p{L})tiến hành một (?:phen|lần|chút|hồi)(?!\p{L})", "iu", "进行了一番 → dùng thẳng động từ, không tiến hành một phen", None),
    (r"(?<!\p{L})một loại cảm giác(?!\p{L})", "iu", "一种感觉 → một cảm giác / cảm thấy, không một loại cảm giác", None),
    (r"(?<!\p{L})lộ ra (?:thần sắc|biểu tình|thần tình)(?!\p{L})", "iu", "露出…神色/表情 → lộ vẻ…, không lộ ra thần sắc", None),
    // Quy ước cha / mẹ; không bắt "ba vợ" (trùng số: cưới ba vợ).
    (r#"[“"‘]\s*Mẹ(?:\s+ơi)?[,!.…?]"#, "u", "娘 gọi thẳng trong thoại cổ đại → Nương (glossary truyện đã chốt mẹ thì giữ)", Some("ancient")),
    (r"(?<!\p{L})bố (?:vợ|chồng|dượng)(?!\p{L})", "iu", "岳父 / 公公 / 继父 → cha vợ / cha chồng / cha dượng (quy ước cha / mẹ), không bố vợ / bố chồng / bố dượng", None),
];

type RuleSpec = (&'static str, &'static str, &'static str, Option<&'static str>);

/// Rule trung lập + rule gắn đúng bối cảnh, giữ thứ tự khai báo — như `rulesForSetting` của web.
fn rules_for(setting: GenreSetting) -> impl Iterator<Item = &'static RuleSpec> {
    rules_in(DEFAULT_RULES, setting)
}

fn rules_in(list: &'static [RuleSpec], setting: GenreSetting) -> impl Iterator<Item = &'static RuleSpec> {
    list.iter().filter(move |(_, _, _, tag)| tag.is_none_or(|t| t == setting.as_str()))
}

/// Còn chữ Hán (Script=Han — không tính 《》【】「」 vốn là Common). Check coi là lỗi cứng như thiếu đoạn:
/// không bao giờ chốt kèm cảnh báo.
pub fn contains_han(text: &str) -> bool {
    han().is_match(text)
}

pub(crate) fn han() -> &'static regex::Regex {
    static HAN: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    HAN.get_or_init(|| regex::Regex::new(r"\p{Han}").unwrap())
}

/// Bỏ dấu tiếng Việt, giữ hoa/thường và đúng một ký tự ra cho một ký tự vào (đ → d) — vị trí trên chuỗi
/// đã bỏ dấu trùng vị trí trên chuỗi gốc.
pub fn fold_vietnamese(c: char) -> char {
    const GROUPS: &[(&str, char)] = &[
        ("àáảãạăằắẳẵặâầấẩẫậ", 'a'),
        ("ÀÁẢÃẠĂẰẮẲẴẶÂẦẤẨẪẬ", 'A'),
        ("èéẻẽẹêềếểễệ", 'e'),
        ("ÈÉẺẼẸÊỀẾỂỄỆ", 'E'),
        ("ìíỉĩị", 'i'),
        ("ÌÍỈĨỊ", 'I'),
        ("òóỏõọôồốổỗộơờớởỡợ", 'o'),
        ("ÒÓỎÕỌÔỒỐỔỖỘƠỜỚỞỠỢ", 'O'),
        ("ùúủũụưừứửữự", 'u'),
        ("ÙÚỦŨỤƯỪỨỬỮỰ", 'U'),
        ("ỳýỷỹỵ", 'y'),
        ("ỲÝỶỸỴ", 'Y'),
        ("đ", 'd'),
        ("Đ", 'D'),
    ];
    GROUPS.iter().find(|(group, _)| group.contains(c)).map_or(c, |(_, base)| *base)
}

/// Tên trong bản dịch lệch dấu so với glossary: key có trong raw của đoạn, target không có trong bản dịch
/// của đoạn, nhưng có cụm chỉ khác dấu thanh (段锋 → `Đoàn Phong`, bản dịch viết `Đoạn Phong`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlossaryDrift {
    /// Chỉ số đoạn 0-based.
    pub paragraph: usize,
    pub source: String,
    pub target: String,
    pub found: String,
}

/// Chỉ xét entry ≥2 chữ Hán và target ≥2 tiếng — một tiếng bỏ dấu khớp quá nhiều từ thường. Cụm trùng
/// target của entry khác có mặt trong đoạn raw thì bỏ qua (李贤 Lý Hiền / 李显 Lý Hiển là hai người).
pub fn glossary_drifts(raw: &[String], translated: &[Option<String>], glossary: &crate::story::Glossary) -> Vec<GlossaryDrift> {
    let entries: Vec<(&str, &str)> = glossary
        .iter()
        .filter(|(group, _)| group.as_str() != "addressing" && group.as_str() != "signature_phrases")
        .flat_map(|(_, entries)| entries.iter().map(|(source, target)| (source.trim(), target.trim())))
        .filter(|(source, target)| {
            han().find_iter(source).count() >= 2 && target.split_whitespace().count() >= 2
        })
        .collect();
    let mut drifts = Vec::new();
    for (index, (raw_paragraph, text)) in raw.iter().zip(translated).enumerate() {
        let Some(text) = text else { continue };
        let present: HashSet<&str> =
            entries.iter().filter(|(source, _)| raw_paragraph.contains(source)).map(|(_, target)| *target).collect();
        if present.is_empty() {
            continue;
        }
        let chars: Vec<char> = text.chars().collect();
        let folded: Vec<char> = chars.iter().copied().map(fold_vietnamese).collect();
        // Tên viết hoa mọi tiếng: gấp thêm y = i (do-thi: "Bát Tí" 120 lần cạnh "Bát Tý" 248 lần). Một ký tự ra một ký
        // tự nên vị trí vẫn khớp chuỗi gốc.
        let fold_y = |c: char| match c {
            'y' => 'i',
            'Y' => 'I',
            other => other,
        };
        let folded_y: Vec<char> = folded.iter().copied().map(fold_y).collect();
        for (source, target) in entries.iter().filter(|(source, _)| raw_paragraph.contains(source)) {
            if text.contains(target) {
                continue;
            }
            let loose = target.split_whitespace().all(|word| word.chars().next().is_some_and(char::is_uppercase));
            let hay = if loose { &folded_y } else { &folded };
            let needle: Vec<char> =
                target.chars().map(fold_vietnamese).map(|c| if loose { fold_y(c) } else { c }).collect();
            let found = (0..=hay.len().saturating_sub(needle.len()))
                .filter(|&at| hay.len() >= needle.len() && hay[at..at + needle.len()] == needle[..])
                .filter(|&at| at == 0 || !chars[at - 1].is_alphanumeric())
                .filter(|&at| chars.get(at + needle.len()).is_none_or(|c| !c.is_alphanumeric()))
                .map(|at| chars[at..at + needle.len()].iter().collect::<String>())
                .find(|span| !present.contains(span.as_str()));
            if let Some(found) = found {
                drifts.push(GlossaryDrift { paragraph: index, source: source.to_string(), target: target.to_string(), found });
            }
        }
    }
    drifts
}

/// Mục `common` ≥2 tiếng (thuật ngữ đã chốt) mà đoạn raw có khoá, bản dịch cùng đoạn không có cách dịch (không
/// phân biệt hoa thường). Chỉ cảnh báo: thuật ngữ có lúc được diễn đạt lại hợp lý. Trả (đoạn, khoá, cách dịch).
/// Bỏ qua: khoá là từ phổ thông (关系, 后来 — dịch theo câu), bản dịch chỉ lệch dấu (accept tự sửa theo glossary) và
/// khoá chỉ nằm trong khoá dài hơn của từ điển (主刀 trong 主刀医生 — mục dài có cách dịch riêng). Đo trên 76.023 chương
/// thật của thư viện: 10,4% chương có ít nhất một cảnh báo, phần lớn là thuật ngữ dịch lệch nhau hoặc mục từ điển sai.
pub fn common_term_misses(raw: &[String], translated: &[Option<String>], glossary: &crate::story::Glossary) -> Vec<(usize, String, String)> {
    let Some(common) = glossary.get("common") else { return vec![] };
    let fold = |text: &str| text.chars().flat_map(char::to_lowercase).map(fold_vietnamese).collect::<String>();
    let all_keys: Vec<&str> = glossary
        .iter()
        .filter(|(group, _)| group.as_str() != "addressing" && group.as_str() != "signature_phrases")
        .flat_map(|(_, entries)| entries.keys().map(|key| key.trim()))
        .collect();
    let entries: Vec<(&str, &str, String, Vec<&str>)> = common
        .iter()
        .map(|(key, target)| (key.trim(), target.trim()))
        .filter(|(key, target)| {
            han().find_iter(key).count() >= 2
                && target.split_whitespace().count() >= 2
                && !crate::term_hints::is_common_word(key)
        })
        .map(|(key, target)| {
            let longer = all_keys.iter().copied().filter(|other| other.len() > key.len() && other.contains(key)).collect();
            (key, target, fold(target), longer)
        })
        .collect();
    let mut misses = Vec::new();
    for (index, (source, text)) in raw.iter().zip(translated).enumerate() {
        let Some(text) = text else { continue };
        let folded = fold(text);
        for (key, target, folded_target, longer) in &entries {
            if !source.contains(key) || folded.contains(folded_target.as_str()) {
                continue;
            }
            let masked = longer.iter().fold(source.clone(), |masked, other| masked.replace(other, "\u{fffc}"));
            if masked.contains(key) {
                misses.push((index, key.to_string(), target.to_string()));
            }
        }
    }
    misses
}

/// Tiền tố thông báo của lỗi tên theo glossary — soát tách thành mục bắt buộc sửa, không cho giữ nguyên.
pub const GLOSSARY_NAME_ISSUE: &str = "Tên theo glossary:";

/// Gấp để so tên gần đúng: thường hoá, bỏ dấu, `đ` → `d`, `y` → `i` (Hy/Hi, Ty/Ti là hai cách viết cùng âm).
fn fold_loose(word: &str) -> String {
    word.chars().map(fold_vietnamese).flat_map(char::to_lowercase).map(|c| if c == 'y' { 'i' } else { c }).collect()
}

fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            cur.push((prev[j + 1] + 1).min(cur[j] + 1).min(prev[j] + usize::from(ca != *cb)));
        }
        prev = cur;
    }
    prev[b.len()]
}

/// Tên riêng viết gần đúng glossary nhưng sai hơn dấu thanh (`Mao Thiên Dực` thay `Mao Thiên Dịch`, `Đại Phạm Thiên`
/// thay `Đại Phạn Thiên`). Chỉ xét target ≥3 tiếng viết hoa mọi tiếng; khoá có trong raw của đoạn mà đoạn dịch không có
/// target; có cụm cùng số tiếng, cùng kiểu viết hoa, lệch đúng một tiếng (≤2 chữ cái sau khi gấp) và không trùng target
/// khác. Đo trên 2.405 chương thật: bắt 1,4% chương, gần như toàn lỗi thật — tên ngắn, danh từ chung thì báo nhầm nhiều.
/// Vị trí byte các từ (chuỗi chữ cái liền nhau) trong `text` — dấu câu, số, khoảng trắng đều là chỗ ngắt.
fn letter_spans(text: &str) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut start = None;
    for (at, c) in text.char_indices().chain(std::iter::once((text.len(), ' '))) {
        match (start, c.is_alphabetic()) {
            (None, true) => start = Some(at),
            (Some(from), false) => {
                spans.push((from, at));
                start = None;
            }
            _ => {}
        }
    }
    spans
}

/// Các từ của `text` theo `letter_spans`.
fn letter_words(text: &str) -> Vec<&str> {
    letter_spans(text).into_iter().map(|(a, b)| &text[a..b]).collect()
}

pub fn glossary_near_misses(
    raw: &[String],
    translated: &[Option<String>],
    glossary: &crate::story::Glossary,
) -> Vec<GlossaryDrift> {
    let all: Vec<(&str, &str)> = glossary
        .iter()
        .filter(|(group, _)| group.as_str() != "addressing" && group.as_str() != "signature_phrases")
        .flat_map(|(_, entries)| entries.iter().map(|(source, target)| (source.trim(), target.trim())))
        .collect();
    // Target tách từ y như bản dịch (bỏ dấu câu): `Honkai: Star Rail` tách theo dấu cách thành `honkai:` thì không bao giờ
    // khớp `honkai` của bản dịch, lệch 1 ký tự → bị bắt oan (so-tay-tien-hoa-the-gioi ch.540, 2026-12-04).
    let known: HashSet<String> =
        all.iter().map(|(_, target)| letter_words(target).into_iter().map(fold_loose).collect::<Vec<_>>().join(" ")).collect();
    let entries: Vec<(&str, &str)> = all
        .iter()
        .copied()
        .filter(|(source, target)| {
            let words = letter_words(target);
            han().find_iter(source).count() >= 2
                && words.len() >= 3
                && words.iter().all(|w| w.chars().next().is_some_and(char::is_uppercase))
        })
        .collect();
    let mut misses = Vec::new();
    for (index, (raw_paragraph, text)) in raw.iter().zip(translated).enumerate() {
        let Some(text) = text else { continue };
        // Từ và vị trí byte trong đoạn để cắt lại đúng cụm gốc.
        let words = letter_spans(text);
        let folded: Vec<String> = words.iter().map(|&(a, b)| fold_loose(&text[a..b])).collect();
        let folded_text = folded.join(" ");
        for (source, target) in entries.iter().filter(|(source, _)| raw_paragraph.contains(source)) {
            let want = letter_words(target);
            let want_folded: Vec<String> = want.iter().map(|w| fold_loose(w)).collect();
            if folded_text.contains(&want_folded.join(" ")) {
                continue; // có tên (hoặc chỉ lệch dấu → fix_glossary_drifts lo)
            }
            let n = want.len();
            let found = (0..words.len().saturating_sub(n - 1)).find_map(|at| {
                let span = &words[at..at + n];
                let caps = span.iter().all(|&(a, _)| text[a..].chars().next().is_some_and(char::is_uppercase));
                let span_folded = &folded[at..at + n];
                let diffs: Vec<usize> = span_folded
                    .iter()
                    .zip(&want_folded)
                    .filter(|(got, want)| got != want)
                    .map(|(got, want)| edit_distance(got, want))
                    .collect();
                let near = caps && diffs.len() == 1 && diffs[0] <= 2 && !known.contains(&span_folded.join(" "));
                near.then(|| text[span[0].0..span[n - 1].1].to_string())
            });
            // Cụm tìm thấy trùng hệt target (chỉ khác cách tách từ) không phải tên lệch.
            if let Some(found) = found.filter(|found| found.trim() != *target) {
                misses.push(GlossaryDrift { paragraph: index, source: source.to_string(), target: target.to_string(), found });
            }
        }
    }
    misses
}

/// Thay cụm lệch dấu bằng đúng target glossary trong từng đoạn (glossary là chuẩn, không cần model soát).
/// Trả các cặp đã sửa `"sai → đúng"`, mỗi cặp một lần, theo thứ tự gặp.
pub fn fix_glossary_drifts(
    raw: &[String],
    translated: &mut [Option<String>],
    glossary: &crate::story::Glossary,
) -> Vec<String> {
    let mut notes: Vec<String> = Vec::new();
    // Một đoạn có thể lệch theo hai kiểu dấu khác nhau — lặp tới khi sạch (giới hạn để không vòng vô tận).
    for _ in 0..5 {
        let drifts = glossary_drifts(raw, translated, glossary);
        if drifts.is_empty() {
            break;
        }
        for drift in drifts {
            if let Some(text) = translated[drift.paragraph].as_mut() {
                *text = text.replace(&drift.found, &drift.target);
                let note = format!("{} → {}", drift.found, drift.target);
                if !notes.contains(&note) {
                    notes.push(note);
                }
            }
        }
    }
    notes
}

/// Vị trí của một chữ trong câu, xét theo ký tự đứng trước.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SentencePosition {
    /// Đầu dòng, sau dấu kết câu, sau ngoặc kép mở hay 【「『《 của dòng hệ thống: buộc viết hoa.
    Start,
    /// Sau chữ, số, dấu phẩy: viết theo đúng từ.
    Middle,
    /// Sau : ; gạch ngang, ngoặc đơn, gạch chéo…: viết hoa hay thường đều có thể đúng.
    Unclear,
}

pub(crate) fn sentence_position(text: &str, at: usize) -> SentencePosition {
    match text[..at].trim_end().chars().next_back() {
        None => SentencePosition::Start,
        Some(c) if ".!?…“「『【《〈".contains(c) => SentencePosition::Start,
        Some(c) if c.is_alphanumeric() || ",，、".contains(c) => SentencePosition::Middle,
        Some(_) => SentencePosition::Unclear,
    }
}

/// Tên glossary chỉ lệch hoa/thường (Ba Tư không ↔ Ba Tư Không, Cấm vệ quân giữa câu ↔ cấm vệ quân): sửa theo
/// target, đầu câu thì viết hoa chữ đầu, chỗ không rõ đầu hay giữa câu (sau : — ( ) thì để nguyên. Chữ thường chỉ
/// được nâng thành hoa với tên người (nhóm names): mục khác viết thường có thể là nghĩa thường (恶贯满盈 là biệt hiệu
/// "Ác Quán Mãn Doanh" nhưng 恶贯满盈的段正鸿 là thành ngữ). Chỉ xét khoá ≥2 chữ Hán không phải từ thường (不死,
/// 太古 viết thường có thể là nghĩa thường) và đoạn có số chỗ lệch không quá số lần khoá có trong raw; cụm viết hoa
/// toàn bộ (nhấn mạnh) giữ nguyên.
/// Trả các cặp đã sửa `"sai → đúng"`, mỗi cặp một lần.
pub fn fix_glossary_case(raw: &[String], translated: &mut [Option<String>], glossary: &crate::story::Glossary) -> Vec<String> {
    // (khoá, target, là tên người).
    let entries: Vec<(&str, &str, bool)> = glossary
        .iter()
        .filter(|(group, _)| group.as_str() != "addressing" && group.as_str() != "signature_phrases")
        .flat_map(|(group, entries)| {
            entries.iter().map(move |(source, target)| (source.trim(), target.trim(), group.as_str() == "names"))
        })
        .filter(|(source, target, _)| {
            han().find_iter(source).count() >= 2 && !target.is_empty() && !crate::term_hints::is_common_word(source)
        })
        .collect();
    // Chữ thường được nâng thành hoa ở vị trí nào (bỏ qua chữ đầu khi đứng đầu câu).
    let raises = |span: &str, expected: &str, from: usize| {
        span.chars().zip(expected.chars()).skip(from).any(|(have, want)| have.is_lowercase() && want.is_uppercase())
    };
    let capitalize = |text: &str| {
        let mut chars = text.chars();
        chars.next().map(|first| first.to_uppercase().chain(chars).collect::<String>()).unwrap_or_default()
    };
    let mut notes: Vec<String> = Vec::new();
    for (raw_paragraph, text) in raw.iter().zip(translated.iter_mut()) {
        let Some(text) = text else { continue };
        for (source, target, name) in entries.iter().filter(|(source, _, _)| raw_paragraph.contains(source)) {
            let (lower_text, lower_target) = (text.to_lowercase(), target.to_lowercase());
            if lower_text.len() != text.len() || lower_target.len() != target.len() {
                continue;
            }
            let boundary = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
            let spots: Vec<usize> = lower_text
                .match_indices(&lower_target)
                .map(|(at, _)| at)
                .filter(|&at| boundary(text[..at].chars().next_back()) && boundary(text[at + target.len()..].chars().next()))
                .collect();
            if spots.is_empty() || spots.len() > raw_paragraph.matches(source).count() {
                continue;
            }
            // Cụm trùng đúng target của mục khác có mặt trong đoạn raw là tên khác, không sửa.
            let others: HashSet<&str> = entries
                .iter()
                .filter(|(other, _, _)| other != source && raw_paragraph.contains(other))
                .map(|(_, other_target, _)| *other_target)
                .collect();
            let mut fixed = String::with_capacity(text.len());
            let mut from = 0;
            for &at in &spots {
                let span = &text[at..at + target.len()];
                let position = sentence_position(text, at);
                let expected = match position {
                    SentencePosition::Start => capitalize(target),
                    SentencePosition::Middle => target.to_string(),
                    SentencePosition::Unclear => continue,
                };
                let shouting = span.chars().any(char::is_alphabetic) && span == span.to_uppercase() && span != lower_target;
                // Chỉ tên người mới chắc chắn phải viết hoa; mục khác (恶贯满盈 vừa là biệt hiệu vừa là thành ngữ
                // thường) chỉ hạ chữ hoa thừa giữa câu, và viết hoa chữ đầu câu.
                let skip_first = usize::from(position == SentencePosition::Start);
                if span == expected || shouting || others.contains(span) || (!name && raises(span, &expected, skip_first)) {
                    continue;
                }
                fixed.push_str(&text[from..at]);
                fixed.push_str(&expected);
                from = at + target.len();
                let note = format!("{span} → {expected}");
                if !notes.contains(&note) {
                    notes.push(note);
                }
            }
            fixed.push_str(&text[from..]);
            *text = fixed;
        }
    }
    notes
}

/// Rule cứng chạy trong mọi trường hợp — sót Hán tự là lỗi tuyệt đối.
const HAN_ISSUE: &str = "CJK còn sót (chưa dịch hết!)";
const MANDATORY_RULES: &[(&str, &str, &str)] = &[(r"\p{Script=Han}", "u", HAN_ISSUE)];

/// Cảnh báo sau khi người dùng sửa out/: cảnh báo chữ Hán cũ bỏ hết, sinh lại theo đúng bản vừa lưu (nhãn [[n]] là
/// dòng không rỗng thứ n, trùng số dòng ở trang đọc); cảnh báo khác giữ nguyên.
pub fn refresh_han_warnings(stored: &[String], text: &str) -> Vec<String> {
    let kept = stored.iter().filter(|warning| !warning.contains(HAN_ISSUE)).cloned();
    let fresh = split_lines(text)
        .filter(|line| !line.trim().is_empty())
        .enumerate()
        .filter(|(_, line)| contains_han(line))
        .map(|(index, line)| {
            let excerpt: String = line.trim().chars().take(120).collect();
            format!("[[{}]] {HAN_ISSUE} — \"{excerpt}\"", index + 1)
        });
    kept.chain(fresh).collect()
}

pub fn default_rules_as_check_rules(setting: GenreSetting) -> Vec<CheckRule> {
    rules_for(setting).map(as_check_rule).collect()
}

pub fn advisory_rules_as_check_rules(setting: GenreSetting) -> Vec<CheckRule> {
    rules_in(ADVISORY_RULES, setting).map(as_check_rule).collect()
}

fn as_check_rule((pattern, flags, message, _): &RuleSpec) -> CheckRule {
    CheckRule {
        pattern: pattern.to_string(),
        flags: (!flags.is_empty()).then(|| flags.to_string()),
        message: message.to_string(),
    }
}

/// Vi phạm rule chỉ cảnh báo — luôn là bộ cứng theo bối cảnh, không bị rule riêng của truyện thay.
pub fn advisory_violations(text: &str, setting: GenreSetting) -> Vec<Violation> {
    let rules: Vec<CompiledRule> = rules_in(ADVISORY_RULES, setting).filter_map(|(p, f, m, _)| compile(p, f, m)).collect();
    matches(text, &rules)
}

/// Cảnh báo theo bối cảnh + ngôi kể của hồ sơ (bản web chỉ theo bối cảnh — ngôi kể là của qt-ai): ngôi ba và ngôi
/// một xưng `tôi` bỏ luật "tôi → ta"; xưng `tôi` thì bắt ngược `ta` còn sót ở lời kể. Chưa chọn = như cũ.
pub fn advisory_violations_for(text: &str, genre: &StoryGenre) -> Vec<Violation> {
    let pov = genre.effective_pov();
    let mut violations = advisory_violations(text, genre.setting);
    if matches!(pov, Some(StoryPov::Third | StoryPov::FirstToi)) {
        violations.retain(|violation| violation.message != NARRATOR_TA_MESSAGE);
    }
    if pov == Some(StoryPov::FirstToi) {
        let (pattern, flags, message) = NARRATOR_TOI_RULE;
        if let Some(rule) = compile(pattern, flags, message) {
            violations.extend(matches(text, std::slice::from_ref(&rule)));
            violations.sort_by_key(|violation| violation.line);
        }
    }
    violations
}

/// Bẫy đồng âm — chép từ `RAW_PAIR_RULES` của web (golden so khớp): đoạn raw khớp `raw` (cờ `u`) mà không khớp
/// `unless`, và đoạn dịch cùng nhãn khớp `out` → sai nghĩa. `advisory`: chỉ cảnh báo, không đưa vào soát.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawPairRule {
    pub raw: &'static str,
    pub unless: Option<&'static str>,
    pub out: &'static str,
    pub out_flags: &'static str,
    pub message: &'static str,
    pub advisory: bool,
}

const fn pair(raw: &'static str, unless: Option<&'static str>, out: &'static str, message: &'static str) -> RawPairRule {
    RawPairRule { raw, unless, out, out_flags: "iu", message, advisory: false }
}

pub const RAW_PAIR_RULES: &[RawPairRule] = &[
    pair("头颅|脑袋|人头", Some("骷髅|头骨"), "đầu lâu", "头颅/脑袋/人头 là cái đầu, thủ cấp → không dịch đầu lâu (sọ người)"),
    pair("放肆", None, "phóng túng", "放肆 → láo xược / càn rỡ, không phóng túng"),
    pair("翻.{0,2}白眼", None, "trợn tròn", "翻白眼 → trợn trắng mắt / lườm, không trợn tròn"),
    pair("总不能", None, "tổng thể", "总不能 → đâu thể / chẳng lẽ, không tổng thể"),
    pair("交[待代]", None, "lời ăn tiếng nói", "交待/交代 → lời giải thích / câu trả lời, không lời ăn tiếng nói"),
    pair("一个头两个大", None, "hai thứ tóc", "一个头两个大 → đau cả đầu / rối như tơ vò, không một đầu hai thứ tóc"),
    pair("拳力", Some("权力"), "quyền lực", "拳力 → lực quyền / sức đấm, không quyền lực"),
    pair("藏着掖着", None, "giấu đầu lòi đuôi", "藏着掖着 → giấu giấu giếm giếm, không giấu đầu lòi đuôi"),
    pair("(?<![巨鱼矮兽半蛇狼羽魔亚])人族", None, r"(?<!\p{L})người tộc(?!\p{L})", "人族 → Nhân tộc, không dịch người tộc"),
    RawPairRule { advisory: true, ..pair("呵", Some("哼|呵斥"), r"(?<!\p{L})hừ(?!\p{L})", "呵 là cười khẩy / cười nhạt → Ha / Hà / Hề hề, không Hừ") },
    pair("不过", None, r"(?<!\p{L})bất quá(?!\p{L})", "不过 → nhưng / có điều / chẳng qua (不过三天 → không quá ba ngày), không bất quá"),
    pair("气场", None, r"(?<!\p{L})khí tràng(?!\p{L})", "气场 → khí thế / khí chất / uy thế, không khí tràng"),
    pair("委屈", None, r"(?<!\p{L})(?:ủy|uỷ) khuất(?!\p{L})", "委屈 → ấm ức / tủi thân / oan ức / thiệt thòi theo cảnh, không ủy khuất"),
    pair("为什么", Some("为了什么"), r"(?<!\p{L})vì cái gì(?!\p{L})", "为什么 → tại sao / vì sao, không vì cái gì"),
    RawPairRule { advisory: true, ..pair("[我他她]叫|名叫", None, r"(?<!\p{L})(?:ta|tôi|hắn|nàng|cô|y) gọi là(?!\p{L})", "我叫 X (tự giới thiệu) → tên là X, không gọi là X") },
    // Thẩm định 2026-11: họ nhà chồng ở cổ đại, cụm 倒吸凉气, tên sách 《》 (chỉ cảnh báo; tiêu đề chương được bỏ 《》).
    // Bảng chống convert P1 (thẩm định 2026-11): 把/将, 说起来, 德行, 话音未落, 三五, 半点, 好处… (luật cứng / cảnh báo).
    RawPairRule { advisory: true, ..pair("[把将]", Some("把握|把手|把守|把柄|一把|将军|将领|即将|将要|将近|将来|大将|将士"), r"(?<!\p{L})đem(?!\s+(?:lòng|lại|đến|tới|theo|về|đi|ra|cho|so)(?!\p{L}))", "把 / 将 + tân ngữ + động từ → đưa động từ lên trước (将A交给B → giao A cho B), không đem X + động từ") },
    pair("说起来|话说(?!回来)", Some("说回来"), r"nói đi cũng phải nói lại", "说起来 / 话说 → nhắc mới nhớ / mà này, không nói đi cũng phải nói lại"),
    RawPairRule { advisory: true, ..pair("还别说|别说，", None, r"(?<!\p{L})đừng nói(?!\p{L})", "还别说 → phải công nhận / nói thật chứ, không đừng nói") },
    pair("[副个那这]德行", None, r"đức hạnh", "那德行 (chê) → cái nết / cái bộ dạng ấy, không đức hạnh"),
    pair("看不上", None, r"chướng mắt", "看不上 → không coi ra gì / chẳng thèm để mắt, không chướng mắt"),
    pair("话音未落", None, r"(?<!\p{L})dứt lời(?!\p{L})", "话音未落 → lời còn chưa dứt, … đã …, không dứt lời"),
    RawPairRule { advisory: true, ..pair("分别", Some("区分|分辨"), r"phân biệt", "分别 (lần lượt) → lần lượt / mỗi … một, không phân biệt") },
    pair("三五", Some("三年"), r"(?<!dăm )(?<!\p{L})ba năm(?!\p{L})", "三五 / 三五十 → dăm ba / dăm ba chục, không ba năm / ba năm mươi"),
    pair("生生", None, r"ngạnh sinh", "硬生生 → đứng yên hứng / tay không / ngay tại chỗ, không ngạnh sinh"),
    pair("半点", None, r"nửa điểm", "半点 → chút nào / mảy may, không nửa điểm"),
    pair("另一边|另一头", None, r"một bên khác|một diễn biến khác", "另一边 (chuyển cảnh) → Bên kia / Còn ở …, không Ở một bên khác"),
    pair("好处", None, r"(?<!\p{L})chỗ tốt(?!\p{L})", "好处 → lợi lộc / quà / cái lợi, không chỗ tốt"),
    RawPairRule { advisory: true, ..pair("什么叫", None, r"thế nào (?:là )?gọi là", "什么叫 X (khoe) → đây mới gọi là X, không thế nào gọi là") },
    pair("女玩家", None, r"nữ người chơi", "女玩家 → người chơi nữ, không nữ người chơi"),
    RawPairRule { advisory: true, ..pair("穿越者|穿越到|穿越了|穿越过来", None, r"xuyên qua", "穿越 → xuyên không, không xuyên qua") },
    pair("接风", None, r"đón gió", "接风 → tiệc tẩy trần / mở tiệc đón, không đón gió"),
    pair("横肉", None, r"thịt ngang", "横肉 → mặt bặm trợn, không thịt ngang"),
    pair("成了?气候", None, r"khí hậu", "成气候 → thành thế lớn / làm nên chuyện, không thành khí hậu"),
    pair("关门弟子", None, r"đệ tử đóng cửa", "关门弟子 → đệ tử quan môn / đệ tử cuối cùng, không đệ tử đóng cửa"),
    pair("一倍有余", None, r"một lần dư", "一倍有余 → hơn gấp đôi, không một lần dư"),
    pair("何曾", None, r"từng bao giờ", "何曾 → đã bao giờ … đâu, không từng bao giờ"),
    pair("青色", None, r"thanh sắc", "青色 → xanh, không thanh sắc"),
    RawPairRule { out_flags: "u", ..pair("啧", None, r#"(?:^|[“"'(—]|[.!?…]\s+)Tặc(?=[\s,.!?…])"#, "啧 / 啧啧 → Chậc / Chậc chậc, không Tặc tặc") },
    pair("坊市", None, r"(?<!\p{L})phương thị(?!\p{L})", "坊市 → phường thị, không phương thị"),
    pair("公爹", None, r"(?<!\p{L})công (?:điệp|đa)(?!\p{L})", "公爹 → công công, không công điệp / công đa"),
    pair("公婆", None, r"(?<!\p{L})công bà(?!\p{L})(?! bà(?!\p{L}))", "公婆 → công công bà bà, không công bà"),
    pair("倒[吸抽]了?一?口[凉冷]气", None, r"(?<!\p{L})hít sâu (?:vào )?(?:một )?(?:hơi|ngụm) khí lạnh(?!\p{L})", "倒吸一口凉气 → hít một hơi khí lạnh, không hít sâu"),
    RawPairRule { advisory: true, ..pair("《", Some("^第.{1,12}[章回节卷]"), r"^[^《]*$", "Raw có 《》 → giữ 《》 trong bản dịch, không đổi “” hay bỏ ngoặc") },
];

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RawPairIssue {
    /// Chỉ số 0-based của nhãn [[n]].
    pub paragraph: usize,
    pub message: String,
    pub advisory: bool,
}

struct CompiledPair {
    raw: fancy_regex::Regex,
    unless: Option<fancy_regex::Regex>,
    out: fancy_regex::Regex,
    rule: RawPairRule,
}

fn compiled_pairs() -> &'static [CompiledPair] {
    static PAIRS: std::sync::OnceLock<Vec<CompiledPair>> = std::sync::OnceLock::new();
    PAIRS.get_or_init(|| {
        let build = |pattern: &str, flags: &str| fancy_regex::Regex::new(&js_regex_to_rust(pattern, flags)).ok();
        RAW_PAIR_RULES
            .iter()
            .filter_map(|rule| {
                Some(CompiledPair {
                    raw: build(rule.raw, "u")?,
                    unless: match rule.unless {
                        Some(pattern) => Some(build(pattern, "u")?),
                        None => None,
                    },
                    out: build(rule.out, rule.out_flags)?,
                    rule: *rule,
                })
            })
            .collect()
    })
}

/// Port `checkRawPairViolations`: bẫy đồng âm theo từng cặp đoạn raw / bản dịch.
pub fn raw_pair_issues(raw: &[String], translated: &[Option<String>]) -> Vec<RawPairIssue> {
    let found = |regex: &fancy_regex::Regex, text: &str| regex.is_match(text).unwrap_or(false);
    let mut issues = Vec::new();
    for (paragraph, (source, text)) in raw.iter().zip(translated).enumerate() {
        let Some(text) = text.as_deref().filter(|text| !text.is_empty()) else { continue };
        for pair in compiled_pairs() {
            if found(&pair.raw, source) && !pair.unless.as_ref().is_some_and(|unless| found(unless, source)) && found(&pair.out, text) {
                issues.push(RawPairIssue { paragraph, message: pair.rule.message.to_string(), advisory: pair.rule.advisory });
            }
        }
    }
    issues
}

/// Họ hàng trong truyện cổ đại (bảng "Họ hàng" của base cổ đại): (chữ Hán trong raw, khoá đại diện, từ hiện đại
/// cấm, cách dịch đúng). Chỉ phía Rust (không nằm trong bộ rule golden với qt-web). Model lúc theo bảng lúc không
/// (thoi-mo-toi-tay-chau: 舅舅 lúc "cữu cữu" lúc "cậu") vì bảng nằm sâu trong prompt.
const KINSHIP_RULES: &[(&[&str], &str, &str)] = &[
    (&["舅舅", "舅父", "阿舅"], "cậu", "`舅舅` / `舅父` → `cữu cữu` / `cữu phụ`"),
    (&["舅母", "舅妈"], "mợ", "`舅母` / `舅妈` → `cữu mẫu`"),
    (&["姨母", "姨妈"], "dì", "`姨母` / `姨妈` → `di mẫu`"),
    (&["婶婶", "婶子", "婶娘"], "thím", "`婶婶` / `婶子` / `婶娘` → `thẩm thẩm` / `thẩm tử` / `thẩm nương`"),
    (&["姑父", "姑丈", "姨父", "姨丈"], "dượng", "`姑父` / `姑丈` → `cô phụ` / `cô trượng`, `姨父` / `姨丈` → `di phụ` / `di trượng`"),
];

/// Truyện cổ đại: đoạn raw có danh xưng họ hàng (舅舅…) mà đoạn dịch dùng từ hiện đại (cậu…) — lỗi cứng, vào soát.
/// Hiện đại / hỗn hợp không xét (cậu, mợ là đúng ở cảnh hiện đại). Glossary của truyện chốt khoá đó bằng chính từ
/// hiện đại (舅舅 → cậu) thì theo glossary. Trả (đoạn 0-based, thông báo).
pub fn kinship_issues(
    raw: &[String],
    translated: &[Option<String>],
    setting: GenreSetting,
    glossary: &crate::story::Glossary,
) -> Vec<(usize, String)> {
    if setting != GenreSetting::Ancient {
        return vec![];
    }
    static WORDS: std::sync::OnceLock<Vec<fancy_regex::Regex>> = std::sync::OnceLock::new();
    let words = WORDS.get_or_init(|| {
        KINSHIP_RULES
            .iter()
            .map(|(_, word, _)| fancy_regex::Regex::new(&format!(r"(?i)(?<!\p{{L}}){word}(?!\p{{L}})")).unwrap())
            .collect()
    });
    let pinned = |keys: &[&str], word: &str| {
        glossary.values().any(|entries| keys.iter().any(|key| entries.get(*key).is_some_and(|target| target.to_lowercase().contains(word))))
    };
    let mut issues = Vec::new();
    for (index, (source, text)) in raw.iter().zip(translated).enumerate() {
        let Some(text) = text.as_deref() else { continue };
        for ((keys, word, right), pattern) in KINSHIP_RULES.iter().zip(words) {
            if keys.iter().any(|key| source.contains(key)) && pattern.is_match(text).unwrap_or(false) && !pinned(keys, word) {
                issues.push((index, format!("Họ hàng cổ đại: {right} (bảng Họ hàng), KHÔNG `{word}`")));
            }
        }
    }
    issues
}

struct CompiledRule {
    regex: fancy_regex::Regex,
    message: String,
}

fn compile(pattern: &str, flags: &str, message: &str) -> Option<CompiledRule> {
    fancy_regex::Regex::new(&js_regex_to_rust(pattern, flags))
        .ok()
        .map(|regex| CompiledRule { regex, message: message.to_string() })
}

pub fn check_violations(text: &str, configured: &[CheckRule], setting: impl Into<crate::story::Speech>) -> Vec<Violation> {
    let speech: crate::story::Speech = setting.into();
    let setting = speech.setting;
    // Rule riêng của truyện > bộ người dùng sửa ở app (file) > bộ cứng lọc theo bối cảnh.
    let mut rules: Vec<CompiledRule> = if configured.is_empty() {
        crate::base::BaseStore::from_env()
            .rules(setting)
            .iter()
            .filter_map(|rule| compile(&rule.pattern, rule.flags.as_deref().unwrap_or(""), &rule.message))
            .collect()
    } else {
        configured
            .iter()
            .filter_map(|rule| compile(&rule.pattern, rule.flags.as_deref().unwrap_or(""), &rule.message))
            .collect()
    };
    if speech.scene {
        // Hỗn hợp tự xưng theo cảnh: `tôi` trong thoại cảnh hiện đại là đúng.
        rules.retain(|rule| rule.message != MIXED_TOI_MESSAGE);
    }
    let configured_patterns: HashSet<&str> = configured.iter().map(|rule| rule.pattern.as_str()).collect();
    rules.extend(
        MANDATORY_RULES
            .iter()
            .filter(|(pattern, _, _)| !configured_patterns.contains(*pattern))
            .filter_map(|(p, f, m)| compile(p, f, m)),
    );
    matches(text, &rules)
}

fn matches(text: &str, rules: &[CompiledRule]) -> Vec<Violation> {
    let mut violations = Vec::new();
    for (index, line) in split_lines(text).enumerate() {
        for rule in rules {
            if rule.regex.is_match(line).unwrap_or(false) {
                violations.push(Violation {
                    line: index + 1,
                    message: rule.message.clone(),
                    text: line.trim().chars().take(120).collect(),
                });
            }
        }
    }
    violations
}

#[cfg(test)]
mod kinship_tests {
    use super::*;
    use crate::story::GenreSetting;

    fn issues(setting: GenreSetting, raw: &str, out: &str, glossary: &crate::story::Glossary) -> Vec<String> {
        kinship_issues(&[raw.to_string()], &[Some(out.to_string())], setting, glossary).into_iter().map(|(_, m)| m).collect()
    }

    #[test]
    fn co_dai_bat_cau_mo_di_thim_duong_khi_raw_la_ho_hang_han_viet() {
        let none = crate::story::Glossary::new();
        let got = issues(GenreSetting::Ancient, "舅舅来了。", "Cậu đến rồi.", &none);
        assert_eq!(got.len(), 1);
        assert!(got[0].contains("cữu cữu") && got[0].contains("cậu"), "{got:?}");
        assert!(issues(GenreSetting::Ancient, "舅舅来了。", "Cữu cữu đến rồi.", &none).is_empty());
        assert_eq!(issues(GenreSetting::Ancient, "舅母笑了。", "Mợ cười.", &none).len(), 1);
        assert_eq!(issues(GenreSetting::Ancient, "姨母说。", "Dì nói.", &none).len(), 1);
        assert_eq!(issues(GenreSetting::Ancient, "婶婶叹气。", "Thím thở dài.", &none).len(), 1);
        assert_eq!(issues(GenreSetting::Ancient, "姑父走了。", "Dượng đi rồi.", &none).len(), 1);
        // Không có chữ họ hàng trong raw đoạn đó: không bắt.
        assert!(issues(GenreSetting::Ancient, "他来了。", "Cậu ấm tới rồi.", &none).is_empty());
        // Hiện đại, hỗn hợp: cậu / mợ là đúng (hoặc không biết cảnh).
        assert!(issues(GenreSetting::Modern, "舅舅来了。", "Cậu đến rồi.", &none).is_empty());
        assert!(issues(GenreSetting::Mixed, "舅舅来了。", "Cậu đến rồi.", &none).is_empty());
    }

    #[test]
    fn glossary_truyen_chot_cau_thi_theo_glossary() {
        let mut glossary = crate::story::Glossary::new();
        glossary.entry("common".to_string()).or_default().insert("舅舅".into(), "cậu".into());
        assert!(issues(GenreSetting::Ancient, "舅舅来了。", "Cậu đến rồi.", &glossary).is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bat_dong_tu_han_viet_dan_tro_tu_viet_tha_biet_hieu() {
        let text = "Hắn đắc được chân truyền.\nKhông để hắn đắc thủ.\nKhông thu hoạch được gì.\nNam nữ có biệt.\nCó biệt hiệu Thiết Chưởng, có biệt xưng.";
        let messages: Vec<String> = check_violations(text, &[], GenreSetting::Ancient)
            .into_iter()
            .map(|v| format!("{}:{}", v.line, v.message))
            .collect();
        assert_eq!(
            messages,
            vec![
                "1:得到 / 深得 → được / nhận được / học được, không \"đắc được\"",
                "2:得手 → thành công / ra tay trót lọt, không \"đắc thủ\"",
                "3:有收获 → thu được / tìm được gì, không \"thu hoạch được\"",
                "4:有别 → hữu biệt / khác biệt, không \"có biệt\"",
            ]
        );
    }

    #[test]
    fn canh_bao_nguoi_ke_theo_ngoi_ke_cua_ho_so() {
        let text = [
            "Tôi cắn môi, chẳng biết nói sao với Lan Lan.",
            "Ta bước về phía phòng khám, tim đập thình thịch.",
            "Người ta nói cô ta là bạn của chúng ta, bọn ta không tin.",
            "Hắn ta gọi ta-xi rồi đi.",
            "“Ta đi đây,” cô nói.",
            "Tôi thầm nghĩ: ta tiêu rồi.",
            "Cuối cùng ta cũng hiểu.",
        ]
        .join("\n");
        let lines = |genre: StoryGenre| -> Vec<String> {
            advisory_violations_for(&text, &genre)
                .into_iter()
                .filter(|v| v.message == NARRATOR_TA_MESSAGE || v.message == NARRATOR_TOI_RULE.2)
                .map(|v| format!("{}:{}", v.line, if v.message == NARRATOR_TA_MESSAGE { "tôi→ta" } else { "ta→tôi" }))
                .collect()
        };
        let modern = StoryGenre { setting: GenreSetting::Modern, ..StoryGenre::default() };
        // Chưa chọn và ngôi một xưng ta: như cũ, bắt `tôi` ở lời kể.
        assert_eq!(lines(modern), vec!["1:tôi→ta"]);
        assert_eq!(lines(StoryGenre { pov: Some(StoryPov::FirstTa), ..modern }), vec!["1:tôi→ta"]);
        // Ngôi ba: bỏ luật người kể.
        assert!(lines(StoryGenre { pov: Some(StoryPov::Third), ..modern }).is_empty());
        // Xưng tôi: bắt ngược `ta` tự xưng ở lời kể; người ta / cô ta / chúng ta / bọn ta / hắn ta / ta-xi, thoại và ý
        // nghĩ có dẫn thì bỏ qua.
        assert_eq!(lines(StoryGenre { pov: Some(StoryPov::FirstToi), ..modern }), vec!["2:ta→tôi", "7:ta→tôi"]);
        // Cổ đại chọn xưng tôi vẫn là ta: không bắt ngược.
        let ancient = StoryGenre { pov: Some(StoryPov::FirstToi), ..StoryGenre::default() };
        assert!(lines(ancient).is_empty());
    }

    #[test]
    fn ten_viet_hoa_lech_y_i_van_la_lech_dau() {
        let mut glossary = crate::story::Glossary::new();
        glossary.entry("names".into()).or_default().insert("八臂".into(), "Bát Tý".into());
        glossary.entry("common".into()).or_default().insert("灵石".into(), "linh thạch".into());
        let raw = vec!["八臂出手了。".to_string(), "灵石不够。".to_string()];
        let out = vec![Some("Bát Tí ra tay rồi.".to_string()), Some("Linh thach không đủ.".to_string())];
        let drifts = glossary_drifts(&raw, &out, &glossary);
        assert_eq!(drifts.len(), 1, "{drifts:?}");
        assert_eq!((drifts[0].found.as_str(), drifts[0].target.as_str()), ("Bát Tí", "Bát Tý"));
    }

    #[test]
    fn thuat_ngu_common_da_chot_ma_ban_dich_khong_dung_thi_canh_bao() {
        let mut glossary = crate::story::Glossary::new();
        let common = glossary.entry("common".into()).or_default();
        common.insert("规培".into(), "đào tạo chuẩn hóa".into());
        common.insert("主刀".into(), "bác sĩ mổ chính".into());
        common.insert("面板".into(), "bảng".into());
        common.insert("关系".into(), "quan hệ".into());
        glossary.entry("names".into()).or_default().insert("主刀医生王".into(), "bác sĩ Vương".into());
        let raw = vec![
            "他还在规培。".to_string(),
            "规培结束了。".to_string(),
            "规培的第三年。".to_string(),
            "主刀医生王来了。".to_string(),
            "打开面板。".to_string(),
            "没关系。".to_string(),
        ];
        let out = vec![
            Some("Hắn vẫn đang đào tạo chuẩn hóa.".to_string()),
            Some("Đợt quy bồi kết thúc rồi.".to_string()),
            Some("Năm thứ ba đào tạo chuẩn hoá.".to_string()),
            Some("Bác sĩ Vương tới.".to_string()),
            Some("Mở giao diện.".to_string()),
            Some("Không sao.".to_string()),
        ];
        // [[2]] viết khác hẳn → báo; [[3]] chỉ lệch dấu (hóa/hoá) → accept lo; [[4]] khoá nằm trong tên dài hơn;
        // 面板 → "bảng" một tiếng, quá ngắn để so; 关系 là từ phổ thông, dịch theo câu.
        assert_eq!(
            common_term_misses(&raw, &out, &glossary),
            vec![(1, "规培".to_string(), "đào tạo chuẩn hóa".to_string())]
        );
    }

    #[test]
    fn bat_ong_ta_ba_ta_trong_boi_canh_co_ke_ca_dau_dong_viet_hoa() {
        let text = "Ông ta vuốt râu.\nBà ta cười lạnh.\nÔng nội hắn đã mất.\nLão bà bà lắc đầu.";
        let lines: Vec<usize> = check_violations(text, &[], GenreSetting::Ancient)
            .into_iter()
            .filter(|v| v.message.starts_with("ông ta/bà ta"))
            .map(|v| v.line)
            .collect();
        assert_eq!(lines, vec![1, 2]);
        // Luật ông ta/bà ta của cổ đại không chạy ở hiện đại (hiện đại có luật lời kể riêng).
        assert!(check_violations("Ông ta cười.", &[], GenreSetting::Modern).iter().all(|v| !v.message.starts_with("ông ta/bà ta")));
    }
}
