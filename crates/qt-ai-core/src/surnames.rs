//! Họ đọc khác âm thường (段 Đoàn, không phải Đoạn): đọc bảng "Họ đọc khác âm thường" của prompt gốc để sửa tên
//! người mới khai sai họ lúc chốt chương (`commands::accept`) và để lint báo mục glossary sai họ. Review 9 truyện
//! 2026-12-04: Thiên Long học 段 → "Đoạn" vào glossary từ chương đầu, các chương sau theo glossary ra ~2730 chỗ sai.

/// Một dòng bảng: họ (chữ Hán), âm đúng, các âm sai hay gặp.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurnameRule {
    pub han: String,
    pub right: String,
    pub wrong: Vec<String>,
}

const TABLE_HEADING: &str = "#### Họ đọc khác âm thường";

/// Bảng họ trong prompt gốc (rỗng nếu prompt không có — truyện tên phương Tây). Họ kép xếp trước họ đơn để `单于`
/// không bị xét như họ `单`.
pub fn surname_rules(base: &str) -> Vec<SurnameRule> {
    let Some(start) = base.find(TABLE_HEADING) else { return vec![] };
    let mut rules = Vec::new();
    let mut in_table = false;
    for line in base[start + TABLE_HEADING.len()..].lines() {
        let line = line.trim();
        if !line.starts_with('|') {
            if in_table {
                break;
            }
            continue;
        }
        in_table = true;
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        let [han, right, wrong] = cells[..] else { continue };
        if han == "Họ" || han.starts_with('-') {
            continue;
        }
        let split = |cell: &str| cell.split('/').map(|part| part.trim().to_string()).filter(|part| !part.is_empty()).collect::<Vec<_>>();
        let (hans, rights, wrongs) = (split(han), split(right), split(wrong));
        if hans.len() > 1 && rights.len() == hans.len() && wrongs.len() == hans.len() {
            // Họ kép: `尉迟 / 万俟 | Uất Trì / Mặc Kỳ | Úy Trì / Vạn Sĩ` — cột xếp theo thứ tự chữ Hán.
            for ((han, right), wrong) in hans.into_iter().zip(rights).zip(wrongs) {
                rules.push(SurnameRule { han, right, wrong: vec![wrong] });
            }
        } else if let ([han], [right]) = (&hans[..], &rights[..]) {
            // Họ đơn, có thể nhiều âm sai: `从 | Tòng | Tùng / Thung`.
            rules.push(SurnameRule { han: han.clone(), right: right.clone(), wrong: wrongs });
        }
    }
    rules.sort_by_key(|rule| std::cmp::Reverse(rule.han.chars().count()));
    rules
}

/// Tên người viết hoa từng tiếng (`Đoạn Chính Hồng`) — chức danh lọt vào names (`Khu trưởng`) thì không đụng.
fn capitalized_name(target: &str) -> bool {
    target.split_whitespace().all(|word| word.chars().next().is_some_and(char::is_uppercase))
}

/// Âm đúng của tên người `source` khi `target` mở đầu bằng âm sai của họ trong bảng; `None` nếu không phải trường hợp
/// đó (đã đúng, không phải họ trong bảng, tên gọi lặp như 乐乐, không phải tên viết hoa).
pub fn fix_name_target(rules: &[SurnameRule], source: &str, target: &str) -> Option<String> {
    let chars: Vec<char> = source.chars().collect();
    if chars.len() == 2 && chars[0] == chars[1] {
        return None;
    }
    if !capitalized_name(target) {
        return None;
    }
    let rule = rules.iter().find(|rule| source.starts_with(&rule.han))?;
    rule.wrong.iter().find_map(|wrong| {
        let rest = target.strip_prefix(wrong.as_str())?;
        (rest.is_empty() || rest.starts_with(' ')).then(|| format!("{}{rest}", rule.right))
    })
}

/// Thay `from` bằng `to` ở chỗ đứng thành chữ riêng (không dính chữ cái hai bên); trả số chỗ đã thay.
pub fn replace_name(text: &str, from: &str, to: &str) -> (String, usize) {
    let mut out = String::with_capacity(text.len());
    let mut count = 0;
    let mut rest = text;
    while let Some(at) = rest.find(from) {
        let before = rest[..at].chars().next_back().or_else(|| out.chars().next_back());
        let after = rest[at + from.len()..].chars().next();
        out.push_str(&rest[..at]);
        if before.is_some_and(char::is_alphanumeric) || after.is_some_and(char::is_alphanumeric) {
            out.push_str(from);
        } else {
            out.push_str(to);
            count += 1;
        }
        rest = &rest[at + from.len()..];
    }
    out.push_str(rest);
    (out, count)
}
