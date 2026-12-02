//! Port phần lắp prompt của qt-web/src/lib/ai-translation.ts. Base prompt + suffix đọc từ
//! prompts/prompts.json (do gen-golden.ts sinh) để không bao giờ lệch chữ với web.

use crate::story::{GenreTone, Glossary, StoryConfig, StoryGenre, StringMap};
use indexmap::IndexMap;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::LazyLock;

pub type TranslationGlossary = Glossary;

#[derive(Deserialize)]
struct Prompts {
    /// 9 base đã ghép sẵn ở web theo key `setting/names` — Rust không port logic ghép nên không thể drift.
    bases: IndexMap<String, String>,
    suffix: String,
    /// Mục giọng văn đứng riêng (key = tone), chèn vào base trước "## 1. Đại từ nhân xưng".
    #[serde(default)]
    tones: IndexMap<String, String>,
    /// Ngôi kể (key = pov): cặp [chuỗi cũ, chuỗi mới] thay trên base đã chèn giọng văn (`applyStoryPov` của web).
    #[serde(default)]
    povs: IndexMap<String, Vec<(String, String)>>,
}

static PROMPTS: LazyLock<Prompts> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../prompts/prompts.json"))
        .expect("prompts/prompts.json hỏng — chạy `npm run golden` trong apps/qt-ai-cli")
});
static HAN_PERSON_NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\p{Han}{3,4}$").unwrap());

pub fn base_prompt(genre: &StoryGenre) -> &'static str {
    PROMPTS
        .bases
        .get(&genre.key())
        .map(String::as_str)
        .unwrap_or_else(|| panic!("prompts.json thiếu base cho genre {}", genre.key()))
}

pub fn prompt_suffix() -> &'static str {
    &PROMPTS.suffix
}

/// Mục giọng văn cho `tone` (rỗng với neutral).
pub fn tone_prompt(tone: GenreTone) -> &'static str {
    PROMPTS.tones.get(tone.as_str()).map(String::as_str).unwrap_or("")
}

/// Dòng mở đầu mục đại từ trong mọi base (mixed có thêm " — chọn bảng theo cảnh").
const TONE_ANCHOR: &str = "\n## 1. Đại từ nhân xưng";

/// Chèn mục giọng văn vào base ngay trước "## 1. Đại từ nhân xưng" — cùng vị trí web ghép
/// (`...CORE_PHILOSOPHY, ...TONES[tone], ...setting.pronouns`), nên khớp từng byte với golden. Base người dùng
/// sửa tay mà mất dòng đó thì nối vào cuối; base đã có sẵn mục (dán tay) thì không chèn nữa.
pub fn insert_tone(base: &str, tone: GenreTone) -> String {
    let section = tone_prompt(tone);
    if section.is_empty() {
        return base.to_string();
    }
    let heading = section.lines().next().unwrap_or_default();
    if !heading.is_empty() && base.contains(heading) {
        return base.to_string();
    }
    match base.find(TONE_ANCHOR) {
        Some(at) => format!("{}\n{section}{}", &base[..at], &base[at..]),
        None => format!("{}\n\n{section}", base.trim_end()),
    }
}

/// Áp ngôi kể lên base (sau `insert_tone`, như web ghép xong mới thay): chỉ `first-toi` của truyện hiện đại đổi chữ.
/// Base người dùng sửa mà không còn câu nào thì giữ nguyên.
pub fn apply_pov(base: &str, genre: &StoryGenre) -> String {
    let Some(pov) = genre.effective_pov() else { return base.to_string() };
    let Some(rows) = PROMPTS.povs.get(pov.as_str()) else { return base.to_string() };
    rows.iter().fold(base.to_string(), |text, (from, to)| text.replace(from.as_str(), to))
}

