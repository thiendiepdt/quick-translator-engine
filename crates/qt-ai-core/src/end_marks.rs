//! Dấu kết chương của nền tảng đứng riêng một đoạn (`（本章完）`, `(完)`, `未完待续`): không phải lời ai viết, dịch ra chỉ
//! thành "(Hết chương)" ở mọi chương (review 2026-12-04, Thiên Ma). Bỏ khỏi raw trước khi dựng prompt; phần bỏ nối vào
//! `notes/<id>.txt` để xem lại / khôi phục.
//!
//! Lời tác giả — cảm ngôn, xin nghỉ, quảng cáo sách mới, xin phiếu, PS — KHÔNG đụng tới: nền tảng phát hành yêu cầu
//! dịch đủ mọi chương, đủ nội dung (user chốt 2026-12-05). Bản 1.0.39 từng bỏ qua cả chương lời tác giả và cắt khối lời
//! tác giả cuối chương; đã gỡ — bộ nhận diện còn trong lịch sử commit 9e9c1c2 nếu cần dùng lại để cảnh báo.

use crate::error::Result;
use crate::story_fs::{read_raw_chapter, write_atomic, StoryPaths};
use regex::Regex;
use std::sync::LazyLock;

static END_MARK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[（(]?\s*(?:本章完|完|未完待续|待续)\s*[）)]?$").unwrap());

/// Đoạn chỉ là dấu kết chương.
pub fn is_end_mark(paragraph: &str) -> bool {
    END_MARK.is_match(paragraph.trim())
}

/// Bỏ khỏi `raw/<id>.txt` mọi đoạn (trừ tiêu đề) chỉ là dấu kết chương, kể cả khi PS / lời tác giả đứng sau nó — các
/// đoạn đó vẫn giữ để dịch. Phần bỏ nối vào `notes/<id>.txt`. Trả số đoạn đã bỏ (0 = không đổi file).
pub fn strip_end_marks(paths: &StoryPaths, id: &str) -> Result<usize> {
    let raw = read_raw_chapter(paths, id)?;
    let mut kept = String::with_capacity(raw.len());
    let mut removed = Vec::new();
    let mut paragraph = 0;
    for line in raw.split_inclusive('\n') {
        if line.trim().is_empty() {
            kept.push_str(line);
            continue;
        }
        if paragraph > 0 && is_end_mark(line) {
            removed.push(line.trim().to_string());
        } else {
            kept.push_str(line);
        }
        paragraph += 1;
    }
    if removed.is_empty() {
        return Ok(0);
    }
    let notes_dir = paths.root.join("notes");
    std::fs::create_dir_all(&notes_dir).map_err(|source| crate::error::CoreError::Io { path: notes_dir.clone(), source })?;
    let notes_path = notes_dir.join(format!("{id}.txt"));
    let previous = std::fs::read_to_string(&notes_path).unwrap_or_default();
    write_atomic(&notes_path, &format!("{previous}{}\n", removed.join("\n")))?;
    write_atomic(&paths.raw_dir.join(format!("{id}.txt")), &format!("{}\n", kept.trim_end()))?;
    Ok(removed.len())
}
