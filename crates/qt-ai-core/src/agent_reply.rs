//! Lời đáp của các lệnh vòng dịch (next/check/accept/skip/retry/status) — chữ và mã thoát dùng chung cho CLI
//! `qt-ai` (mã 0 in stdout, khác 0 in stderr) và tool MCP (`crate::mcp`: mã khác 0 thành `isError`).

use crate::commands::accept::run_accept;
use crate::commands::check::run_check;
use crate::commands::next::{run_next_via, Via};
use crate::commands::retry::run_retry;
use crate::commands::skip::run_skip;
use crate::commands::status::run_status;
use crate::error::{CoreError, Result};
use crate::story::natural_chapter_compare;
use crate::story_fs::{load_state, resolve_root, story_paths, ChapterStatus};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    /// Mã thoát của CLI: 0 ổn, 1 check FAIL còn lượt sửa, 2 check quá số vòng review.
    pub code: i32,
    pub text: String,
}

impl Reply {
    fn ok(text: impl Into<String>) -> Reply {
        Reply { code: 0, text: text.into() }
    }
}

/// Tham số id để model chép nguyên văn: id là tên file raw, có khi dài ("Chương 0039 - 第39章 …").
fn id_args(id: &str) -> String {
    serde_json::json!({"id": id}).to_string()
}

/// Tham số của các chương đang dịch dở, theo thứ tự chương; rỗng khi không có chương nào.
fn translating_args(root: &Path) -> Result<String> {
    let state = load_state(&story_paths(&resolve_root(root)))?;
    let mut ids: Vec<&String> =
        state.chapters.iter().filter(|(_, chapter)| chapter.status == ChapterStatus::Translating).map(|(id, _)| id).collect();
    ids.sort_by(|a, b| natural_chapter_compare(a, b));
    Ok(ids.into_iter().map(|id| id_args(id)).collect::<Vec<_>>().join(", "))
}

/// Id sai thì chỉ cho model id đúng để nó tự gọi lại, không đoán theo số: số trong tên file và tên chương có thể
/// lệch nhau, trùng nhau hoặc là mã truyện, đoán nhầm thì `qt_retry` / `qt_skip` đụng vào chương đang lành.
fn require_exact_id(root: &Path, id: &str) -> Result<()> {
    let state = load_state(&story_paths(&resolve_root(root)))?;
    if state.chapters.contains_key(id) {
        return Ok(());
    }
    let pending = translating_args(root)?;
    if pending.is_empty() {
        return Ok(()); // Không có gì để gợi ý: lệnh tự báo lỗi như thường.
    }
    Err(CoreError::StoryNotFound(format!("Không có chương \"{id}\". Chương đang dịch dở: {pending} — gọi lại với đúng id này.")))
}

pub fn next(root: &Path, via: Via) -> Result<Reply> {
    next_in_run(root, via, None).map(|(reply, _)| reply)
}

/// Phần riêng của chương dài hơn mức này thì không gửi kèm trong kết quả tool (agy cắt kết quả quá "per-step
/// token limit") mà trỏ agent đọc file prompt từ dòng bắt đầu phần riêng.
pub const INLINE_CHAPTER_MAX_BYTES: usize = 30_000;

/// Những gì chương vừa phát nạp vào ngữ cảnh của lượt agy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Delivered {
    /// Số byte prompt agent đọc vào (cả file, hoặc chỉ phần riêng khi luật đã đọc trong lượt).
    pub bytes: u64,
    /// Khoá phần luật của chương (`NextResult::rules_key`).
    pub rules_key: u64,
}

/// Như `next`, cho server MCP (một server sống suốt một lượt agy). `rules_read`: khoá phần luật agent đã đọc trong
/// lượt này. Cùng khoá thì chỉ phát phần riêng của chương — gửi kèm luôn trong lời đáp, hoặc trỏ đọc file từ dòng
/// bắt đầu phần riêng khi quá dài; luật (~55–70 KB) không nạp lại vào ngữ cảnh lần nữa.
pub fn next_in_run(root: &Path, via: Via, rules_read: Option<u64>) -> Result<(Reply, Delivered)> {
    let result = match run_next_via(root, via) {
        Ok(result) => result,
        // Phiên mới vào lại chương dở chỉ có câu báo này để biết id, thiếu tham số thì model tự rút gọn id rồi kẹt.
        Err(CoreError::InvalidState(message)) if via == Via::Mcp => {
            let pending = translating_args(root).unwrap_or_default();
            return Err(CoreError::InvalidState(if pending.is_empty() {
                message
            } else {
                format!("{message}\nTham số cho qt_check: {pending}")
            }));
        }
        Err(error) => return Err(error),
    };
    let id = &result.chapter_id;
    let args = if via == Via::Mcp { format!("\nTham số cho qt_check: {}", id_args(id)) } else { String::new() };
    let chapter_bytes = result.chapter_text.len() as u64;
    let delivered = |bytes| Delivered { bytes, rules_key: result.rules_key };
    if rules_read != Some(result.rules_key) {
        let text = format!("Chương {id} → đọc prompt tại: {}{args}", result.prompt_path.display());
        let bytes = std::fs::metadata(&result.prompt_path).map(|meta| meta.len()).unwrap_or(0);
        return Ok((Reply::ok(text), delivered(bytes)));
    }
    let same_rules = "luật dịch y hệt prompt chương đầu lượt (đã đọc, KHÔNG đọc lại file prompt)";
    let text = if result.chapter_text.len() <= INLINE_CHAPTER_MAX_BYTES {
        format!(
            "Chương {id} — {same_rules}. Phần riêng của chương nằm ngay dưới: dịch theo luật đó cộng phần này, ghi bản \
dịch và glossary như mục \"Việc của agent\" ở cuối.{args}\n{}",
            result.chapter_text
        )
    } else {
        format!(
            "Chương {id} — {same_rules}. Phần riêng của chương dài nên không gửi kèm: đọc {} TỪ DÒNG {} tới hết, KHÔNG \
đọc phần trước dòng đó.{args}",
            result.prompt_path.display(),
            result.chapter_line
        )
    };
    Ok((Reply::ok(text), delivered(chapter_bytes)))
}