/// Truyện hỗn hợp tự xưng theo cảnh (`StoryGenre::scene_speech`, mặc định của hỗn hợp ở qt-ai): thay đúng các câu
/// "tự xưng `ta` mọi cảnh" của base hỗn hợp (port qt-web, fix a16b87e cho đô thị tu tiên) bằng luật theo cảnh — cảnh
/// hiện đại tự xưng theo quan hệ như base hiện đại. Base người dùng sửa mất câu nào thì câu đó giữ nguyên.
pub const SCENE_SPEECH: &[(&str, &str)] = &[
    (
        "Riêng tự xưng thì cảnh nào cũng vậy: nhân vật tự xưng `ta` trong thoại; có quan hệ thân thì xưng theo quan hệ (vợ chồng, người yêu `anh`–`em`; `cha`/`mẹ`–`con`; `cháu` với bậc ông bà, cô chú); bề dưới nói với bề trên tự xưng theo thân phận (`vãn bối`, `thuộc hạ`, `đệ tử`, ở công sở hiện đại `em`) như mục `Vai vế trong thoại`. KHÔNG dùng `tôi`, `mình` để tự xưng trong thoại.",
        "Tự xưng cũng theo cảnh: cảnh cổ đại tự xưng `ta` trong thoại, bề dưới nói với bề trên tự xưng theo thân phận (`vãn bối`, `thuộc hạ`, `đệ tử`) như mục `Vai vế trong thoại`, KHÔNG `tôi`, `mình`; cảnh hiện đại (phó bản, thành phố, trường học, công ty, bệnh viện, tàu xe…) tự xưng theo quan hệ và tuổi như người Việt nói ngày nay (`tôi`–`anh`/`chị`/`cậu`/`cô`, `em`–`anh`/`chị`, `tớ`–`cậu`, `tao`–`mày`, `cháu`–`bác`, ở công sở `em` với cấp trên), KHÔNG tự xưng `ta` trong thoại cảnh hiện đại trừ khi nhân vật cố ý nói giọng cổ. Có quan hệ thân thì xưng theo quan hệ ở mọi cảnh (vợ chồng, người yêu `anh`–`em`; `cha`/`mẹ`–`con`; `cháu` với bậc ông bà, cô chú).",
    ),
    (
        "| 我          | **ta** (lời kể ngôi một và trong thoại, cảnh hiện đại cũng vậy); theo quan hệ khi có (anh, em, cha, mẹ, con, cháu) | tôi, mình |",
        "| 我          | **ta** (lời kể ngôi một); trong thoại theo quan hệ (tôi, anh, em, tớ, tao) | tôi, mình trong lời kể; ta trong thoại |",
    ),
    (
        "| 我们        | **chúng ta** / **bọn ta** | chúng tôi, bọn tôi |",
        "| 我们        | **chúng tôi** / **chúng ta** / **bọn tôi** | bọn ta |",
    ),
    (
        "Câu `心想：我…` / `暗道：我…` nằm ngoài ngoặc kép tự xưng `ta` ở mọi cảnh.",
        "Câu `心想：我…` / `暗道：我…` nằm ngoài ngoặc kép tự xưng `ta` ở cảnh cổ đại, `mình` ở cảnh hiện đại.",
    ),
    (
        "tự xưng ta hoặc theo quan hệ, gọi cậu/anh/cô trong thoại), không lẫn `ngươi`/`nàng` vào cảnh hiện đại; không còn `tôi`/`mình` tự xưng trong thoại ở bất kỳ cảnh nào;",
        "tự xưng theo quan hệ (tôi, em, tớ…), gọi cậu/anh/cô trong thoại), không lẫn `ngươi`/`nàng` vào cảnh hiện đại; không để `ta` tự xưng trong thoại cảnh hiện đại, không để `tôi`/`mình` tự xưng trong thoại cảnh cổ đại;",
    ),
];

/// Áp `SCENE_SPEECH` khi truyện hỗn hợp chọn tự xưng theo cảnh; truyện khác giữ nguyên.
pub fn apply_scene_speech(prompt: &str, genre: &StoryGenre) -> String {
    if !genre.scene_speech() {
        return prompt.to_string();
    }
    SCENE_SPEECH.iter().fold(prompt.to_string(), |text, (from, to)| text.replace(from, to))
}

