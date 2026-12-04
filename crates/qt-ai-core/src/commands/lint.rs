//! `qt-ai lint <root>`: soát cả truyện đã dịch trước khi xuất bản. Bản dịch chốt từng chương nên không tự thấy lỗi
//! trải nhiều chương — tên lệch dấu giữa các chương, loạt tiêu đề dịch mỗi chương một khung, mục glossary trùng từ
//! thường bị áp cho nghĩa thường (阳光 → "Ánh Dương" cho mọi chữ ánh nắng), lời tác giả lọt vào thân truyện. Chỉ đọc,
//! không sửa gì; báo cáo để người dùng quyết.

use crate::check::{contains_han, fold_vietnamese};
use crate::error::Result;
use crate::paragraphs::paragraphs_of;
use crate::story::natural_chapter_compare;
use crate::story_fs::{load_state, load_story_config, read_raw_chapter, resolve_root, story_paths, ChapterStatus};
use crate::titles::{parse_source_title, series_mask};
use indexmap::IndexMap;
use regex::Regex;
use std::collections::HashSet;
use std::path::Path;
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitleVariantGroup {
    /// Tên đã dịch, phần số thay bằng `#`.
    pub text: String,
    /// Một tiêu đề dịch nguyên văn của nhóm.
    pub example: String,
    pub ids: Vec<String>,
}

/// Loạt tiêu đề raw cùng khuôn (chỉ khác phần số) mà bản dịch có hơn một khung câu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitleSeries {
    pub pattern: String,
    pub variants: Vec<TitleVariantGroup>,
}

/// Mục glossary có khoá trùng từ thường, target viết hoa, mà bản dịch lúc dùng lúc không — chỗ dùng có thể là áp
/// nhầm cho nghĩa thường (hoặc chỗ không dùng là sót tên).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommonWordTerm {
    pub source: String,
    pub target: String,
    /// Số chương raw có khoá.
    pub raw_chapters: usize,
    /// Chương có khoá mà bản dịch có target.
    pub used: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spelling {
    pub text: String,
    pub count: usize,
    pub ids: Vec<String>,
}

/// Thuật ngữ bản dịch dùng nhiều cách (xem `term_drift`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintTermDrift {
    pub source: String,
    /// Target glossary nếu thuật ngữ đã có mục (cách đầu tiên trong `renderings`).
    pub glossary: Option<String>,
    /// (cách dịch, số đoạn), cách chính trước.
    pub renderings: Vec<(String, usize)>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LintReport {
    pub chapters: usize,
    pub han: Vec<String>,
    /// (chương, số đoạn raw, số đoạn bản dịch).
    pub paragraph_mismatch: Vec<(String, usize, usize)>,
    pub straight_quotes: Vec<(String, usize)>,
    pub circled_titles: Vec<String>,
    pub title_series: Vec<TitleSeries>,
    pub common_word_terms: Vec<CommonWordTerm>,
    /// Mỗi nhóm: các cách viết của cùng một tên chỉ khác dấu, nhiều lần nhất trước.
    pub name_variants: Vec<Vec<Spelling>>,
    /// Tên người trong glossary đọc sai họ theo bảng "Họ đọc khác âm thường" của prompt: (khoá, target, âm đúng).
    pub surname_readings: Vec<(String, String, String)>,
    /// Thuật ngữ dịch nhiều kiểu giữa các chương (trôi giữa lượt dịch, glossary không được dùng, lệch hoa/thường).
    pub term_drifts: Vec<LintTermDrift>,
    /// (chương, dòng hoặc tiêu đề gợi ý lời tác giả).
    pub author_notes: Vec<(String, String)>,
    /// (chương, số đoạn kết thúc bằng dấu phẩy).
    pub comma_end: Vec<(String, usize)>,
    /// (chương, số đoạn mở đầu bằng chữ thường).
    pub lowercase_start: Vec<(String, usize)>,
}

