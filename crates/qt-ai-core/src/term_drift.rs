//! Thuật ngữ dịch nhiều kiểu giữa các chương (review 9 truyện 2026-12-04): mỗi lượt agy 4 chương chọn lại cách
//! dịch cho từ không có trong glossary — 宿主 lúc "vật chủ" lúc "túc chủ", 王后 "vương hậu" / "hoàng hậu", 刑警
//! "thanh tra" / "hình cảnh" / "cảnh sát hình sự". Bộ phát hiện "mục mới trái cách dịch cũ" chỉ chạy khi có người
//! khai mục; thuật ngữ không ai khai thì không gì bắt.
//!
//! Cách quét (chỉ đọc): căn đoạn raw ↔ bản dịch của các chương đã dịch. Cụm Hán lặp ở nhiều đoạn, nhiều chương,
//! không phải từ thường (lọc như `term_hints`) là thuật ngữ. Cách dịch của thuật ngữ ở một đoạn là cụm tiếng Việt
//! xuất hiện đúng bằng số lần thuật ngữ có trong raw của đoạn và hiếm ở đoạn khác. Phủ các đoạn có thuật ngữ bằng
//! ít cách dịch nhất; còn từ hai cách trở lên, mỗi cách đủ nhiều đoạn → báo. Mục glossary: đoạn không dùng target
//! mà dùng nhất quán một cách khác → báo.