/// `JSON.stringify(value, null, 2)` — cần feature `preserve_order` của serde_json để giữ thứ tự key.
pub fn json_pretty<T: Serialize>(value: &T) -> String {
    serde_json::to_string_pretty(value).expect("giá trị luôn serialize được")
}

fn non_empty_record(value: &StringMap) -> Option<StringMap> {
    let entries: StringMap = value
        .iter()
        .filter(|(source, target)| !source.trim().is_empty() && !target.trim().is_empty())
        .map(|(source, target)| (source.clone(), target.clone()))
        .collect();
    (!entries.is_empty()).then_some(entries)
}

pub fn merge_story_glossary(workspace: &TranslationGlossary, story: Option<&StoryConfig>) -> TranslationGlossary {
    let Some(story) = story else { return workspace.clone() };
    let mut merged = workspace.clone();
    for (key, entries) in &story.glossary {
        if let Some(normalized) = non_empty_record(entries) {
            let group = merged.entry(key.clone()).or_default();
            for (source, target) in normalized {
                group.insert(source, target); // key có sẵn giữ vị trí, key mới nối cuối — như spread của JS
            }
        }
    }
    merged
}

/// Entry "có mặt trong chương": nguyên văn, hoặc tên người 3–4 chữ Hán ở dạng bỏ họ.
pub fn glossary_entry_matches_source(source: &str, text: &str) -> bool {
    if text.contains(source) {
        return true;
    }
    // Cặp xưng hô `甲→乙`: chương chạm tới khi có mặt ít nhất một bên.
    let sides = crate::story::addressing_sides(source);
    if sides.len() > 1 {
        return sides.iter().any(|side| glossary_entry_matches_source(side, text));
    }
    // Tên có `·` (曼斯·龙德施泰特): raw hay chỉ viết một đoạn tên — đoạn ≥2 chữ có trong raw là chạm tới.
    if source.contains('·') {
        return source.split('·').any(|part| part.chars().count() >= 2 && text.contains(part));
    }
    if !HAN_PERSON_NAME.is_match(source) {
        return false;
    }
    let chars: Vec<char> = source.chars().collect();
    let without_surname: String = chars[1..].iter().collect();
    if text.contains(&without_surname) {
        return true;
    }
    chars.len() == 4 && text.contains(&chars[2..].iter().collect::<String>())
}

/// Chỉ giữ entry chương chạm tới; `signature_phrases` giữ nguyên; nhóm rỗng bị bỏ.
pub fn filter_glossary_for_source(glossary: &TranslationGlossary, source_text: &str) -> TranslationGlossary {
    glossary
        .iter()
        .filter_map(|(group, entries)| {
            if group == "signature_phrases" {
                return Some((group.clone(), entries.clone()));
            }
            let kept: StringMap = entries
                .iter()
                .filter(|(source, _)| glossary_entry_matches_source(source, source_text))
                .map(|(source, target)| (source.clone(), target.clone()))
                .collect();
            (!kept.is_empty()).then(|| (group.clone(), kept))
        })
        .collect()
}

