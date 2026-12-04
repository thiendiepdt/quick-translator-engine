//! Lời tác giả trong raw — không phải nội dung truyện, dịch ra rồi lọt vào bản phát hành (review 9 truyện
//! 2026-12-04: Già Thiên 40 chương có khối xin phiếu / quảng cáo, Thiên Ma 9 chương toàn lời tác giả + "(Hết chương)"
//! mọi chương, Thiên Long 2 file thông báo lên kệ / xin nghỉ).
//!
//! Nhận diện chặt để không ăn nhầm truyện: `第12章 请假` trong truyện học đường, tính năng "打赏" / "月票榜" trong truyện
//! livestream, dòng hệ thống `【…】` là nội dung thật. Áp lúc phát chương (`commands::next`, dùng chung cho động cơ
//! API): chương toàn lời tác giả chuyển `skipped`, khối cuối chương cắt khỏi raw (phần cắt lưu `notes/<id>.txt`).

use crate::error::Result;
use crate::paragraphs::paragraphs_of;
use crate::story_fs::{read_raw_chapter, write_atomic, StoryPaths};
use regex::Regex;
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawNotes {
    Clean,
    /// Cả chương là lời tác giả; kèm lý do ngắn.
    WholeChapter(String),
    /// Từ đoạn (chỉ số 0-based, tính cả tiêu đề) này tới hết là lời tác giả.
    Trailing(usize),
}

/// Tiêu đề có dấu hiệu chương lời tác giả (cảm ngôn lên kệ, xin nghỉ, thông báo, kết truyện…).
static NOTE_TITLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"感言|请假|通知|公告|后记|碎碎念|作者的话|作者有话|断更|停更|新书|致歉|单章|上架|完本|完结").unwrap());
/// Tác giả nói với độc giả về chuyện viết / đăng truyện. Không gồm 打赏, 月票, 推荐票, 收藏 đứng trơn: đó có thể là
/// tính năng trong truyện.
static AUTHOR_SELF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"书友|读者|大佬们|作者|本人|码字|上架|全勤|签约|断更|停更|加更|请假|更新|本书|这本书|新书|追读|订阅|首订|均订").unwrap()
});
/// Lời xin phiếu / cảm ơn tặng thưởng / báo cập nhật — chỉ dạng cụ thể của tác giả.
static PLEA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"求(?:月票|推荐票|推荐|收藏|追读|订阅|首订|打赏|票|支持|评论|全订)|感谢.{0,20}(?:打赏|月票|推荐票|盟主|订阅)|爆更|加更|欠更|书友群|QQ群|新书(?:[^包本桌架]|$)")
        .unwrap()
});
static PS_START: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^[（(\[【]?\s*(?:p\.?\s?s\b|ＰＳ)").unwrap());
/// Dấu kết chương của nền tảng: （本章完）, (完), 未完待续.
static END_MARK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[（(]?\s*(?:本章完|完|未完待续|待续)\s*[）)]?$").unwrap());
/// Chữ chỉ tác giả mới nói với độc giả về chuyện đăng truyện (Già Thiên: 养书, 催更, 读完率, "明天更新"…). Không gồm
/// 月票 / 评论区 / 上架 / 订阅 đứng trơn: truyện livestream, thiên mạc, kinh doanh dùng các chữ này trong lời kể.
static TAIL_STRONG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"养书|催更|追读|完读率|读完率|爆更|加更|多更|再更一章|晚更|断更|码字|书友|小作者|作者君|作者菌|本书首发|首订|均订|如题|(?:今天|明天|今晚|稍后|晚点|后天).{0,6}更新|更新.{0,4}(?:晚了|延迟)")
        .unwrap()
});
/// Chữ hay gặp trong lời tác giả nhưng cũng gặp trong truyện: chỉ kéo đoạn ngắn vào khối đã có chữ mạnh, không đứng
/// đầu khối.
static TAIL_WEAK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)大佬|大家|兄弟们|各位|抱歉|不好意思|呜呜|跪求|跪下|磕头|本书|作者|评论|好评|今天|明天|一章|两章|三章|票|更新|水|ps").unwrap()
});

/// Đoạn mở bằng ngoặc thoại: lời nhân vật, không phải lời tác giả.
fn dialogue(text: &str) -> bool {
    text.starts_with(['“', '「', '『', '"', '‘'])
}

/// Đoạn là lời tác giả cuối chương. Dòng hệ thống `【…】` là của truyện, trừ khi mở đầu bằng PS.
fn note_paragraph(paragraph: &str) -> bool {
    let text = paragraph.trim();
    if PS_START.is_match(text) || END_MARK.is_match(text) {
        return true;
    }
    let system_line = text.contains('【') && text.contains('】');
    if dialogue(text) || system_line {
        return false;
    }
    PLEA.is_match(text) || TAIL_STRONG.is_match(text)
}

/// Đoạn ngắn có chữ hay gặp trong lời tác giả — chỉ tính khi đứng giữa / sau đoạn lời tác giả rõ ràng.
fn weak_note(paragraph: &str) -> bool {
    let text = paragraph.trim();
    !dialogue(text) && text.chars().count() <= 80 && TAIL_WEAK.is_match(text)
}

/// Dòng ngăn cách đi kèm khối lời tác giả ("……", "——", "***").
fn filler(paragraph: &str) -> bool {
    let text = paragraph.trim();
    !text.is_empty() && text.chars().all(|c| matches!(c, '…' | '.' | '。' | '-' | '—' | '=' | '*' | '~' | '～' | ' '))
}