use crate::error::Result;
use crate::paragraphs::paragraphs_of;
use crate::story::StoryConfig;
use crate::story_fs::{read_raw_chapter, read_text, StoryPaths};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendering {
    /// Cách viết hay gặp nhất.
    pub text: String,
    pub paragraphs: usize,
    pub chapters: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TermDrift {
    pub source: String,
    /// Target glossary nếu thuật ngữ đã có mục (khi đó cách dịch đầu tiên là target).
    pub glossary: Option<String>,
    /// Số đoạn raw có thuật ngữ.
    pub paragraphs: usize,
    pub renderings: Vec<Rendering>,
    /// Tỉ lệ đoạn dùng cách dịch phụ nằm ở chương không có cách dịch chính (0..1). Trôi giữa các lượt dịch thì mỗi
    /// cách nằm gọn ở cụm chương riêng (cao); dịch linh hoạt theo câu thì các cách xen nhau trong một chương (thấp).
    pub separation: f64,
    /// Các cách dịch gom thành cụm theo thứ tự chương: 1 − số lần đổi cách dịch / số lần đổi kỳ vọng nếu xen ngẫu
    /// nhiên (0 = xen ngẫu nhiên, 1 = mỗi cách một khúc liền).
    pub clustering: f64,
    /// Có cách dịch là âm Hán-Việt của thuật ngữ (đủ các âm, thứ tự nào cũng được).
    pub han_viet: bool,
    /// Có cách dịch viết hoa ở giữa câu (dùng như tên riêng / danh xưng).
    pub capitalized: bool,
}

struct Line {
    chapter: usize,
    raw: String,
    out: String,
    /// Từ của dòng dịch, tính một lần cho mọi thuật ngữ.
    words: Vec<Word>,
}

struct Word {
    span: (usize, usize),
    lower: Box<str>,
    stop: bool,
    /// Nối với từ trước chỉ bằng dấu cách (cụm được đi qua).
    joined: bool,
}

fn words_of(text: &str) -> Vec<Word> {
    static STOP: std::sync::LazyLock<HashSet<&'static str>> = std::sync::LazyLock::new(|| EDGE_STOPWORDS.iter().copied().collect());
    let spans = crate::backfill::word_spans(text);
    spans
        .iter()
        .enumerate()
        .map(|(i, &(a, b))| {
            let lower: Box<str> = text[a..b].to_lowercase().into();
            Word {
                span: (a, b),
                stop: STOP.contains(&*lower),
                lower,
                joined: i > 0 && text[spans[i - 1].1..a].chars().all(char::is_whitespace),
            }
        })
        .collect()
}

/// Từ nối / đại từ không đứng đầu hay cuối một cách dịch ("của vật chủ", "vật chủ đã" là ngữ cảnh, không phải cách
/// dịch). Không gồm từ chỉ hướng (đưa vào, thả xuống).
const EDGE_STOPWORDS: &[&str] = &[
    "của", "đã", "này", "đó", "kia", "ấy", "là", "và", "các", "những", "một", "cũng", "thì", "mà", "với", "cho", "được",
    "bị", "ở", "tại", "trong", "ngoài", "rồi", "sẽ", "đang", "vẫn", "còn", "đều", "lại", "nữa", "như", "nhưng", "nếu",
    "khi", "lúc", "vì", "nên", "để", "từ", "theo", "trên", "dưới", "hơn", "rất", "quá", "không", "chưa", "có", "hắn",
    "nàng", "ta", "tôi", "nó", "họ", "chúng", "mình", "ngươi", "gì", "ai", "đâu", "sao", "thế", "vậy",
    "cái", "chiếc", "mấy", "mọi", "cả", "liền", "chỉ", "thật", "đây",
];

const MIN_PARAGRAPHS: usize = 5;
/// Số đoạn tối đa dùng để tìm cách dịch của một thuật ngữ.
const SAMPLE: usize = 120;
const MIN_CHAPTERS: usize = 2;
const MAX_GRAM: usize = 5;
/// Cách dịch phải tập trung ở đoạn có thuật ngữ: tần suất trong các đoạn đó / tần suất trên cả truyện.
const MIN_LIFT: f64 = 8.0;

fn han(c: char) -> bool {
    ('\u{4e00}'..='\u{9fff}').contains(&c)
}

fn load_lines(paths: &StoryPaths) -> Result<(Vec<String>, Vec<Line>)> {
    let mut ids = Vec::new();
    let mut lines = Vec::new();
    for (id, out) in crate::backfill::translated_chapters(paths) {
        let raw = paragraphs_of(&read_raw_chapter(paths, &id)?);
        let text = read_text(&out)?;
        let out_lines: Vec<String> = text.split_inclusive('\n').map(str::to_string).collect();
        let content = crate::padding::content_lines(&out_lines);
        if content.len() != raw.len() {
            continue;
        }
        let chapter = ids.len();
        ids.push(id);
        // Bỏ tiêu đề (đoạn đầu): khung "Chương N:" và cách tiêu đề hoá làm nhiễu.
        for (source, &index) in raw.into_iter().zip(&content).skip(1) {
            let out = out_lines[index].trim().to_string();
            lines.push(Line { chapter, raw: source, words: words_of(&out), out });
        }
    }
    Ok((ids, lines))
}

/// Cụm ≤5 chữ Hán đóng gói thành số (mỗi chữ 16 bit, cộng độ dài) — đếm hàng triệu cụm không cấp phát chuỗi.
fn pack(window: &[char]) -> u128 {
    window.iter().fold(window.len() as u128, |key, c| (key << 16) | (*c as u128 & 0xFFFF))
}

fn unpack(mut key: u128) -> String {
    let mut chars = Vec::new();
    while key > 0xFFFF {
        chars.push(char::from_u32((key & 0xFFFF) as u32).unwrap_or('□'));
        key >>= 16;
    }
    chars.iter().rev().collect()
}

/// Che tên người trong raw bằng ký tự không phải chữ Hán.
struct NameMask {
    finder: Option<aho_corasick::AhoCorasick>,
    blanks: Vec<String>,
}

impl NameMask {
    fn new(names: &[&str]) -> Self {
        let finder = (!names.is_empty()).then(|| {
            aho_corasick::AhoCorasick::builder()
                .match_kind(aho_corasick::MatchKind::LeftmostLongest)
                .build(names)
                .expect("khoá glossary hợp lệ")
        });
        NameMask { finder, blanks: names.iter().map(|name| "□".repeat(name.chars().count())).collect() }
    }

    fn apply(&self, raw: &str) -> String {
        match &self.finder {
            Some(finder) => finder.replace_all(raw, &self.blanks),
            None => raw.to_string(),
        }
    }
}

/// Mọi cụm 2–MAX_GRAM chữ Hán liền nhau của `raw` (đã che tên người).
fn grams_of(raw: &str, mask: &NameMask) -> rustc_hash::FxHashSet<u128> {
    let chars: Vec<char> = mask.apply(raw).chars().collect();
    let mut grams = rustc_hash::FxHashSet::default();
    for start in 0..chars.len() {
        for n in 2..=MAX_GRAM {
            let Some(window) = chars.get(start..start + n) else { break };
            if !han(window[0]) || !han(window[n - 1]) {
                break;
            }
            grams.insert(pack(window));
        }
    }
    grams
}

#[derive(Default)]
struct GramStats {
    paragraphs: usize,
    first_chapter: usize,
    many_chapters: bool,
    last_line: usize,
    /// Tối đa 3 chữ khác nhau đứng trước / sau ('^' / '$' là biên).
    left: Vec<char>,
    right: Vec<char>,
    seen: usize,
    glued: usize,
}

/// Cụm Hán là thuật ngữ ứng viên: có ở ≥ MIN_PARAGRAPHS đoạn, ≥ MIN_CHAPTERS chương, đứng độc lập (≥3 chữ khác
/// nhau trước và sau, không thường dính chữ bên cạnh thành từ thường), không phải số, từ rất thường, cụm có hư từ
/// hay ghép từ hai mảnh thường, và không nằm gọn trong cụm dài hơn gần cùng số đoạn. Tên người (`names`) được che
/// theo từng lần xuất hiện: cụm vắt qua tên (江凡微) không thành ứng viên, còn 凡哥 đứng riêng thì vẫn xét.
fn candidate_terms(lines: &[Line], names: &[&str], within: Option<&rustc_hash::FxHashSet<u128>>) -> Vec<String> {
    let mask = NameMask::new(names);
    let mut stats: rustc_hash::FxHashMap<u128, GramStats> = rustc_hash::FxHashMap::default();
    for (index, line) in lines.iter().enumerate() {
        let chars: Vec<char> = mask.apply(&line.raw).chars().collect();
        for start in 0..chars.len() {
            for n in 2..=MAX_GRAM {
                let Some(window) = chars.get(start..start + n) else { break };
                if !han(window[n - 1]) || !han(window[0]) {
                    break;
                }
                let key = pack(window);
                if within.is_some_and(|allowed| !allowed.contains(&key)) {
                    continue;
                }
                let before = start.checked_sub(1).map_or('^', |i| if han(chars[i]) { chars[i] } else { '^' });
                let after = chars.get(start + n).map_or('$', |c| if han(*c) { *c } else { '$' });
                let entry = stats.entry(key).or_default();
                if entry.left.len() < 3 && !entry.left.contains(&before) {
                    entry.left.push(before);
                }
                if entry.right.len() < 3 && !entry.right.contains(&after) {
                    entry.right.push(after);
                }
                entry.seen += 1;
                let stuck = (before != '^' && crate::term_hints::common_pair(before, window[0]))
                    || (after != '$' && crate::term_hints::common_pair(window[n - 1], after));
                entry.glued += usize::from(stuck);
                if entry.paragraphs == 0 || entry.last_line != index {
                    if entry.paragraphs == 0 {
                        entry.first_chapter = line.chapter;
                    } else if entry.first_chapter != line.chapter {
                        entry.many_chapters = true;
                    }
                    entry.paragraphs += 1;
                    entry.last_line = index;
                }
            }
        }
    }
    let frequent: rustc_hash::FxHashMap<u128, &GramStats> = stats
        .iter()
        .filter(|(_, st)| st.paragraphs >= MIN_PARAGRAPHS && (MIN_CHAPTERS <= 1 || st.many_chapters))
        .map(|(key, st)| (*key, st))
        .collect();
    // Số đoạn lớn nhất của cụm dài hơn một chữ chứa cụm này (đủ để biết có cụm dài hơn nào gần cùng số đoạn).
    let mut longer: rustc_hash::FxHashMap<u128, usize> = rustc_hash::FxHashMap::default();
    for (key, st) in &frequent {
        let chars: Vec<char> = unpack(*key).chars().collect();
        if chars.len() >= 3 {
            for inner in [&chars[1..], &chars[..chars.len() - 1]] {
                let slot = longer.entry(pack(inner)).or_default();
                *slot = (*slot).max(st.paragraphs);
            }
        }
    }
    let mut terms: Vec<String> = frequent
        .iter()
        .filter(|(_, st)| st.left.len() >= 3 && st.right.len() >= 3 && st.glued * 2 <= st.seen)
        // Mảnh của cụm dài hơn gần cùng số đoạn (规培 trong 规培生) → chỉ giữ cụm dài.
        .filter(|(key, st)| longer.get(*key).is_none_or(|n| n * 10 < st.paragraphs * 9))
        .map(|(key, _)| unpack(*key))
        .filter(|gram| !crate::term_hints::numeric(gram) && !gram.starts_with('第'))
        .filter(|gram| !crate::term_hints::is_very_common_word(gram))
        .filter(|gram| !gram.chars().any(|c| crate::term_hints::FUNCTION_CHARS.contains(c)))
        .filter(|gram| !crate::term_hints::compound(gram))
        .collect();
    terms.sort();
    terms
}

/// `inner` là cụm từ con (theo từ) của `outer`.
fn sub_phrase(inner: &str, outer: &str) -> bool {
    inner != outer && format!(" {outer} ").contains(&format!(" {inner} "))
}

/// Ứng viên cách dịch của một thuật ngữ: cụm khớp số lần ở ≥2 đoạn.
struct Candidate {
    phrase: String,
    /// Đoạn (chỉ số trong danh sách đoạn có thuật ngữ) mà cụm khớp đúng số lần.
    matched: Vec<usize>,
    /// Số đoạn có thuật ngữ chứa cụm (bất kể số lần).
    inside: usize,
    forms: HashMap<String, usize>,
}

/// Số từ tối đa của một cách dịch.
const MAX_WORDS: usize = 5;

fn phrase_hash(folded: &str) -> u64 {
    use std::hash::{BuildHasher, Hasher};
    let mut hasher = rustc_hash::FxBuildHasher.build_hasher();
    hasher.write(folded.as_bytes());
    hasher.finish()
}

/// Mọi cụm 1–MAX_WORDS từ liền nhau (không vắt qua dấu câu, không mở / kết bằng từ nối) của dòng dịch:
/// `visit(băm của dạng thường hoá, dạng thường hoá, vị trí byte trong dòng)`. Không cấp phát chuỗi cho từng cụm.
fn for_each_phrase(words: &[Word], mut visit: impl FnMut(u64, &str, (usize, usize))) {
    let mut buffer = String::new();
    for start in 0..words.len() {
        if words[start].stop {
            continue;
        }
        buffer.clear();
        for end in start..(start + MAX_WORDS).min(words.len()) {
            if end > start {
                if !words[end].joined {
                    break;
                }
                buffer.push(' ');
            }
            buffer.push_str(&words[end].lower);
            if !words[end].stop {
                visit(phrase_hash(&buffer), &buffer, (words[start].span.0, words[end].span.1));
            }
        }
    }
}

fn candidates_for(term: &str, members: &[&Line]) -> Vec<Candidate> {
    let hits: Vec<usize> = members.iter().map(|line| line.raw.matches(term).count()).collect();
    // Lượt 1: chỉ đếm số đoạn khớp đúng số lần (đa số cụm chỉ gặp một lần — không dựng chuỗi cho chúng).
    let mut matched_count: rustc_hash::FxHashMap<u64, usize> = rustc_hash::FxHashMap::default();
    let mut counts: rustc_hash::FxHashMap<u64, usize> = rustc_hash::FxHashMap::default();
    for (index, line) in members.iter().enumerate() {
        counts.clear();
        for_each_phrase(&line.words, |hash, _, _| *counts.entry(hash).or_default() += 1);
        for (hash, count) in &counts {
            if *count == hits[index] {
                *matched_count.entry(*hash).or_default() += 1;
            }
        }
    }
    matched_count.retain(|_, n| *n >= 2);
    // Lượt 2: dựng ứng viên cho cụm khớp ≥2 đoạn.
    let mut table: rustc_hash::FxHashMap<u64, Candidate> = rustc_hash::FxHashMap::default();
    let mut seen: rustc_hash::FxHashMap<u64, usize> = rustc_hash::FxHashMap::default();
    for (index, line) in members.iter().enumerate() {
        seen.clear();
        for_each_phrase(&line.words, |hash, folded, (a, b)| {
            if !matched_count.contains_key(&hash) {
                return;
            }
            *seen.entry(hash).or_default() += 1;
            let entry = table.entry(hash).or_insert_with(|| Candidate {
                phrase: folded.to_string(),
                matched: vec![],
                inside: 0,
                forms: HashMap::new(),
            });
            *entry.forms.entry(line.out[a..b].split_whitespace().collect::<Vec<_>>().join(" ")).or_default() += 1;
        });
        for (hash, count) in &seen {
            let entry = table.get_mut(hash).expect("vừa thêm");
            entry.inside += 1;
            if *count == hits[index] {
                entry.matched.push(index);
            }
        }
    }
    table.into_values().collect()
}

/// Phủ các đoạn bằng ít cách dịch nhất (tham lam). `exclude`: cụm không được chọn (target glossary).
fn cover(candidates: Vec<Candidate>, total: usize, df: &rustc_hash::FxHashMap<u64, usize>, lines: usize, exclude: Option<&str>) -> Vec<Candidate> {
    let lift = |c: &Candidate| {
        let inside = c.inside as f64 / total.max(1) as f64;
        let everywhere = df.get(&phrase_hash(&c.phrase)).copied().unwrap_or(c.inside).max(c.inside) as f64 / lines.max(1) as f64;
        inside / everywhere.max(f64::MIN_POSITIVE)
    };
    let pool: Vec<Candidate> = candidates
        .into_iter()
        .filter(|c| lift(c) >= MIN_LIFT)
        .filter(|c| exclude.is_none_or(|target| c.phrase != target && !sub_phrase(&c.phrase, target) && !sub_phrase(target, &c.phrase)))
        .collect();
    // Cụm ngắn gần như luôn nằm trong một cụm dài hơn → chọn cụm dài (Hoàng hậu, không phải hậu). Cụm cha của mỗi
    // cụm tìm qua bảng: liệt kê mọi cụm con của từng cụm (≤ MAX_WORDS từ nên ít).
    let index: HashMap<&str, usize> = pool.iter().enumerate().map(|(i, c)| (c.phrase.as_str(), i)).collect();
    let mut supers: Vec<Vec<usize>> = vec![Vec::new(); pool.len()];
    for (i, c) in pool.iter().enumerate() {
        let words: Vec<&str> = c.phrase.split(' ').collect();
        for start in 0..words.len() {
            for end in start + 1..=words.len() {
                if end - start == words.len() {
                    continue;
                }
                if let Some(&inner) = index.get(words[start..end].join(" ").as_str()) {
                    supers[inner].push(i);
                }
            }
        }
    }
    let sets: Vec<HashSet<usize>> = pool.iter().map(|c| c.matched.iter().copied().collect()).collect();
    let keep: Vec<bool> = (0..pool.len())
        .map(|i| {
            let mine = &sets[i];
            let parents: Vec<&HashSet<usize>> = supers[i].iter().map(|&p| &sets[p]).collect();
            if parents.iter().any(|set| set.intersection(mine).count() * 100 >= mine.len() * 85) {
                return false;
            }
            // Phần chung của nhiều cách dịch (săn ⊂ bãi săn / trường săn): các cụm cha gần rời nhau phủ ≥85%.
            let union: HashSet<usize> = parents.iter().flat_map(|set| set.intersection(mine).copied()).collect();
            let pairwise = parents.iter().map(|set| set.intersection(mine).count()).sum::<usize>();
            !(parents.len() >= 2 && union.len() * 100 >= mine.len() * 85 && pairwise * 10 <= union.len() * 11)
        })
        .collect();
    let mut pool: Vec<Candidate> = pool.into_iter().zip(keep).filter(|(_, keep)| *keep).map(|(c, _)| c).collect();
    let mut covered: HashSet<usize> = HashSet::new();
    let mut chosen = Vec::new();
    let floor = (total * 5).div_ceil(100).max(2);
    loop {
        let best = pool
            .iter()
            .enumerate()
            .filter(|(_, c)| !chosen.iter().any(|picked: &Candidate| sub_phrase(&c.phrase, &picked.phrase) || sub_phrase(&picked.phrase, &c.phrase)))
            .map(|(at, c)| {
                let gain = c.matched.iter().filter(|i| !covered.contains(i)).count();
                (at, gain, c.phrase.split(' ').count(), std::cmp::Reverse(c.matched.first().copied().unwrap_or(usize::MAX)))
            })
            // Hoà nhau: cụm dài hơn, rồi cách xuất hiện trước trong truyện.
            .max_by(|a, b| (a.1, a.2, a.3).cmp(&(b.1, b.2, b.3)));
        let Some((at, gain, _, _)) = best else { break };
        if gain < floor {
            break;
        }
        let picked = pool.swap_remove(at);
        covered.extend(picked.matched.iter().copied());
        chosen.push(picked);
    }
    chosen
}

fn rendering(candidate: &Candidate, members: &[&Line], ids: &[String]) -> Rendering {
    let text = candidate
        .forms
        .iter()
        .max_by(|a, b| a.1.cmp(b.1).then(b.0.chars().next().map(char::is_uppercase).cmp(&a.0.chars().next().map(char::is_uppercase))))
        .map(|(form, _)| form.clone())
        .unwrap_or_else(|| candidate.phrase.clone());
    let mut chapters: Vec<String> = candidate.matched.iter().map(|&i| ids[members[i].chapter].clone()).collect();
    chapters.dedup();
    Rendering { text, paragraphs: candidate.matched.len(), chapters }
}

/// Chữ đứng ngay trước / sau mỗi lần thuật ngữ xuất hiện trong đoạn raw (mỗi kiểu tính một lần).
fn extensions(raw: &str, term: &str) -> HashSet<(bool, char)> {
    let mut found = HashSet::new();
    for (at, _) in raw.match_indices(term) {
        if let Some(c) = raw[..at].chars().next_back().filter(|c| han(*c)) {
            found.insert((false, c));
        }
        if let Some(c) = raw[at + term.len()..].chars().next().filter(|c| han(*c)) {
            found.insert((true, c));
        }
    }
    found
}

/// Cách dịch thực ra thuộc một cụm dài hơn (炼金术 → "nhà giả kim" chỉ ở đoạn có 炼金术师): ≥80% đoạn của nó có
/// chung một chữ đứng sát thuật ngữ mà ≤20% đoạn của cách dịch chính có chữ đó.
fn longer_term(term: &str, lines: &[&Line], primary: &[&Line]) -> bool {
    let mut counts: HashMap<(bool, char), usize> = HashMap::new();
    for line in lines {
        for ext in extensions(&line.raw, term) {
            *counts.entry(ext).or_default() += 1;
        }
    }
    let Some((ext, count)) = counts.into_iter().max_by_key(|(_, count)| *count) else { return false };
    let shared = primary.iter().filter(|line| extensions(&line.raw, term).contains(&ext)).count();
    count * 10 >= lines.len() * 8 && shared * 10 <= primary.len() * 2
}

/// Dòng dịch thành chuỗi từ viết thường cách nhau một dấu cách, có dấu cách hai đầu (để tìm cụm trọn từ).
fn folded_words(text: &str) -> String {
    let words: Vec<String> = crate::backfill::word_spans(text).into_iter().map(|(a, b)| text[a..b].to_lowercase()).collect();
    format!(" {} ", words.join(" "))
}

/// Cách viết hoa/thường của cụm `phrase` (đã thường hoá) ở giữa câu trong các dòng: (cách viết, số lần), nhiều nhất
/// trước. Đầu câu (đầu dòng, sau . ! ? … : hay mở ngoặc) không tính vì buộc viết hoa.
fn mid_sentence_forms(lines: &[&Line], phrase: &str) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for line in lines {
        let text = &line.out;
        let lower = text.to_lowercase();
        if lower.len() != text.len() {
            continue; // chữ đổi độ dài khi thường hoá (hiếm) — bỏ, không đoán vị trí
        }
        for (at, _) in lower.match_indices(phrase) {
            let end = at + phrase.len();
            let boundary_before = text[..at].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
            let boundary_after = text[end..].chars().next().is_none_or(|c| !c.is_alphanumeric());
            if !boundary_before || !boundary_after {
                continue;
            }
            if crate::check::sentence_position(text, at) != crate::check::SentencePosition::Middle {
                continue;
            }
            *counts.entry(text[at..end].to_string()).or_default() += 1;
        }
    }
    let mut forms: Vec<(String, usize)> = counts.into_iter().collect();
    forms.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    forms
}