pub fn build_system_prompt(
    workspace: &TranslationGlossary,
    story: Option<&StoryConfig>,
    source_text: Option<&str>,
) -> String {
    let merged = merge_story_glossary(workspace, story);
    let glossary = match source_text {
        Some(source) => filter_glossary_for_source(&merged, source),
        None => merged,
    };
    let addressing_note = if glossary.get("addressing").is_some_and(|group| !group.is_empty()) {
        "\nNhóm `addressing`: `甲→乙: X–Y` nghĩa là trong thoại 甲 tự xưng X và gọi 乙 là Y (đã chốt ở chương trước, giữ y hệt; cặp ngược `乙→甲` có mục riêng).\n"
    } else {
        ""
    };
    let glossary_section = if glossary.is_empty() {
        String::new()
    } else {
        format!(
            "\n# Từ điển riêng của truyện\n\nCác mục này được ưu tiên và phải dùng nhất quán:\n\n{}\n{addressing_note}",
            json_pretty(&glossary)
        )
    };
    let story_context = match story {
        Some(s) if !s.name.is_empty() || !s.protagonist.is_empty() || !s.summary.is_empty() => {
            let mut context = serde_json::Map::new();
            for (key, value) in [("name", &s.name), ("protagonist", &s.protagonist), ("summary", &s.summary)] {
                if !value.is_empty() {
                    context.insert(key.to_string(), Value::String(value.clone()));
                }
            }
            format!("\n# Thông tin truyện\n\n{}\n", json_pretty(&context))
        }
        _ => String::new(),
    };
    let style_section = match story {
        Some(s)
            if !s.style.voice.is_empty()
                || !s.style.tone_rules.is_empty()
                || !s.style.signature_phrases.is_empty()
                || !s.style.avoid.is_empty() =>
        {
            let style = serde_json::json!({
                "voice": s.style.voice,
                "tone_rules": s.style.tone_rules,
                "signature_phrases": s.style.signature_phrases,
                "avoid": s.style.avoid,
            });
            format!(
                "\n# Style đặc thù của truyện\n\nStyle chỉ điều chỉnh từ vựng, xưng hô và register trong giới hạn trung thành; không được thêm hoặc bớt nội dung.\n\n{}\n",
                json_pretty(&style)
            )
        }
        _ => String::new(),
    };
    let default_genre = StoryGenre::default();
    // Prompt riêng của truyện > base người dùng sửa ở app (file) > bản cứng trong binary.
    // Prompt riêng của truyện là toàn bộ ý người dùng → không chèn mục giọng.
    let base = match story.map(|s| s.custom_prompt.trim()).filter(|custom| !custom.is_empty()) {
        Some(custom) => custom.to_string(),
        None => {
            let genre = story.map(|s| &s.genre).unwrap_or(&default_genre);
            apply_pov(&insert_tone(&crate::base::BaseStore::from_env().prompt(genre), genre.tone), genre)
        }
    };
    format!("{base}{story_context}{glossary_section}{style_section}{}", prompt_suffix())
}

/// Prompt chương tách đôi: `rules` (luật — y hệt giữa các chương của một truyện) + `chapter` (phần riêng của
/// chương). Prompt đầy đủ = `rules` + `chapter`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChapterPrompt {
    pub rules: String,
    pub chapter: String,
}

/// Prompt dịch một chương của qt-ai, xếp phần TĨNH trước phần ĐỘNG để đoạn đầu giống hệt nhau giữa các
/// chương của một truyện (nhà cung cấp cache được): base + thông tin truyện + style + luật xưng hô, rồi mới
/// tới từ điển lọc theo chương, thành ngữ có trong chương (bảng thành ngữ, `idioms`), bảng tra của luật lọc theo
/// chương (`lookup_tables`), nhân vật có mặt và cặp xưng hô hiệu lực (theo mốc trong cast.json), cuối cùng
/// là suffix. `build_system_prompt` (port web) không đổi: gọi nó với từ điển rỗng để lấy phần tĩnh.
pub fn build_chapter_prompt(
    workspace: &TranslationGlossary,
    story: &StoryConfig,
    cast: &crate::cast::Cast,
    chapter_id: &str,
    source_text: &str,
) -> String {
    let parts = build_chapter_prompt_parts(workspace, story, cast, chapter_id, source_text);
    parts.rules + &parts.chapter
}