static TITLE_PREFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Chương\s+[0-9]+(?:-[0-9]+)?\s*[:：.]?\s*").unwrap());
/// Cụm 2–4 tiếng viết hoa (tên riêng).
static CAPITALIZED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{Lu}\p{Ll}*(?:[ ]\p{Lu}\p{Ll}*){1,3}").unwrap());
static AUTHOR_RAW_TITLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"感言|碎碎念|请假|作者的话|作者有话|后记|通知|公告").unwrap());
static AUTHOR_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:p\.?\s?s\b|tái bút|lời tác giả|tác giả có lời)").unwrap());

const VIET_NUMBER_WORDS: &[&str] = &[
    "một", "mốt", "hai", "ba", "bốn", "tư", "năm", "lăm", "sáu", "bảy", "bẩy", "tám", "chín", "mười", "mươi", "trăm",
    "nghìn", "ngàn", "linh", "lẻ",
];

/// Tên đã dịch với mọi cụm số (chữ số, số chữ Việt, số khoanh tròn) gộp thành `#`.
fn viet_series_mask(name: &str) -> String {
    let mut words: Vec<&str> = Vec::new();
    for word in name.split_whitespace() {
        let bare = word.trim_matches(|c: char| !c.is_alphanumeric());
        let lower = bare.to_lowercase();
        let number = !bare.is_empty()
            && (bare.chars().all(|c| c.is_ascii_digit() || ('①'..='⑳').contains(&c)) || VIET_NUMBER_WORDS.contains(&lower.as_str()));
        if number {
            if words.last() != Some(&"#") {
                words.push("#");
            }
        } else {
            words.push(word);
        }
    }
    words.join(" ")
}

fn fold_name(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(fold_vietnamese)
        .map(|c| if c == 'y' { 'i' } else { c })
        .collect()
}

/// Cụm viết hoa đứng giữa câu (trước nó là chữ thường hoặc dấu phẩy) — đầu câu thì chữ đầu viết hoa do vị trí.
fn mid_sentence_names(paragraph: &str) -> Vec<&str> {
    CAPITALIZED
        .find_iter(paragraph)
        .filter(|found| {
            let before = paragraph[..found.start()].trim_end();
            let after = paragraph[found.end()..].chars().next();
            before.len() < found.start()
                && before.chars().last().is_some_and(|c| c.is_lowercase() || c == ',')
                && !after.is_some_and(char::is_alphanumeric)
        })
        .map(|found| found.as_str())
        .collect()
}

struct Chapter {
    id: String,
    raw: Vec<String>,
    out: Vec<String>,
    out_text: String,
    raw_text: String,
}