/// Lệch chỉ ở hoa/thường giữa câu (judo / Judo): cách viết ít hơn ≥3 lần và ≥10%.
fn case_drift(lines: &[&Line], phrase: &str) -> Option<Vec<Rendering>> {
    let forms = mid_sentence_forms(lines, phrase);
    let total: usize = forms.iter().map(|(_, n)| n).sum();
    let minor = forms.get(1)?;
    // Tên riêng viết hoa mà chỗ ít hơn viết thường giữa câu thì chắc chắn lệch; ngược lại (thường → hoa) có thể do
    // không nhận ra đầu câu (nhãn bảng, dòng hệ thống), đòi ≥20%.
    let lowered = forms[0].0.chars().next().is_some_and(char::is_uppercase) && minor.0.chars().next().is_some_and(char::is_lowercase);
    (minor.1 >= 3 && (lowered || minor.1 * 5 >= total)).then(|| {
        forms.into_iter().map(|(text, paragraphs)| Rendering { text, paragraphs, chapters: vec![] }).collect()
    })
}

/// Xem `TermDrift::clustering`: `labels` là cách dịch của từng đoạn theo thứ tự truyện.
fn clustering(labels: &[usize]) -> f64 {
    let n = labels.len();
    if n < 2 {
        return 0.0;
    }
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for label in labels {
        *counts.entry(*label).or_default() += 1;
    }
    let same: f64 = counts.values().map(|&k| (k * k.saturating_sub(1)) as f64).sum::<f64>() / n as f64;
    let expected = (n - 1) as f64 - same;
    let switches = labels.windows(2).filter(|pair| pair[0] != pair[1]).count() as f64;
    if expected <= 0.0 { 0.0 } else { (1.0 - switches / expected).max(0.0) }
}