/// Như `build_chapter_prompt`, tách luật và phần riêng của chương.
pub fn build_chapter_prompt_parts(
    workspace: &TranslationGlossary,
    story: &StoryConfig,
    cast: &crate::cast::Cast,
    chapter_id: &str,
    source_text: &str,
) -> ChapterPrompt {
    let mut merged = merge_story_glossary(workspace, Some(story));
    let empty = StringMap::new();
    // Bí danh trong bảng nhân vật: raw có 朱微娖 thì 朱媺娖 tính là có mặt (cặp, mốc, giới áp luôn).
    let (presence, alias_notes) = crate::cast::with_aliases(source_text, cast);
    let pairs = crate::cast::chapter_addressing(
        &crate::cast::effective_addressing(merged.get("addressing").unwrap_or(&empty), cast, chapter_id),
        &presence,
    );
    let present = crate::cast::present_characters(merged.get("names").unwrap_or(&empty), cast, &presence);
    let alias_section = if alias_notes.is_empty() {
        String::new()
    } else {
        let names = merged.get("names").unwrap_or(&empty);
        let notes: Vec<String> = alias_notes
            .iter()
            .map(|(alias, name)| match names.get(name).map(|viet| viet.trim()).filter(|viet| !viet.is_empty()) {
                Some(viet) => format!("{alias} = {name} ({viet})"),
                None => format!("{alias} = {name}"),
            })
            .collect();
        format!(
            "\nBí danh trong chương (cùng một người — dịch theo tên chính, dùng đúng cặp xưng hô của người đó): {}\n",
            notes.join("; ")
        )
    };
    let setting = &story.genre;
    // Hỗn hợp: cặp còn tự xưng `tôi` xét trước — khối thân mật/quan hệ mới có nhánh "giữ cặp cũ" sẽ giữ luôn `tôi`.
    let legacy = crate::cast::legacy_self_pairs(&pairs, cast, setting, &[]);
    let mut reviews: Vec<crate::cast::PairReview> = crate::cast::pairs_to_review(&pairs, cast, source_text)
        .into_iter()
        .filter(|review| !legacy.iter().any(|l| (l.a == review.a && l.b == review.b) || (l.a == review.b && l.b == review.a)))
        .collect();
    reviews.extend(legacy);
    let since = crate::cast::addressing_since(&pairs, cast, &story.auto_glossary_log, chapter_id);

    merged.shift_remove("addressing");
    let glossary_keys: Vec<&str> = merged.values().flat_map(|entries| entries.keys().map(String::as_str)).collect();
    let idioms = crate::idioms::idioms_for_source(&crate::base::BaseStore::from_env().idioms(), source_text, &glossary_keys);
    let idiom_section = crate::idioms::prompt_section(&idioms);
    let mut glossary = filter_glossary_for_source(&merged, source_text);
    let ambiguous = take_common_word_entries(&mut glossary);
    glossary.retain(|_, entries| !entries.is_empty());
    let glossary_section = if glossary.is_empty() {
        String::new()
    } else {
        format!(
            "\n# Từ điển riêng của truyện\n\nTừ điển BẮT BUỘC: raw có khoá nào thì bản dịch dùng đúng target đó (chính tả, hoa/thường, trật tự từ); không tự sửa âm kể cả khi cho là sai. Mỗi dòng `khoá → target`.\n\n{}",
            glossary_lines(&glossary)
        )
    };
    let glossary_section = glossary_section + &common_word_section(&ambiguous);

    let mut bare = story.clone();
    bare.glossary.clear();
    let fixed = build_system_prompt(&TranslationGlossary::new(), Some(&bare), Some(source_text));
    let fixed = apply_scene_speech(&fixed, &story.genre);
    let fixed = fixed.strip_suffix(prompt_suffix()).unwrap_or(&fixed);
    let split = crate::lookup_tables::split(fixed);
    let (rules, thinking) = take_section(&split.rules, THINKING_HEADING);
    ChapterPrompt {
        rules: format!("{rules}{}", crate::cast::addressing_rules_section(setting)),
        chapter: format!(
            "{}{glossary_section}{idiom_section}{}{}{alias_section}{}",
            thinking.map(|section| format!("\n{section}")).unwrap_or_default(),
            crate::lookup_tables::chapter_section(&split.tables, source_text),
            crate::cast::chapter_addressing_section(&present, &pairs, &since, &reviews, setting, chapter_id),
            prompt_suffix()
        ),
    }
}