/// Số từ tác giả khác nhau xuất hiện trong các đoạn.
fn author_words(paragraphs: &[String]) -> usize {
    let mut seen = std::collections::HashSet::new();
    for paragraph in paragraphs {
        for found in AUTHOR_SELF.find_iter(paragraph).chain(TAIL_STRONG.find_iter(paragraph)) {
            seen.insert(found.as_str().to_string());
        }
    }
    seen.len()
}

/// Nhận diện lời tác giả trong các đoạn của một chương raw (đoạn đầu là tiêu đề).
pub fn detect(paragraphs: &[String]) -> RawNotes {
    let Some((title, body)) = paragraphs.split_first() else { return RawNotes::Clean };
    if body.is_empty() {
        return RawNotes::Clean;
    }
    let talks = |p: &String| !dialogue(p.trim()) && (AUTHOR_SELF.is_match(p) || note_paragraph(p));
    let words = author_words(body);
    // Cả chương: tiêu đề có dấu hiệu, thân ngắn và có ≥2 từ tác giả nói với độc giả; hoặc thân rất ngắn, mở đầu bằng
    // lời tác giả và ≥ một nửa số đoạn là lời tác giả.
    if let Some(marker) = NOTE_TITLE.find(title).filter(|_| body.len() <= 60 && words >= 2) {
        return RawNotes::WholeChapter(format!("tiêu đề {}", marker.as_str()));
    }
    let talking = body.iter().filter(|p| talks(p)).count();
    if body.len() <= 20 && words >= 2 && talks(&body[0]) && talking * 2 >= body.len() {
        return RawNotes::WholeChapter("cả chương tác giả nói với độc giả".to_string());
    }
    // Khối cuối chương: dãy đoạn cuối gồm lời tác giả rõ ràng, đoạn ngắn có chữ hay gặp trong lời tác giả và dòng
    // ngăn; có ít nhất một đoạn lời tác giả rõ ràng, không quá 12 đoạn, phía trước còn ít nhất một đoạn nội dung.
    let mut start = paragraphs.len();
    let mut notes = 0;
    while start > 1 {
        let paragraph = &paragraphs[start - 1];
        if note_paragraph(paragraph) {
            notes += 1;
        } else if !filler(paragraph) && !weak_note(paragraph) {
            break;
        }
        start -= 1;
    }
    // Đoạn chữ yếu đứng đầu khối có thể là câu truyện ("大家小心！") — trả lại cho truyện. Dòng ngăn thì giữ trong khối.
    while start < paragraphs.len() && !note_paragraph(&paragraphs[start]) && !filler(&paragraphs[start]) {
        start += 1;
    }
    let tail = paragraphs.len() - start;
    if notes == 0 || tail > 12 {
        return RawNotes::Clean;
    }
    if start < 2 {
        // Cả thân là khối lời tác giả (vd. "第47章 请假" + một đoạn xin lỗi + （本章完））.
        return if words >= 1 { RawNotes::WholeChapter("cả chương tác giả nói với độc giả".to_string()) } else { RawNotes::Clean };
    }
    RawNotes::Trailing(start)
}

/// Việc cần làm với chương trước khi phát cho model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Prepared {
    Ready,
    /// Chương toàn lời tác giả: bỏ qua, kèm lý do ghi vào state.
    Skip(String),
    /// Đã cắt `n` đoạn lời tác giả cuối chương khỏi raw.
    Trimmed(usize),
}

/// Byte bắt đầu dòng không rỗng thứ `index` (0-based) của `text`.
fn paragraph_offset(text: &str, index: usize) -> Option<usize> {
    let mut seen = 0;
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if !line.trim().is_empty() {
            if seen == index {
                return Some(offset);
            }
            seen += 1;
        }
        offset += line.len();
    }
    None
}

/// Xét raw của chương `id` trước khi dịch: chương toàn lời tác giả → `Skip` (ghi `notes/<id>.skipped`; lần sau chương
/// quay lại hàng đợi thì dịch); khối lời tác giả cuối chương → cắt khỏi raw/<id>.txt (giữ nguyên phần trước, phần cắt
/// nối vào `notes/<id>.txt` để xem lại / khôi phục) → `Trimmed`.
pub fn prepare_chapter(paths: &StoryPaths, id: &str) -> Result<Prepared> {
    let raw = read_raw_chapter(paths, id)?;
    let paragraphs = paragraphs_of(&raw);
    let notes_dir = paths.root.join("notes");
    let create_notes_dir = || {
        std::fs::create_dir_all(&notes_dir).map_err(|source| crate::error::CoreError::Io { path: notes_dir.clone(), source })
    };
    match detect(&paragraphs) {
        RawNotes::Clean => Ok(Prepared::Ready),
        RawNotes::WholeChapter(why) => {
            // Đã bỏ qua một lần mà chương lại vào hàng đợi = người dùng bấm dịch lại vì nhận nhầm: dịch.
            let marker = notes_dir.join(format!("{id}.skipped"));
            if marker.exists() {
                return Ok(Prepared::Ready);
            }
            create_notes_dir()?;
            write_atomic(&marker, &format!("{why}\n"))?;
            Ok(Prepared::Skip(format!("Lời tác giả, không phải chương truyện ({why})")))
        }
        RawNotes::Trailing(start) => {
            let Some(cut) = paragraph_offset(&raw, start) else { return Ok(Prepared::Ready) };
            create_notes_dir()?;
            let notes_path = notes_dir.join(format!("{id}.txt"));
            let previous = std::fs::read_to_string(&notes_path).unwrap_or_default();
            write_atomic(&notes_path, &format!("{previous}{}\n", raw[cut..].trim_end()))?;
            write_atomic(&paths.raw_dir.join(format!("{id}.txt")), &format!("{}\n", raw[..cut].trim_end()))?;
            Ok(Prepared::Trimmed(paragraphs.len() - start))
        }
    }
}