/// Có cách dịch mà ở giữa câu chủ yếu viết hoa chữ đầu.
fn capitalized_mid(lines: &[&Line], renderings: &[Rendering]) -> bool {
    renderings.iter().any(|r| {
        mid_sentence_forms(lines, &r.text.to_lowercase())
            .first()
            .is_some_and(|(form, _)| form.chars().next().is_some_and(char::is_uppercase))
    })
}

/// Có cách dịch chứa đủ các âm Hán-Việt của thuật ngữ.
fn has_han_viet(term: &str, renderings: &[Rendering]) -> bool {
    let reading = crate::han_viet::han_viet_name(term).to_lowercase();
    let syllables: Vec<&str> = reading.split(' ').collect();
    renderings.iter().any(|r| {
        let words = folded_words(&r.text);
        syllables.iter().all(|syllable| words.contains(&format!(" {syllable} ")))
    })
}

/// Xem `TermDrift::separation`: `main` là các đoạn dùng cách dịch chính, `others` các đoạn dùng cách phụ.
fn separation(main: &[&Line], others: &[&Line]) -> f64 {
    let chapters: HashSet<usize> = main.iter().map(|line| line.chapter).collect();
    let apart = others.iter().filter(|line| !chapters.contains(&line.chapter)).count();
    apart as f64 / others.len().max(1) as f64
}