/// Mục bắt model nghĩ từng đoạn trước khi dịch (ai nói với ai, xưng hô thế nào, chỗ dễ convert…). Đặt ở phần riêng
/// của chương chứ không ở luật: lượt agy chỉ đọc luật một lần, A/B Vô Hạn 2026-12-02 chương 2–4 của lượt chỉ nghĩ
/// 3,5–5k token (đọc cả prompt mỗi chương: 9–17k) và sai cặp xưng hô đã chốt.
pub const THINKING_HEADING: &str = "# Suy nghĩ trước khi dịch\n";

/// Rút mục level 1 bắt đầu bằng `heading` (tới mục `# ` kế tiếp) khỏi `text`; không có thì giữ nguyên.
pub fn take_section(text: &str, heading: &str) -> (String, Option<String>) {
    let start = if text.starts_with(heading) {
        0
    } else {
        match text.find(&format!("\n{heading}")) {
            Some(at) => at + 1,
            None => return (text.to_string(), None),
        }
    };
    let end = text[start + heading.len()..].find("\n# ").map_or(text.len(), |at| start + heading.len() + at + 1);
    (format!("{}{}", &text[..start], &text[end..]), Some(text[start..end].to_string()))
}

/// Tên nhóm glossary trong prompt; nhóm lạ (người dùng tự thêm) giữ nguyên khoá.
fn glossary_group_label(group: &str) -> &str {
    match group {
        "names" => "Tên nhân vật",
        "places" => "Địa danh",
        "items" => "Vật phẩm",
        "creatures" => "Sinh vật",
        "skills" => "Công pháp, kỹ năng",
        "common" => "Thuật ngữ",
        "signature_phrases" => "Câu cửa miệng",
        other => other,
    }
}

/// Mỗi mục một dòng `khoá → target` dưới tiêu đề nhóm: JSON thụt lề tốn khoảng 1/3 khối cho ngoặc, nháy và thụt
/// đầu dòng (Kiếm Lai ch.700: 19,9k → 13,2k ký tự) mà model không cần.
fn glossary_lines(glossary: &TranslationGlossary) -> String {
    let mut text = String::new();
    for (group, entries) in glossary.iter().filter(|(_, entries)| !entries.is_empty()) {
        text.push_str(&format!("## {}\n", glossary_group_label(group)));
        for (key, target) in entries {
            text.push_str(&format!("{key} → {target}\n"));
        }
        text.push('\n');
    }
    text
}

/// Rút khỏi glossary chương các mục có khoá là từ thường của tiếng Trung (阳光, 努力, 十八 — danh sách IDF của
/// `term_hints`). Không chặn lúc học vì tên thật vẫn trùng từ thường (曹操, 长安, nhân vật 十八); chỉ không ép
/// "BẮT BUỘC": khối riêng dặn model chỉ dùng target khi raw dùng khoá làm tên riêng / từ khoá. Bỏ qua
/// `signature_phrases` (câu cửa miệng). Trả (khoá, target) theo thứ tự nhóm.
fn take_common_word_entries(glossary: &mut TranslationGlossary) -> Vec<(String, String)> {
    let mut taken = Vec::new();
    for (group, entries) in glossary.iter_mut() {
        if group == "signature_phrases" {
            continue;
        }
        let keys: Vec<String> = entries.keys().filter(|key| crate::term_hints::is_common_word(key.trim())).cloned().collect();
        for key in keys {
            if let Some(target) = entries.shift_remove(&key) {
                taken.push((key, target));
            }
        }
    }
    taken
}

