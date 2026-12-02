//! Bảng tra theo chữ Hán trong luật dịch (mục 2 thuật ngữ thể loại, 5 từ vựng, 6 khẩu ngữ: cảnh giới, vật phẩm,
//! cung đình, họ hàng, thán từ, lóng mạng…) chiếm 10–16 KB mỗi prompt mà mỗi chương chỉ chạm vài dòng. `split` rút
//! các bảng đó khỏi luật (để lại một dòng trỏ), `chapter_section` đưa lại đúng những dòng có khoá xuất hiện trong raw
//! vào phần riêng của chương. Phần luật nhờ vậy y hệt giữa các chương: động cơ API được cache phần đầu, lượt agy chỉ
//! cần đọc luật một lần (`crate::mcp`).
//!
//! Không rút: bảng mẫu chống convert (tiêu đề có "convert" — dạy cách thoát cấu trúc câu, ví dụ nào cũng có ích) và
//! bảng mà cột đầu không phải chữ Hán (bảng "Tránh dùng" khoá bằng tiếng Việt). Bảng chống convert vẫn được nhắc lại
//! ở phần riêng của chương những dòng raw có mẫu: lượt agy chỉ đọc luật một lần, chương thứ 4 của lượt đã quên
//! 半点 → "chút nào" (A/B 2026-12-02).

use regex::Regex;
use std::sync::LazyLock;

/// Tiêu đề mục bảng tra trong phần riêng của chương.
pub const LOOKUP_HEADING: &str = "\n# Bảng tra của chương\n";
/// Dòng thay chỗ bảng đã rút trong phần luật.
const PLACEHOLDER: &str = "_(bảng tra → các dòng chương này dùng tới nằm ở mục \"Bảng tra của chương\")_\n";
/// Mục level 2 có bảng tra.
const SECTIONS: [&str; 3] = ["## 2. ", "## 5. ", "## 6. "];

static HAN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{Han}+").unwrap());
static SEPARATOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\|[\s:|-]+\|\s*$").unwrap());

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookupTable {
    /// Tên bảng trong mục của chương: tiêu đề ### (› ####) gần nhất, không có thì tiêu đề mục ##.
    pub label: String,
    /// Dòng tiêu đề bảng + dòng phân cách.
    pub head: [String; 2],
    pub rows: Vec<String>,
    /// Bảng mẫu chống convert: vẫn nằm nguyên trong luật, mục của chương chỉ nhắc lại dòng raw có đủ mọi cụm Hán.
    pub reminder: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitRules {
    pub rules: String,
    pub tables: Vec<LookupTable>,
}

/// Ô đầu của dòng bảng (`| 筑基 | Trúc Cơ |` → ` 筑基 `).
fn first_cell(row: &str) -> &str {
    row.trim_start().strip_prefix('|').and_then(|rest| rest.split('|').next()).unwrap_or_default()
}

#[derive(PartialEq)]
enum Kind {
    /// Rút khỏi luật, mục của chương giữ dòng raw chạm tới.
    Lookup,
    /// Giữ trong luật, mục của chương nhắc lại dòng raw có mẫu.
    Reminder,
    Keep,
}

/// Bảng theo chữ Hán: ít nhất 80% dòng dữ liệu có chữ Hán ở ô đầu. Bảng mẫu chống convert chỉ nhắc lại.
fn kind(label: &str, rows: &[&str]) -> Kind {
    let han = rows.iter().filter(|row| HAN.is_match(first_cell(row))).count();
    match (!rows.is_empty() && han * 5 >= rows.len() * 4, label.to_lowercase().contains("convert")) {
        (false, _) => Kind::Keep,
        (true, true) => Kind::Reminder,
        (true, false) => Kind::Lookup,
    }
}

pub fn split(rules: &str) -> SplitRules {
    let lines: Vec<&str> = rules.split_inclusive('\n').collect();
    let mut out = String::with_capacity(rules.len());
    let mut tables = Vec::new();
    let (mut section, mut sub, mut subsub): (Option<&str>, Option<&str>, Option<&str>) = (None, None, None);
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let text = line.trim_end();
        if text.starts_with("# ") {
            (section, sub, subsub) = (None, None, None);
        } else if let Some(heading) = text.strip_prefix("## ") {
            section = SECTIONS.iter().any(|prefix| text.starts_with(prefix)).then_some(heading);
            (sub, subsub) = (None, None);
        } else if let Some(heading) = text.strip_prefix("### ") {
            (sub, subsub) = (Some(heading), None);
        } else if let Some(heading) = text.strip_prefix("#### ") {
            subsub = Some(heading);
        }
        let table_end = lines[i..].iter().position(|l| !l.trim_start().starts_with('|')).map_or(lines.len(), |n| i + n);
        if let (Some(section), true) = (section, table_end >= i + 3 && SEPARATOR.is_match(lines.get(i + 1).copied().unwrap_or_default())) {
            let label = match (sub, subsub) {
                (Some(sub), Some(subsub)) => format!("{sub} › {subsub}"),
                (Some(sub), None) => sub.to_string(),
                _ => section.to_string(),
            };
            let rows: Vec<&str> = lines[i + 2..table_end].iter().map(|l| l.trim_end()).collect();
            let kind = kind(&label, &rows);
            if kind != Kind::Keep {
                tables.push(LookupTable {
                    label,
                    head: [lines[i].trim_end().to_string(), lines[i + 1].trim_end().to_string()],
                    rows: rows.into_iter().map(str::to_string).collect(),
                    reminder: kind == Kind::Reminder,
                });
            }
            if kind == Kind::Lookup {
                out.push_str(PLACEHOLDER);
                i = table_end;
                continue;
            }
            lines[i..table_end].iter().for_each(|l| out.push_str(l));
            i = table_end;
            continue;
        }
        out.push_str(line);
        i += 1;
    }
    SplitRules { rules: out, tables }
}