/// Mục đáng báo. Mục glossary: luôn (người dùng đã chốt cách dịch, chỗ lệch là lỗi). Cụm chưa có trong glossary:
/// chỉ khi giống thuật ngữ — có cách dịch Hán-Việt hoặc viết hoa — và các cách dịch gom thành khúc theo chương (trôi
/// giữa các lượt dịch, không phải dịch linh hoạt theo câu), cách phụ ≥6 đoạn (đo trên 9 truyện: lệch thật như 王宫,
/// 刑警 thường ≥10 đoạn, từ vựng dịch linh hoạt như 名声, 运转 thường 4–8).
pub fn worth_reporting(drift: &TermDrift) -> bool {
    if drift.glossary.is_some() {
        return true;
    }
    let minor: usize = drift.renderings.iter().skip(1).map(|r| r.paragraphs).sum();
    (drift.han_viet || drift.capitalized) && drift.clustering >= 0.6 && minor >= 6
}

/// Mục glossary dùng để quét: bỏ xưng hô, câu cửa miệng và khoá một chữ.
struct Entry {
    key: String,
    target: String,
    name: bool,
}

fn glossary_entries(story: &StoryConfig) -> Vec<Entry> {
    story
        .glossary
        .iter()
        .filter(|(group, _)| group.as_str() != "addressing" && group.as_str() != "signature_phrases")
        .flat_map(|(group, entries)| {
            entries.iter().map(move |(k, v)| Entry { key: k.trim().to_string(), target: v.trim().to_string(), name: group == "names" })
        })
        .filter(|entry| entry.key.chars().count() >= 2 && !entry.target.is_empty())
        .collect()
}

/// Tên người, dài trước (che theo từng lần xuất hiện khi tìm thuật ngữ).
fn name_keys(glossary: &[Entry]) -> Vec<&str> {
    let mut names: Vec<&str> = glossary.iter().filter(|entry| entry.name).map(|entry| entry.key.as_str()).collect();
    names.sort_by_key(|name| std::cmp::Reverse(name.len()));
    names
}