pub fn check(root: &Path, id: &str) -> Result<Reply> {
    check_reply(root, id, false)
}

/// Như `check`, PASS (kể cả chốt kèm cảnh báo) thì chốt luôn: agent nào cũng accept ngay sau PASS, gộp lại bớt
/// một lượt gọi model mỗi chương (server MCP).
pub fn check_and_accept(root: &Path, id: &str) -> Result<Reply> {
    check_reply(root, id, true)
}

fn check_reply(root: &Path, id: &str, then_accept: bool) -> Result<Reply> {
    require_exact_id(root, id)?;
    let result = run_check(root, id)?;
    if result.pass && then_accept {
        let head = if result.accepted_with_warnings {
            format!("Chương {id} hết vòng review, còn {} vi phạm rule → chốt kèm cảnh báo.", result.violations.len())
        } else {
            format!("Chương {id} PASS (ratio {:.2}).", result.ratio)
        };
        return Ok(Reply::ok(format!("{head}\n{}", accept(root, id, false)?.text)));
    }
    if result.pass {
        return Ok(Reply::ok(if result.accepted_with_warnings {
            format!("Chương {id} hết vòng review, còn {} vi phạm rule → chốt kèm cảnh báo. Chạy accept.", result.violations.len())
        } else {
            format!("Chương {id} PASS (ratio {:.2}) — chạy accept.", result.ratio)
        }));
    }
    if result.escalated_to_error {
        return Ok(Reply { code: 2, text: format!("Chương {id} quá số vòng review → error. Xem qt-ai status.") });
    }
    Ok(Reply {
        code: 1,
        text: format!(
            "Chương {id} FAIL: thiếu {} đoạn, {} vi phạm, ratio {:.2}.\nSửa theo: {}",
            result.missing.len(),
            result.violations.len(),
            result.ratio,
            result.review_path.map(|p| p.display().to_string()).unwrap_or_default()
        ),
    })
}

pub fn accept(root: &Path, id: &str, force: bool) -> Result<Reply> {
    require_exact_id(root, id)?;
    // qt_check đã tự chốt khi PASS: agent theo thói quen gọi thêm accept thì báo đã xong, không chấm lại bản nháp.
    let done = load_state(&story_paths(&resolve_root(root)))?.chapters.get(id).is_some_and(|c| c.status == ChapterStatus::Done);
    if done && !force {
        return Ok(Reply::ok(format!("Chương {id} đã chốt rồi — không cần accept lại.")));
    }
    let result = run_accept(root, id, force)?;
    let mut lines = vec![format!("Đã chốt {} (+{} glossary mới).", result.out_path.display(), result.added_glossary)];
    lines.extend(result.cast_notes.iter().map(|note| format!("Bảng nhân vật: {note}")));
    if !result.glossary_fixes.is_empty() {
        lines.push(format!("Tự sửa theo glossary: {}", result.glossary_fixes.join(", ")));
    }
    if result.self_ref_fixes > 0 {
        lines.push(format!("Tự xưng bản → bổn: {} chỗ", result.self_ref_fixes));
    }
    lines.extend(result.pending_notes.iter().map(|note| format!("Glossary nghi trùng: {note}")));
    if result.convert_fixes > 0 {
        lines.push(format!("Bỏ \"mà nói\" sau \"đối với X\": {} chỗ", result.convert_fixes));
    }
    // Dòng kiểm tra VN không lưu vào state nên đáp thẳng; cảnh báo còn lại xem ở status.
    let (vn, stored): (Vec<&String>, Vec<&String>) =
        result.warnings.iter().partition(|w| w.starts_with(crate::vn_check::VN_WARNING_PREFIX));
    lines.extend(vn.into_iter().cloned());
    if !stored.is_empty() {
        lines.push(format!("Kèm {} cảnh báo — xem qt-ai status.", stored.len()));
    }
    Ok(Reply::ok(lines.join("\n")))
}

pub fn skip(root: &Path, id: &str, reason: &str) -> Result<Reply> {
    require_exact_id(root, id)?;
    run_skip(root, id, reason)?;
    Ok(Reply::ok(format!("Đã skip chương {id}.")))
}

pub fn retry(root: &Path, id: &str) -> Result<Reply> {
    require_exact_id(root, id)?;
    run_retry(root, id)?;
    Ok(Reply::ok(format!("Đã đưa chương {id} về hàng đợi — next sẽ phát lại nó.")))
}

pub fn status(root: &Path) -> Result<Reply> {
    Ok(Reply::ok(run_status(root)?))
}