pub fn run_lint(root: &Path) -> Result<LintReport> {
    let paths = story_paths(&resolve_root(root));
    let state = load_state(&paths)?;
    let story = load_story_config(&paths)?;
    let mut ids: Vec<&String> =
        state.chapters.iter().filter(|(_, chapter)| chapter.status == ChapterStatus::Done).map(|(id, _)| id).collect();
    ids.sort_by(|a, b| natural_chapter_compare(a, b));
    let mut chapters = Vec::new();
    for id in ids {
        let Ok(out_text) = std::fs::read_to_string(paths.out_dir.join(format!("{id}.txt"))) else { continue };
        let raw_text = read_raw_chapter(&paths, id).unwrap_or_default();
        chapters.push(Chapter {
            id: id.clone(),
            raw: paragraphs_of(&raw_text),
            out: paragraphs_of(&out_text),
            out_text,
            raw_text,
        });
    }

    let mut report = LintReport { chapters: chapters.len(), ..LintReport::default() };
    let mut series: IndexMap<String, IndexMap<String, TitleVariantGroup>> = IndexMap::new();
    for chapter in &chapters {
        let id = chapter.id.clone();
        if contains_han(&chapter.out_text) {
            report.han.push(id.clone());
        }
        if chapter.raw.len() != chapter.out.len() {
            report.paragraph_mismatch.push((id.clone(), chapter.raw.len(), chapter.out.len()));
        }
        let quotes = chapter.out_text.matches('"').count();
        if quotes > 0 {
            report.straight_quotes.push((id.clone(), quotes));
        }
        let title = chapter.out.first().map(String::as_str).unwrap_or_default();
        if title.chars().any(|c| ('①'..='⑳').contains(&c) || ('❶'..='❿').contains(&c)) {
            report.circled_titles.push(id.clone());
        }
        if let Some(source) = chapter.raw.first().and_then(|line| parse_source_title(line)) {
            let pattern = series_mask(&source.name);
            if pattern.contains('#') && pattern.chars().filter(|c| *c != '#').count() >= 2 {
                let name = TITLE_PREFIX.replace(title, "").into_owned();
                let masked = viet_series_mask(&name);
                series
                    .entry(pattern)
                    .or_default()
                    .entry(masked.clone())
                    .or_insert_with(|| TitleVariantGroup { text: masked, example: title.to_string(), ids: vec![] })
                    .ids
                    .push(id.clone());
            }
        }
        let raw_title = chapter.raw.first().map(String::as_str).unwrap_or_default();
        let note = if AUTHOR_RAW_TITLE.is_match(raw_title) {
            Some(format!("raw: {raw_title}"))
        } else {
            // Dòng trong khung hệ thống 【…】 là của truyện (thông báo có mục PS), không phải lời tác giả.
            chapter
                .out
                .iter()
                .skip(1)
                .find(|line| AUTHOR_LINE.is_match(line) && !line.contains('】') && !line.contains('【'))
                .map(|line| line.chars().take(100).collect())
        };
        if let Some(note) = note {
            report.author_notes.push((id.clone(), note));
        }
        let body = || chapter.out.iter().skip(1);
        let commas = body().filter(|line| line.ends_with(',')).count();
        if commas > 0 {
            report.comma_end.push((id.clone(), commas));
        }
        let lower = body().filter(|line| line.chars().next().is_some_and(char::is_lowercase)).count();
        if lower > 0 {
            report.lowercase_start.push((id.clone(), lower));
        }
    }
    report.title_series = series
        .into_iter()
        .filter(|(_, variants)| variants.len() > 1)
        .map(|(pattern, variants)| TitleSeries { pattern, variants: variants.into_values().collect() })
        .collect();

    let groups = story.glossary.iter().filter(|(group, _)| group.as_str() != "addressing" && group.as_str() != "signature_phrases");
    let mut targets: HashSet<String> = HashSet::new();
    for (_, entries) in groups.clone() {
        for (source, target) in entries {
            let (source, target) = (source.trim(), target.trim());
            targets.insert(target.to_string());
            if !crate::term_hints::is_common_word(source) || !target.chars().next().is_some_and(char::is_uppercase) {
                continue;
            }
            let with_key: Vec<&Chapter> = chapters.iter().filter(|chapter| chapter.raw_text.contains(source)).collect();
            let used: Vec<String> =
                with_key.iter().filter(|chapter| chapter.out_text.contains(target)).map(|chapter| chapter.id.clone()).collect();
            if !used.is_empty() && used.len() < with_key.len() {
                report.common_word_terms.push(CommonWordTerm {
                    source: source.to_string(),
                    target: target.to_string(),
                    raw_chapters: with_key.len(),
                    used,
                });
            }
        }
    }

    let rules = crate::surnames::surname_rules(crate::prompt::base_prompt(&story.genre));
    for (source, target) in story.glossary.get("names").into_iter().flatten() {
        if let Some(right) = crate::surnames::fix_name_target(&rules, source.trim(), target.trim()) {
            report.surname_readings.push((source.trim().to_string(), target.trim().to_string(), right));
        }
    }

    report.term_drifts = crate::term_drift::scan_term_drift(&paths, &story)?
        .into_iter()
        .filter(crate::term_drift::worth_reporting)
        .map(|drift| LintTermDrift {
            source: drift.source,
            glossary: drift.glossary,
            renderings: drift.renderings.into_iter().map(|r| (r.text, r.paragraphs)).collect(),
        })
        .collect();

    let mut spellings: IndexMap<String, IndexMap<String, Spelling>> = IndexMap::new();
    for chapter in &chapters {
        for paragraph in chapter.out.iter().skip(1) {
            for name in mid_sentence_names(paragraph) {
                let spelling = spellings
                    .entry(fold_name(name))
                    .or_default()
                    .entry(name.to_string())
                    .or_insert_with(|| Spelling { text: name.to_string(), count: 0, ids: vec![] });
                spelling.count += 1;
                if spelling.ids.last() != Some(&chapter.id) {
                    spelling.ids.push(chapter.id.clone());
                }
            }
        }
    }
    report.name_variants = spellings
        .into_values()
        .filter(|group| group.len() > 1)
        .filter(|group| group.keys().filter(|text| targets.contains(*text)).count() < 2)
        .filter(|group| group.values().map(|s| s.count).sum::<usize>() >= 3)
        .map(|group| {
            let mut list: Vec<Spelling> = group.into_values().collect();
            list.sort_by_key(|spelling| std::cmp::Reverse(spelling.count));
            list
        })
        .collect();
    Ok(report)
}