/// Một thuật ngữ đã phân tích.
struct Analysis<'a> {
    term: String,
    target: Option<String>,
    /// Số đoạn có thuật ngữ (không tính lần nằm trong khoá glossary dài hơn).
    total: usize,
    /// Đoạn xét để tìm cách dịch: mọi đoạn, hoặc với mục glossary là đoạn không dùng target.
    members: Vec<&'a Line>,
    /// Mục glossary: đoạn dùng target (không phân biệt hoa/thường).
    using: Vec<&'a Line>,
    /// Cách dịch tìm được (đã lọc ngữ cảnh), cách phủ nhiều đoạn nhất trước; `matched` chỉ vào `members`.
    kept: Vec<Candidate>,
}

impl<'a> Analysis<'a> {
    fn lines_of(&self, candidate: &Candidate) -> Vec<&'a Line> {
        candidate.matched.iter().map(|&i| self.members[i]).collect()
    }
}

/// Tìm cách dịch của từng thuật ngữ trên các đoạn đã căn.
fn analyse<'a>(lines: &'a [Line], glossary: &[Entry], terms: Vec<(String, Option<String>)>) -> Vec<Analysis<'a>> {
    if terms.is_empty() {
        return vec![];
    }
    // Đoạn chứa từng thuật ngữ: một lượt Aho-Corasick qua mọi đoạn.
    let finder = aho_corasick::AhoCorasick::new(terms.iter().map(|(term, _)| term.as_str())).expect("thuật ngữ hợp lệ");
    let mut holders: Vec<Vec<usize>> = vec![Vec::new(); terms.len()];
    for (index, line) in lines.iter().enumerate() {
        for found in finder.find_overlapping_iter(&line.raw) {
            let slot = &mut holders[found.pattern().as_usize()];
            if slot.last() != Some(&index) {
                slot.push(index);
            }
        }
    }
    let mut prepared = Vec::new();
    let mut wanted: HashSet<String> = HashSet::new();
    for ((term, target), holder) in terms.into_iter().zip(holders) {
        if holder.len() < 3 {
            continue;
        }
        // Khoá glossary dài hơn chứa thuật ngữ (兰特 trong 格兰特): lần xuất hiện đó thuộc mục kia.
        let longer: Vec<&str> =
            glossary.iter().map(|e| e.key.as_str()).filter(|k| k.len() > term.len() && k.contains(term.as_str())).collect();
        let own = |raw: &str| raw.matches(term.as_str()).count() > longer.iter().map(|k| raw.matches(k).count()).sum::<usize>();
        let all: Vec<&Line> = holder.iter().map(|&i| &lines[i]).filter(|line| own(&line.raw)).collect();
        if all.len() < 3 {
            continue;
        }
        let (members, using): (Vec<&Line>, Vec<&Line>) = match &target {
            Some(target) => {
                let folded = target.to_lowercase();
                all.iter().partition(|line| !line.out.to_lowercase().contains(&folded))
            }
            None => (all.clone(), vec![]),
        };
        // Mục glossary mà mọi đoạn dùng đúng chữ vẫn giữ: có thể lệch hoa/thường.
        if members.len() < 3 && target.is_none() {
            continue;
        }
        // Tìm cách dịch trên mẫu tối đa SAMPLE đoạn rải đều; cách dịch chọn được đếm lại trên mọi đoạn.
        let sample: Vec<&Line> = if members.len() > SAMPLE {
            (0..SAMPLE).map(|i| members[i * members.len() / SAMPLE]).collect()
        } else {
            members.clone()
        };
        let candidates = candidates_for(&term, &sample);
        wanted.extend(candidates.iter().map(|c| c.phrase.clone()));
        prepared.push((term, target, all.len(), members, using, sample.len(), candidates));
    }
    // Tần suất toàn truyện của mọi cụm ứng viên (một lượt đọc) — để biết cụm có tập trung ở đoạn có thuật ngữ không.
    let wanted: rustc_hash::FxHashSet<u64> = wanted.iter().map(|phrase| phrase_hash(phrase)).collect();
    let mut df: rustc_hash::FxHashMap<u64, usize> = rustc_hash::FxHashMap::default();
    let mut seen: rustc_hash::FxHashSet<u64> = rustc_hash::FxHashSet::default();
    for line in lines {
        seen.clear();
        for_each_phrase(&line.words, |hash, _, _| {
            if wanted.contains(&hash) && seen.insert(hash) {
                *df.entry(hash).or_default() += 1;
            }
        });
    }
    let other_targets: Vec<(&str, String)> = glossary.iter().map(|e| (e.key.as_str(), folded_words(&e.target))).collect();
    let mut analyses = Vec::new();
    for (term, target, total, members, using, sample, candidates) in prepared {
        let folded_target = target.as_ref().map(|t| t.to_lowercase());
        // Một chữ thường cho thuật ngữ nhiều chữ là mảnh ("kinh" của kinh dị); tên tiếng nước ngoài (Kendo) thì được.
        let candidates: Vec<Candidate> = candidates
            .into_iter()
            .filter(|c| c.phrase.contains(' ') || c.forms.keys().all(|form| form.chars().next().is_some_and(char::is_uppercase)))
            .collect();
        let mut chosen = cover(candidates, sample, &df, lines.len(), folded_target.as_deref());
        if chosen.is_empty() && target.is_none() {
            continue;
        }
        if sample < members.len() {
            let words: Vec<(usize, String)> =
                members.iter().map(|line| (line.raw.matches(term.as_str()).count(), folded_words(&line.out))).collect();
            for c in &mut chosen {
                let needle = format!(" {} ", c.phrase);
                c.matched = words.iter().enumerate().filter(|(_, (hits, text))| text.matches(&needle).count() == *hits).map(|(i, _)| i).collect();
                c.inside = words.iter().filter(|(_, text)| text.contains(&needle)).count();
            }
        }
        let lines_of = |c: &Candidate| c.matched.iter().map(|&i| members[i]).collect::<Vec<&Line>>();
        // Đoạn của cách dịch chính: target glossary, hoặc cách phủ nhiều đoạn nhất.
        let skip = usize::from(target.is_none());
        let primary: Vec<&Line> = match target {
            Some(_) => using.clone(),
            None => lines_of(&chosen[0]),
        };
        let main = folded_target.clone().unwrap_or_else(|| chosen[0].phrase.clone());
        let mut kept: Vec<Candidate> = chosen.drain(..skip).collect();
        // Mục glossary: mọi chỗ lệch target là lỗi, chỉ cần ≥3 đoạn; cụm chưa có mục thì cách phụ phải ≥5% số đoạn.
        let floor = if target.is_some() { 3 } else { (total * 5).div_ceil(100).max(3) };
        kept.extend(chosen.into_iter().filter(|c| {
            let mine = lines_of(c);
            // Cụm là bản dịch của mục glossary khác có mặt trong chính đoạn đó (tên người đứng cạnh: "Tần Hồng Miên",
            // "Milan") — không phải cách dịch của thuật ngữ này.
            let padded = format!(" {} ", c.phrase);
            let explaining: Vec<&str> =
                other_targets.iter().filter(|(key, t)| *key != term && t.contains(&padded)).map(|(key, _)| *key).collect();
            let explained = mine.iter().filter(|line| explaining.iter().any(|key| line.raw.contains(key))).count();
            // Cụm hay đi cùng cách dịch chính trong một đoạn là ngữ cảnh ("phát hiện" cạnh "kinh hãi").
            let together = mine.iter().filter(|line| folded_words(&line.out).contains(&format!(" {main} "))).count();
            explained * 2 < mine.len()
                && c.matched.len() >= floor
                && together * 10 < mine.len() * 3
                && (primary.is_empty() || !longer_term(&term, &mine, &primary))
        }));
        analyses.push(Analysis { term, target, total, members, using, kept });
    }
    analyses
}