fn common_word_section(entries: &[(String, String)]) -> String {
    if entries.is_empty() {
        return String::new();
    }
    let lines: Vec<String> = entries.iter().map(|(key, target)| format!("- {key} → {target}")).collect();
    format!(
        "\n# Mục từ điển trùng từ thường\n\nCác khoá dưới đây vừa là tên riêng / từ khoá của truyện vừa là từ thường trong tiếng Trung. Xét từng câu: raw dùng khoá làm tên riêng hoặc từ khoá (gọi tên nhân vật, con vật, tên chiêu, tên kỹ năng, chữ nằm trong 【】) thì dịch đúng target; raw dùng nghĩa thường (như 阳光 là ánh nắng, 努力 là cố gắng, 十八 là số mười tám) thì dịch theo câu, viết thường, KHÔNG dùng target.\n\n{}\n",
        lines.join("\n")
    )
}

/// Prompt chương kèm ghi chú riêng của chương (gợi ý loạt tiêu đề…), đặt ngay trước lời dặn dịch cuối.
pub fn with_chapter_note(system: String, note: &str) -> String {
    if note.is_empty() {
        return system;
    }
    match system.strip_suffix(prompt_suffix()) {
        Some(head) => format!("{head}{note}{}", prompt_suffix()),
        None => format!("{system}{note}"),
    }
}

/// Nhân vật có mặt chưa có cặp xưng hô với ai trong chương — cho lời dặn khai glossary (agy và API).
pub fn chapter_unpaired(
    workspace: &TranslationGlossary,
    story: &StoryConfig,
    cast: &crate::cast::Cast,
    chapter_id: &str,
    source_text: &str,
) -> Vec<(String, String)> {
    let merged = merge_story_glossary(workspace, Some(story));
    let empty = StringMap::new();
    let pairs = crate::cast::chapter_addressing(
        &crate::cast::effective_addressing(merged.get("addressing").unwrap_or(&empty), cast, chapter_id),
        source_text,
    );
    crate::cast::unpaired_present(merged.get("names").unwrap_or(&empty), &pairs, source_text)
}