/// Id chương kiểu `0487_7595415450041713214` (số thứ tự + id nguồn) chỉ hiện phần số thứ tự.
fn short_id(id: &str) -> &str {
    match id.split_once('_') {
        Some((head, _)) if !head.is_empty() && head.chars().all(|c| c.is_ascii_digit()) => head,
        _ => id,
    }
}

fn id_list(ids: &[String]) -> String {
    const MAX: usize = 30;
    let shown: Vec<&str> = ids.iter().take(MAX).map(|id| short_id(id)).collect();
    let more = if ids.len() > MAX { format!(" … (+{})", ids.len() - MAX) } else { String::new() };
    format!("{}{more}", shown.join(", "))
}

fn counted(items: &[(String, usize)]) -> String {
    let ids: Vec<String> =
        items.iter().map(|(id, n)| if *n > 1 { format!("{}×{n}", short_id(id)) } else { short_id(id).to_string() }).collect();
    id_list(&ids)
}

impl LintReport {
    pub fn is_clean(&self) -> bool {
        self.han.is_empty()
            && self.paragraph_mismatch.is_empty()
            && self.straight_quotes.is_empty()
            && self.circled_titles.is_empty()
            && self.title_series.is_empty()
            && self.common_word_terms.is_empty()
            && self.name_variants.is_empty()
            && self.surname_readings.is_empty()
            && self.term_drifts.is_empty()
            && self.author_notes.is_empty()
            && self.comma_end.is_empty()
            && self.lowercase_start.is_empty()
    }