/// Báo lệch hoa/thường (judo / Judo) của cách dịch `main` trên các đoạn `lines`.
fn case_report(analysis: &Analysis, lines: &[&Line], main: &str) -> Option<TermDrift> {
    let forms = case_drift(lines, main)?;
    let has = |line: &Line, form: &str| line.out.contains(form);
    let major: Vec<&Line> = lines.iter().filter(|line| has(line, &forms[0].text)).copied().collect();
    let minor: Vec<&Line> =
        lines.iter().filter(|line| !has(line, &forms[0].text) && forms[1..].iter().any(|f| has(line, &f.text))).copied().collect();
    let labels: Vec<usize> = lines
        .iter()
        .filter_map(|line| if has(line, &forms[0].text) { Some(0) } else if minor.iter().any(|m| std::ptr::eq(*m, *line)) { Some(1) } else { None })
        .collect();
    Some(TermDrift {
        source: analysis.term.clone(),
        glossary: analysis.target.clone(),
        paragraphs: analysis.total,
        separation: separation(&major, &minor),
        clustering: clustering(&labels),
        han_viet: false,
        capitalized: true,
        renderings: forms,
    })
}

/// Nhãn cách dịch của từng đoạn theo thứ tự truyện (`groups[i]` là các đoạn của cách thứ i).
fn labels_in_order(groups: &[Vec<&Line>]) -> Vec<usize> {
    let mut order: Vec<(usize, usize)> = Vec::new();
    for (label, lines) in groups.iter().enumerate() {
        order.extend(lines.iter().map(|line| (*line as *const Line as usize, label)));
    }
    // Đoạn nằm liền trong một Vec theo thứ tự truyện nên địa chỉ tăng theo thứ tự đoạn.
    order.sort();
    order.dedup_by_key(|(address, _)| *address);
    order.into_iter().map(|(_, label)| label).collect()
}

/// Quét cả truyện: thuật ngữ (chưa có hoặc đã có trong glossary) mà bản dịch dùng từ hai cách trở lên.
pub fn scan_term_drift(paths: &StoryPaths, story: &StoryConfig) -> Result<Vec<TermDrift>> {
    let (ids, lines) = load_lines(paths)?;
    let glossary = glossary_entries(story);
    // Cụm nằm trong một mục glossary không phải thuật ngữ riêng.
    let tied = |term: &str| glossary.iter().any(|e| e.key.contains(term));
    let mut terms: Vec<(String, Option<String>)> =
        candidate_terms(&lines, &name_keys(&glossary), None).into_iter().filter(|term| !tied(term)).map(|term| (term, None)).collect();
    terms.extend(glossary.iter().map(|e| (e.key.clone(), Some(e.target.clone()))));
    let mut found = Vec::new();
    for analysis in analyse(&lines, &glossary, terms) {
        let mut renderings: Vec<Rendering> = analysis.kept.iter().map(|c| rendering(c, &analysis.members, &ids)).collect();
        match &analysis.target {
            Some(target) => {
                let folded = target.to_lowercase();
                // Đoạn không dùng target phải phần lớn dùng một cách khác nhất quán (không phải đại từ, lược tên); cách
                // phụ ít, xen lẫn, không chung chữ nào với target ("Khoảnh khắc" cạnh 帝威) là ngữ cảnh — trừ khi nó lấn
                // át target (glossary gần như không được dùng).
                let target_words = folded_words(target);
                let shares = |r: &Rendering| {
                    folded_words(&r.text).split(' ').filter(|w| !w.is_empty()).any(|w| target_words.contains(&format!(" {w} ")))
                };
                let alt: usize = renderings.iter().map(|r| r.paragraphs).sum();
                let others: Vec<&Line> = analysis.kept.iter().flat_map(|c| analysis.lines_of(c)).collect();
                let mut groups = vec![analysis.using.clone()];
                groups.extend(analysis.kept.iter().map(|c| analysis.lines_of(c)));
                let labels = labels_in_order(&groups);
                let strong = renderings.first().is_some_and(|first| first.paragraphs >= 3 && first.paragraphs * 10 >= analysis.members.len() * 3)
                    && (alt >= analysis.using.len() || clustering(&labels_in_order(&[analysis.using.clone(), others.clone()])) >= 0.3 || renderings.iter().any(shares));
                if !strong {
                    found.extend(case_report(&analysis, &analysis.using, &folded));
                    continue;
                }
                renderings.insert(0, Rendering { text: target.clone(), paragraphs: analysis.using.len(), chapters: vec![] });
                let everyone: Vec<&Line> = analysis.using.iter().chain(&analysis.members).copied().collect();
                found.push(TermDrift {
                    source: analysis.term.clone(),
                    glossary: Some(target.clone()),
                    paragraphs: analysis.total,
                    han_viet: has_han_viet(&analysis.term, &renderings),
                    capitalized: capitalized_mid(&everyone, &renderings),
                    separation: separation(&analysis.using, &others),
                    clustering: clustering(&labels),
                    renderings,
                });
            }
            None if renderings.len() < 2 => {
                // Một cách dịch nhưng lúc viết hoa lúc không (Thánh nữ / thánh nữ) — chỉ xét khi đã thấy hơn một cách viết.
                let first = &analysis.kept[0];
                if first.forms.len() > 1 {
                    found.extend(case_report(&analysis, &analysis.lines_of(first), &first.phrase));
                }
            }
            None => {
                let groups: Vec<Vec<&Line>> = analysis.kept.iter().map(|c| analysis.lines_of(c)).collect();
                let others: Vec<&Line> = groups[1..].iter().flatten().copied().collect();
                found.push(TermDrift {
                    source: analysis.term.clone(),
                    glossary: None,
                    paragraphs: analysis.total,
                    han_viet: has_han_viet(&analysis.term, &renderings),
                    capitalized: capitalized_mid(&analysis.members, &renderings),
                    separation: separation(&groups[0], &others),
                    clustering: clustering(&labels_in_order(&groups)),
                    renderings,
                });
            }
        }
    }
    found.sort_by(|a, b| {
        let minor = |d: &TermDrift| d.renderings.iter().skip(1).map(|r| r.paragraphs).sum::<usize>();
        minor(b).cmp(&minor(a)).then(a.source.cmp(&b.source))
    });
    Ok(found)
}

