//! Rà ngược bản dịch đã chốt theo một mục glossary: đoạn raw có khoá mà bản dịch cùng đoạn không có cách dịch
//! hiện tại (mục học muộn, tên tác giả gõ lệch, người dùng vừa đổi bản dịch) → liệt kê; rồi thay một cụm sai
//! bằng cách dịch đúng, CHỈ trong các đoạn raw có khoá. Căn đoạn theo thứ tự dòng không rỗng: chương có số đoạn
//! raw khác bản dịch thì bỏ qua (không đoán).

use crate::error::Result;
use crate::paragraphs::paragraphs_of;
use crate::story_fs::{read_raw_chapter, read_text, write_atomic, StoryPaths};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageHit {
    pub chapter: String,
    /// Chỉ số 0-based của đoạn (nhãn [[n]] − 1).
    pub paragraph: usize,
    pub text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UsageScan {
    pub hits: Vec<UsageHit>,
    /// Chương bỏ qua vì số đoạn raw ≠ bản dịch.
    pub skipped: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Backfill {
    pub chapters: usize,
    pub paragraphs: usize,
    pub occurrences: usize,
    pub skipped: usize,
}

/// Chương đã có bản dịch, theo thứ tự tên file. Chỉ chương còn trong truyện (có raw/<id>.txt — danh sách chương
/// dựng từ raw/): xoá chương xoá raw/ mà giữ out/, bản dịch mồ côi đó không phải chương để rà, tìm hay báo ngắn.
pub fn translated_chapters(paths: &StoryPaths) -> Vec<(String, PathBuf)> {
    let mut files: Vec<(String, PathBuf)> = std::fs::read_dir(&paths.out_dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "txt"))
        .filter_map(|path| Some((path.file_stem()?.to_str()?.to_string(), path)))
        .filter(|(id, _)| paths.raw_dir.join(format!("{id}.txt")).is_file())
        .collect();
    files.sort_by(|a, b| crate::story::natural_chapter_compare(&a.0, &b.0));
    files
}

/// `text` viết hoa chữ đầu.
fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map(|first| first.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

/// Dạng của một cụm cần tìm / thay: chính nó, và cụm viết thường thì thêm dạng viết hoa chữ đầu (đứng đầu câu:
/// "dân chài" / "Dân chài"). Tên riêng vốn viết hoa chỉ có một dạng.
fn forms(phrase: &str) -> Vec<String> {
    let upper = capitalized(phrase);
    if upper == phrase { vec![phrase.to_string()] } else { vec![phrase.to_string(), upper] }
}

/// Dòng có `target` (kể cả dạng viết hoa đầu câu của cụm viết thường).
fn has_target(text: &str, target: &str) -> bool {
    forms(target).iter().any(|form| text.contains(form.as_str()))
}

/// (đoạn raw, các dòng bản dịch giữ ký tự xuống dòng, vị trí dòng không rỗng = đoạn).
type Aligned = (Vec<String>, Vec<String>, Vec<usize>);

/// Bản dịch căn theo đoạn raw. None khi số đoạn lệch raw.
fn aligned(paths: &StoryPaths, id: &str, out: &Path) -> Result<Option<Aligned>> {
    let raw = paragraphs_of(&read_raw_chapter(paths, id)?);
    let text = read_text(out)?;
    let lines: Vec<String> = text.split_inclusive('\n').map(str::to_string).collect();
    // Phần chèn cho đủ chữ (sau dòng ngăn) không phải đoạn dịch: không ghép với raw, không bị sửa theo.
    let content: Vec<usize> = crate::padding::content_lines(&lines);
    Ok((content.len() == raw.len()).then_some((raw, lines, content)))
}

/// Nhiều mục một lượt đọc chương: với mỗi (khoá, cách dịch) trả (số đoạn raw có khoá, số đoạn đó thiếu cách dịch).
/// Dùng lúc chốt chương để nhắc mục mới trái cách dịch ở chương cũ (梅家 thêm ở ch42 thành "Mai gia" trong khi 40
/// chương trước dịch "nhà họ Mai").
pub fn scan_keys_usage(paths: &StoryPaths, keys: &[(&str, &str)]) -> Result<Vec<(usize, usize)>> {
    let mut counts = vec![(0, 0); keys.len()];
    if keys.is_empty() {
        return Ok(counts);
    }
    for (id, out) in translated_chapters(paths) {
        let Some((raw, lines, content)) = aligned(paths, &id, &out)? else { continue };
        for (source, &line) in raw.iter().zip(&content) {
            for (index, (key, target)) in keys.iter().enumerate() {
                if source.contains(key) {
                    counts[index].0 += 1;
                    if !has_target(&lines[line], target) {
                        counts[index].1 += 1;
                    }
                }
            }
        }
    }
    Ok(counts)
}

/// Vị trí byte các từ (chuỗi chữ cái liền nhau) trong `text`.
pub(crate) fn word_spans(text: &str) -> Vec<(usize, usize)> {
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

/// Cụm 1–6 từ liền nhau (chỉ cách nhau dấu cách, không vắt qua dấu câu) của một dòng: (khoá thường hoá, nguyên văn).
pub(crate) fn phrases(text: &str) -> Vec<(String, String)> {
    let words = word_spans(text);
    let mut out = Vec::new();
    for start in 0..words.len() {
        for end in start..(start + 6).min(words.len()) {
            if end > start && !text[words[end - 1].1..words[end].0].chars().all(char::is_whitespace) {
                break;
            }
            let original = &text[words[start].0..words[end].1];
            out.push((original.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase(), original.to_string()));
        }
    }
    out
}

/// Có cụm `phrase` (đã thường hoá) đứng thành từ trọn vẹn trong `line`.
fn has_phrase(line: &str, phrase: &str) -> bool {
    phrases(line).iter().any(|(key, _)| key == phrase)
}

/// Đoán cách dịch cũ của `key` ở các chương đã chốt — mục học muộn (渔户 khai ở ch.35 là "ngư hộ" trong khi 34 chương
/// trước dịch "dân chài", Cẩu Tại Loạn Thế 2026-12-04). Xét các đoạn raw có `key` mà bản dịch thiếu `target`:
/// - đa số đoạn đó có `target` khi bỏ qua hoa/thường ("thông khiếu" ↔ "Thông Khiếu") → cách cũ là dạng viết đó;
/// - không thì tìm cụm 1–6 từ xuất hiện ĐÚNG bằng số lần `key` có trong raw của đoạn, ở ≥3 đoạn và ≥60% số đoạn
///   thiếu, đồng thời hiếm ở các đoạn không có `key` của cùng các chương (điểm = tỉ lệ khớp − tỉ lệ ở đoạn khác
///   ≥ 0,5). Khoá ≥2 chữ Hán mà `target` ≥2 từ thì cụm phải ≥2 từ (chữ rời "dân", "tu" không phải cách dịch).
///   Điểm gần bằng thì lấy cụm dài hơn ("dân chài" hơn "chài"). Cụm nằm trong `target` không tính.
///
/// Không đủ chắc → None (người dùng tự gõ cụm sai như trước).
pub fn guess_old_rendering(paths: &StoryPaths, key: &str, target: &str) -> Result<Option<String>> {
    use std::collections::{HashMap, HashSet};
    // (số lần khoá trong raw, dòng dịch) của đoạn thiếu; dòng dịch của đoạn không có khoá.
    let (mut lacking, mut others): (Vec<(usize, String)>, Vec<String>) = (Vec::new(), Vec::new());
    for (id, out) in translated_chapters(paths) {
        let Some((raw, lines, content)) = aligned(paths, &id, &out)? else { continue };
        let chapter: Vec<(usize, String)> =
            raw.iter().zip(&content).map(|(source, &line)| (source.matches(key).count(), lines[line].trim().to_string())).collect();
        let before = lacking.len();
        lacking.extend(chapter.iter().filter(|(hits, text)| *hits > 0 && !has_target(text, target)).cloned());
        if lacking.len() > before {
            others.extend(chapter.into_iter().filter(|(hits, _)| *hits == 0).map(|(_, text)| text));
        }
    }
    if lacking.len() < 3 {
        return Ok(None);
    }
    let target_folded = target.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let mut variants: HashMap<String, HashMap<String, usize>> = HashMap::new();
    let mut matched: HashMap<String, usize> = HashMap::new();
    for (hits, line) in &lacking {
        let found = phrases(line);
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for (phrase, original) in &found {
            *counts.entry(phrase.as_str()).or_default() += 1;
            *variants.entry(phrase.clone()).or_default().entry(original.clone()).or_default() += 1;
        }
        let mut seen = HashSet::new();
        for (phrase, count) in counts {
            if count == *hits && seen.insert(phrase) {
                *matched.entry(phrase.to_string()).or_default() += 1;
            }
        }
    }
    let most_common_form = |phrase: &str, variants: &mut HashMap<String, HashMap<String, usize>>| -> Option<String> {
        // Nguyên văn hay gặp nhất; bằng nhau thì kiểu viết thường (hoa chỉ do đứng đầu câu).
        variants
            .remove(phrase)?
            .into_iter()
            .max_by(|a, b| a.1.cmp(&b.1).then(b.0.chars().next().map(char::is_uppercase).cmp(&a.0.chars().next().map(char::is_uppercase))))
            .map(|(form, _)| form)
    };
    let enough = |count: usize| count >= 3 && count * 10 >= lacking.len() * 6;
    // Chỉ khác hoa/thường với target.
    if enough(matched.get(&target_folded).copied().unwrap_or(0)) {
        return Ok(most_common_form(&target_folded, &mut variants).filter(|form| form != target));
    }
    let min_words = if key.chars().count() >= 2 && target.split_whitespace().count() >= 2 { 2 } else { 1 };
    let total = lacking.len() as f64;
    let mut scored: Vec<(String, usize, f64)> = matched
        .into_iter()
        .filter(|(phrase, count)| {
            enough(*count) && phrase.split(' ').count() >= min_words && !target_folded.contains(phrase.as_str())
        })
        .map(|(phrase, count)| {
            let elsewhere = others.iter().filter(|line| has_phrase(line, &phrase)).count() as f64;
            let score = count as f64 / total - elsewhere / others.len().max(1) as f64;
            (phrase, count, score)
        })
        .filter(|(_, _, score)| *score >= 0.5)
        .collect();
    scored.sort_by(|a, b| b.2.total_cmp(&a.2).then(b.1.cmp(&a.1)).then(a.0.cmp(&b.0)));
    let Some((_, best_count, best_score)) = scored.first().cloned() else { return Ok(None) };
    let words = |phrase: &str| phrase.split(' ').count();
    let chosen = scored
        .iter()
        .filter(|(_, count, score)| *score >= best_score - 0.1 && *count * 100 >= best_count * 85)
        .max_by(|a, b| words(&a.0).cmp(&words(&b.0)).then(a.2.total_cmp(&b.2)))
        .map(|(phrase, _, _)| phrase.clone());
    Ok(chosen.and_then(|phrase| most_common_form(&phrase, &mut variants)))
}

/// Đoạn raw có `key` mà bản dịch cùng đoạn không chứa `target`.
pub fn scan_glossary_usage(paths: &StoryPaths, key: &str, target: &str) -> Result<UsageScan> {
    let mut scan = UsageScan::default();
    if key.trim().is_empty() || target.trim().is_empty() {
        return Ok(scan);
    }
    for (id, out) in translated_chapters(paths) {
        let Some((raw, lines, content)) = aligned(paths, &id, &out)? else {
            scan.skipped += 1;
            continue;
        };
        for (paragraph, (source, &line)) in raw.iter().zip(&content).enumerate() {
            let text = lines[line].trim();
            if source.contains(key) && !has_target(text, target) {
                scan.hits.push(UsageHit { chapter: id.clone(), paragraph, text: text.chars().take(200).collect() });
            }
        }
    }
    Ok(scan)
}

/// Thay `from` bằng `to` trong các đoạn có `key` ở raw. `to` chứa `from` (`Vân Đình` → `Lục Vân Đình`) thì chỗ
/// đã đúng không bị thay chồng. `apply = false`: chỉ đếm để xem trước.
pub fn backfill_glossary(paths: &StoryPaths, key: &str, from: &str, to: &str, apply: bool) -> Result<Backfill> {
    let mut result = Backfill::default();
    if key.trim().is_empty() || from.is_empty() || from == to {
        return Ok(result);
    }
    const GUARD: &str = "\u{E000}";
    // Cụm viết thường thay cả dạng đứng đầu câu: "Ngư hộ" → "Dân chài".
    let pairs: Vec<(String, String)> = match forms(from).as_slice() {
        [lower, upper] => vec![(lower.clone(), to.to_string()), (upper.clone(), capitalized(to))],
        _ => vec![(from.to_string(), to.to_string())],
    };
    let replace = |text: &str| -> (String, usize) {
        let mut text = text.to_string();
        let mut count = 0;
        for (from, to) in &pairs {
            let guarded = if to.contains(from.as_str()) { text.replace(to.as_str(), GUARD) } else { text.clone() };
            count += guarded.matches(from.as_str()).count();
            text = guarded.replace(from.as_str(), to).replace(GUARD, to);
        }
        (text, count)
    };
    for (id, out) in translated_chapters(paths) {
        let Some((raw, mut lines, content)) = aligned(paths, &id, &out)? else {
            result.skipped += 1;
            continue;
        };
        let mut touched = false;
        for (source, &line) in raw.iter().zip(&content) {
            if !source.contains(key) {
                continue;
            }
            let (fixed, count) = replace(&lines[line]);
            if count > 0 {
                lines[line] = fixed;
                result.paragraphs += 1;
                result.occurrences += count;
                touched = true;
            }
        }
        if touched {
            result.chapters += 1;
            if apply {
                write_atomic(&out, &lines.concat())?;
            }
        }
    }
    Ok(result)
}