/// Dòng nêu đích danh nhân vật chưa có cặp; rỗng khi không có ai.
pub fn unpaired_line(unpaired: &[(String, String)]) -> String {
    if unpaired.is_empty() {
        return String::new();
    }
    let list: Vec<String> = unpaired.iter().map(|(han, viet)| format!("{han} ({viet})")).collect();
    format!(
        "Nhân vật có mặt chưa có cặp xưng hô với ai trong chương: {}\nAi trong số này nói chuyện trực tiếp với người khác trong chương thì khai cặp cho đôi đó, mỗi chiều một mục, đúng như bạn vừa dịch.",
        list.join(", ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::{GenreNames, GenreSetting};

    #[test]
    fn scene_speech_moi_cau_goc_co_dung_mot_lan_trong_base_hon_hop() {
        for names in [GenreNames::Han, GenreNames::Foreign, GenreNames::Mixed] {
            let genre = StoryGenre { setting: GenreSetting::Mixed, names, ..StoryGenre::default() };
            let base = base_prompt(&genre);
            for (from, _) in SCENE_SPEECH {
                assert_eq!(base.matches(from).count(), 1, "{}: {from}", genre.key());
            }
        }
    }

    #[test]
    fn insert_tone_truoc_dai_tu_hoac_cuoi_base_khong_chen_hai_lan() {
        assert_eq!(insert_tone("A\n\n---\n\n## 1. Đại từ nhân xưng\n\nB", GenreTone::Neutral), "A\n\n---\n\n## 1. Đại từ nhân xưng\n\nB");
        let section = tone_prompt(GenreTone::Romance);
        assert!(section.starts_with("## Giọng văn: ngôn tình") && section.ends_with("---\n"));
        let with = insert_tone("A\n\n---\n\n## 1. Đại từ nhân xưng\n\nB", GenreTone::Romance);
        assert_eq!(with, format!("A\n\n---\n\n{section}\n## 1. Đại từ nhân xưng\n\nB"));
        // Base mixed: dòng đại từ có đuôi " — chọn bảng theo cảnh" vẫn là neo.
        assert!(insert_tone("X\n## 1. Đại từ nhân xưng — chọn bảng theo cảnh\nY", GenreTone::Romance).starts_with("X\n## Giọng văn"));
        // Base sửa tay mất dòng neo → nối cuối.
        assert_eq!(insert_tone("Prompt tự viết\n", GenreTone::Romance), format!("Prompt tự viết\n\n{section}"));
        // Đã có mục (dán tay) → giữ nguyên.
        assert_eq!(insert_tone(&with, GenreTone::Romance), with);
        for tone in [GenreTone::Romance, GenreTone::Witty, GenreTone::Punchy, GenreTone::Lyrical, GenreTone::Erotic, GenreTone::Youth] {
            let section = tone_prompt(tone);
            assert!(section.starts_with("## Giọng văn: "), "{tone:?}");
            assert!(section.contains("Xưng hô là ranh giới cứng của mục này"), "{tone:?}");
        }
        assert_eq!(tone_prompt(GenreTone::Neutral), "");
    }

    #[test]
    fn base_prompt_co_du_9_genre_va_khac_nhau() {
        let mut seen = std::collections::HashSet::new();
        for setting in [GenreSetting::Ancient, GenreSetting::Modern, GenreSetting::Mixed] {
            for names in [GenreNames::Han, GenreNames::Foreign, GenreNames::Mixed] {
                let base = base_prompt(&StoryGenre { setting, names, ..StoryGenre::default() });
                assert!(base.len() > 5000, "{setting:?}/{names:?}");
                assert!(seen.insert(base), "trùng base {setting:?}/{names:?}");
            }
        }
        assert_eq!(seen.len(), 9);
        assert!(base_prompt(&StoryGenre::default()).contains("| 我          | **ta**"));
        let modern = StoryGenre { setting: GenreSetting::Modern, names: GenreNames::Han, ..StoryGenre::default() };
        // Hiện đại: người kể ngôi một vẫn tự xưng `ta`, chỉ khác cổ đại ở phần thoại theo quan hệ.
        assert!(base_prompt(&modern).contains("| 我          | **ta** (lời kể ngôi một)"));
        assert!(!base_prompt(&modern).contains("| 我          | **tôi**"));
    }

    #[test]
    fn apply_pov_first_toi_chi_doi_truyen_hien_dai() {
        use crate::story::StoryPov;
        let modern = StoryGenre { setting: GenreSetting::Modern, names: GenreNames::Mixed, ..StoryGenre::default() };
        let base = base_prompt(&modern);
        let toi = apply_pov(base, &StoryGenre { pov: Some(StoryPov::FirstToi), ..modern });
        assert!(toi.contains("| 我          | **tôi** (lời kể ngôi một: nhân vật chính tự kể)"));
        assert!(!toi.contains("người kể vẫn `ta`") && !toi.contains("hoặc `ta` nếu là người kể"));
        // Mỗi câu thay có đúng một lần trong base hiện đại.
        for (from, _) in &PROMPTS.povs["first-toi"] {
            assert_eq!(base.matches(from.as_str()).count(), 1, "{from}");
        }
        for pov in [None, Some(StoryPov::Third), Some(StoryPov::FirstTa)] {
            assert_eq!(apply_pov(base, &StoryGenre { pov, ..modern }), base, "{pov:?}");
        }
        let mixed = StoryGenre { setting: GenreSetting::Mixed, pov: Some(StoryPov::FirstToi), ..modern };
        assert_eq!(apply_pov(base_prompt(&mixed), &mixed), base_prompt(&mixed), "hỗn hợp: người kể vẫn ta");
        // Base người dùng sửa không còn câu nào → giữ nguyên.
        assert_eq!(apply_pov("Prompt tự viết", &StoryGenre { pov: Some(StoryPov::FirstToi), ..modern }), "Prompt tự viết");
    }
}