/// Cách dịch các chương trước đã dùng ổn định cho một cụm lặp chưa có trong glossary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Established {
    pub source: String,
    /// Cách viết giữa câu (đầu câu buộc viết hoa nên không tính).
    pub rendering: String,
    pub paragraphs: usize,
}

/// Số cụm tối đa nhắc trong một chương.
const MAX_ESTABLISHED: usize = 8;

/// Cụm lặp có trong raw `source` của chương `id`, chưa có trong glossary, mà các chương đã dịch (trừ chính chương
/// này) dùng một cách dịch cho ≥ nửa số đoạn, ≥4 đoạn, ở ≥2 chương. Ưu tiên cụm riêng của truyện, rồi cụm gặp
/// nhiều. Mỗi lượt agy mới chọn lại cách dịch cho thuật ngữ không có trong glossary — nhắc cách cũ để không trôi.
pub fn established_renderings(paths: &StoryPaths, story: &StoryConfig, id: &str, source: &str) -> Result<Vec<Established>> {
    let (ids, mut lines) = load_lines(paths)?;
    if let Some(current) = ids.iter().position(|other| other == id) {
        lines.retain(|line| line.chapter != current);
    }
    if lines.is_empty() {
        return Ok(vec![]);
    }
    let glossary = glossary_entries(story);
    let names = name_keys(&glossary);
    let within = grams_of(source, &NameMask::new(&names));
    // Cụm dính khoá glossary (天幕下 → "Thiên Mạc": glossary đã lo) hay mở / kết bằng hư từ (地盯) thì không nhắc.
    let tied = |term: &str| glossary.iter().any(|e| e.key.contains(term) || term.contains(e.key.as_str()));
    let fragment = |term: &str| {
        let edge = |c: Option<char>| c.is_some_and(|c| crate::term_hints::SPLIT_CHARS.contains(c));
        edge(term.chars().next()) || edge(term.chars().next_back())
    };
    let terms: Vec<(String, Option<String>)> = candidate_terms(&lines, &names, Some(&within))
        .into_iter()
        .filter(|term| !tied(term) && !fragment(term))
        .map(|term| (term, None))
        .collect();
    let mut found: Vec<(bool, Established)> = Vec::new();
    for analysis in analyse(&lines, &glossary, terms) {
        let first = &analysis.kept[0];
        let mine = analysis.lines_of(first);
        let chapters: HashSet<usize> = mine.iter().map(|line| line.chapter).collect();
        if first.matched.len() < 4 || first.matched.len() * 2 < analysis.members.len() || chapters.len() < 2 {
            continue;
        }
        // Cụm truyện mạng nào cũng gặp (站起身 "đứng dậy", 修士 "tu sĩ") model vốn dịch ổn định — chỉ nhắc khi các
        // chương trước đã dịch lệch nhau (侍女 thị nữ / hầu gái).
        let novel_common = crate::term_hints::NOVEL_COMMON.contains(analysis.term.as_str());
        if novel_common && analysis.kept.len() < 2 {
            continue;
        }
        let text = mid_sentence_forms(&mine, &first.phrase)
            .into_iter()
            .next()
            .map(|(form, _)| form)
            .unwrap_or_else(|| rendering(first, &analysis.members, &ids).text);
        found.push((!novel_common, Established { source: analysis.term.clone(), rendering: text, paragraphs: first.matched.len() }));
    }
    found.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.paragraphs.cmp(&a.1.paragraphs)).then(a.1.source.cmp(&b.1.source)));
    Ok(found.into_iter().take(MAX_ESTABLISHED).map(|(_, established)| established).collect())
}

/// Mục nhắc cách dịch cũ cho phần riêng của chương (rỗng khi không có cụm nào hoặc đọc lỗi — không chặn phát chương).
pub fn established_note(paths: &StoryPaths, story: &StoryConfig, id: &str, source: &str) -> String {
    let found = established_renderings(paths, story, id, source).unwrap_or_default();
    if found.is_empty() {
        return String::new();
    }
    let list: Vec<String> = found.iter().map(|e| format!("- {} → {} ({} đoạn)", e.source, e.rendering, e.paragraphs)).collect();
    format!(
        "\n# Cụm đã dịch ở các chương trước\n\nCác cụm lặp dưới đây chưa có trong từ điển nhưng các chương trước đã dịch thống nhất — giữ đúng cách dịch này (cả hoa/thường), chỉ đổi khi ở câu này cụm mang nghĩa khác hẳn:\n{}\n",
        list.join("\n")
    )
}