    pub fn to_markdown(&self) -> String {
        let mut out = format!("# Soát trước xuất bản — {} chương đã dịch\n", self.chapters);
        if self.is_clean() {
            out.push_str("\nKhông thấy lỗi nào trong các mục soát.\n");
            return out;
        }
        let mut section = |heading: &str, body: String| {
            if !body.is_empty() {
                out.push_str(&format!("\n## {heading}\n\n{body}\n"));
            }
        };
        if !self.han.is_empty() {
            section("Chữ Hán còn sót", format!("{} chương: {}", self.han.len(), id_list(&self.han)));
        }
        if !self.paragraph_mismatch.is_empty() {
            let lines: Vec<String> =
                self.paragraph_mismatch.iter().map(|(id, raw, out)| format!("- {}: raw {raw} đoạn, bản dịch {out} đoạn", short_id(id))).collect();
            section("Số đoạn lệch raw", lines.join("\n"));
        }
        if !self.straight_quotes.is_empty() {
            section(
                "Ngoặc kép thẳng",
                format!("{} chương còn `\"` (nên là “ ”): {}", self.straight_quotes.len(), counted(&self.straight_quotes)),
            );
        }
        let mut titles = Vec::new();
        if !self.circled_titles.is_empty() {
            titles.push(format!("- Còn số khoanh tròn (①①…): {}", id_list(&self.circled_titles)));
        }
        for series in &self.title_series {
            titles.push(format!("- Loạt `{}` dịch {} khung khác nhau:", series.pattern, series.variants.len()));
            for variant in &series.variants {
                titles.push(format!("  - `{}` — {}", variant.example, id_list(&variant.ids)));
            }
        }
        section("Tiêu đề", titles.join("\n"));
        if !self.common_word_terms.is_empty() {
            let mut lines = vec![
                "Khoá glossary là từ thường của tiếng Trung, bản dịch lúc dùng target lúc không. Chỗ dùng có thể là áp nhầm cho nghĩa thường; chỗ không dùng có thể là sót tên. Mục rác (không phải tên riêng / từ khoá) thì xoá khỏi glossary.".to_string(),
                String::new(),
            ];
            lines.extend(self.common_word_terms.iter().map(|term| {
                format!(
                    "- {} → {}: raw có ở {} chương, bản dịch dùng target ở {}: {}",
                    term.source,
                    term.target,
                    term.raw_chapters,
                    term.used.len(),
                    id_list(&term.used)
                )
            }));
            section("Mục glossary trùng từ thường", lines.join("\n"));
        }
        if !self.name_variants.is_empty() {
            let lines: Vec<String> = self
                .name_variants
                .iter()
                .map(|group| {
                    let parts: Vec<String> =
                        group.iter().map(|s| format!("`{}` ×{} ({})", s.text, s.count, id_list(&s.ids))).collect();
                    format!("- {}", parts.join(" / "))
                })
                .collect();
            section("Tên lệch dấu giữa các chương", lines.join("\n"));
        }
        if !self.surname_readings.is_empty() {
            let mut lines = vec![
                "Bảng \"Họ đọc khác âm thường\" của prompt đọc họ khác âm từ thường (段 Đoàn, không phải Đoạn). Sửa mục glossary rồi dùng Rà thay để sửa các chương đã dịch.".to_string(),
                String::new(),
            ];
            lines.extend(self.surname_readings.iter().map(|(source, target, right)| format!("- {source}: {target} → {right}")));
            section("Họ đọc sai theo bảng họ", lines.join("\n"));
        }
        if !self.term_drifts.is_empty() {
            let mut lines = vec![
                "Thuật ngữ bản dịch dùng nhiều cách — thường do mỗi lượt dịch chọn lại cách dịch khi thuật ngữ chưa có trong glossary, hoặc chương cũ dịch trước khi có mục. `G` là mục glossary (cách đầu tiên là target). Chọn một cách rồi dùng Rà thay để thống nhất.".to_string(),
                String::new(),
            ];
            lines.extend(self.term_drifts.iter().map(|drift| {
                let parts: Vec<String> = drift.renderings.iter().map(|(text, count)| format!("{text} ×{count}")).collect();
                let tag = if drift.glossary.is_some() { "G " } else { "" };
                format!("- {tag}{}: {}", drift.source, parts.join(" / "))
            }));
            section("Thuật ngữ dịch nhiều kiểu", lines.join("\n"));
        }
        if !self.author_notes.is_empty() {
            let lines: Vec<String> = self.author_notes.iter().map(|(id, note)| format!("- {}: {note}", short_id(id))).collect();
            section("Lời tác giả (giữ, đổi tên chương hay bỏ)", lines.join("\n"));
        }
        let mut layout = Vec::new();
        if !self.comma_end.is_empty() {
            let total: usize = self.comma_end.iter().map(|(_, n)| n).sum();
            layout.push(format!("- {total} đoạn kết thúc bằng dấu phẩy ở {} chương: {}", self.comma_end.len(), counted(&self.comma_end)));
        }
        if !self.lowercase_start.is_empty() {
            let total: usize = self.lowercase_start.iter().map(|(_, n)| n).sum();
            layout.push(format!(
                "- {total} đoạn mở đầu bằng chữ thường ở {} chương: {}",
                self.lowercase_start.len(),
                counted(&self.lowercase_start)
            ));
        }
        section("Trình bày", layout.join("\n"));
        out
    }
}