/// Dòng có khoá xuất hiện trong raw: một cụm chữ Hán bất kỳ của ô đầu; ô đầu không có chữ Hán (`666`, `yyds`) thì
/// so nguyên ô, không phân biệt hoa/thường; ô rỗng thì luôn giữ.
fn row_matches(row: &str, source: &str) -> bool {
    let cell = first_cell(row);
    let mut keys = HAN.find_iter(cell).peekable();
    if keys.peek().is_some() {
        return keys.any(|key| source.contains(key.as_str()));
    }
    let cell = cell.trim().to_lowercase();
    cell.is_empty() || source.to_lowercase().contains(&cell)
}

/// Mục bảng tra của chương; rỗng khi raw không chạm dòng nào.
pub fn chapter_section(tables: &[LookupTable], source: &str) -> String {
    let mut body = String::new();
    for table in tables {
        let rows: Vec<&String> = table
            .rows
            .iter()
            .filter(|row| match table.reminder {
                // Mẫu câu `还没……半点，反而……`: phải đủ mọi cụm, chỉ một cụm thì mẫu không khớp.
                true => {
                    let mut keys = HAN.find_iter(first_cell(row)).peekable();
                    keys.peek().is_some() && keys.all(|key| source.contains(key.as_str()))
                }
                false => row_matches(row, source),
            })
            .collect();
        if rows.is_empty() {
            continue;
        }
        let note = if table.reminder { " (nhắc lại — bảng đầy đủ ở phần luật)" } else { "" };
        body.push_str(&format!("\n## {}{note}\n{}\n{}\n", table.label, table.head[0], table.head[1]));
        rows.iter().for_each(|row| {
            body.push_str(row);
            body.push('\n');
        });
    }
    if body.is_empty() {
        return String::new();
    }
    format!(
        "{LOOKUP_HEADING}\nCác dòng của bảng tra trong \"Quy tắc dịch thuật\" mà chương này dùng tới (bảng gốc đã rút bớt dòng chương không chạm) — áp dụng như luật.\n{body}"
    )
}
