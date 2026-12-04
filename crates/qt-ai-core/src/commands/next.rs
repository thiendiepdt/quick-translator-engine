use crate::author_notes::Prepared;
use crate::error::{CoreError, Result};
use crate::paragraphs::{labeled_source_payload, paragraphs_of};
use crate::prompt::build_chapter_prompt_parts;
use crate::story::{natural_chapter_compare, StoryConfig};
use crate::story_fs::{
    load_state, load_story_config, read_raw_chapter, resolve_root, save_state, story_paths, work_file,
    write_atomic, ChapterState, ChapterStatus, StoryPaths, WorkKind,
};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct NextResult {
    pub chapter_id: String,
    pub prompt_path: PathBuf,
    /// Khoá của phần luật (y hệt giữa các chương cùng truyện, cùng thể loại): server MCP so khoá để biết agent đã
    /// đọc luật này trong lượt agy chưa.
    pub rules_key: u64,
    /// Phần riêng của chương — từ dòng `chapter_line` của file prompt tới hết: từ điển, bảng tra, nhân vật của
    /// chương, raw đánh nhãn, việc của agent.
    pub chapter_text: String,
    /// Dòng (đếm từ 1) bắt đầu phần riêng của chương trong file prompt.
    pub chapter_line: usize,
}

/// File prompt vừa ghi.
struct PromptFile {
    path: PathBuf,
    rules_key: u64,
    chapter_text: String,
    chapter_line: usize,
}

/// Agent gọi `next` bằng đường nào — quyết định dòng cuối prompt dặn gọi check ra sao.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Via {
    /// Lệnh terminal `qt-ai next`.
    Shell,
    /// Tool MCP `qt_next` (xem `crate::mcp`): dặn gọi tool `qt_check`, không chạy lệnh terminal.
    Mcp,
}

fn agent_instructions(id: &str, unpaired: &[(String, String)], hints: &str, via: Via) -> String {
    let mut lines = vec![
        "# Việc của agent sau khi dịch xong".to_string(),
        String::new(),
        format!("1. Ghi bản dịch tiếng Việt (GIỮ NGUYÊN nhãn [[n]] đầu mỗi đoạn) vào work/{id}.draft.md."),
        "2. Ghi đề xuất TÊN RIÊNG mới (nhân vật, địa danh, đồ vật/vũ khí, sinh vật, công pháp/kỹ năng)".to_string(),
        format!("   xuất hiện trong raw nhưng chưa có trong từ điển của prompt vào work/{id}.glossary.json, dạng:"),
        r#"   {"entries": [{"source": "chữ Hán trong raw", "target": "chép nguyên văn từ bản dịch", "category": "names|places|items|creatures|skills|common"}]}"#.to_string(),
        r#"   Tên NGƯỜI (category names) thêm "gender": "nam" hoặc "nữ" khi raw có căn cứ (她/他, 女/男, 姐/哥…), hoặc "biến thân" khi nhân vật đổi giới (xuyên vào / biến thành thân xác khác giới, raw gọi lúc 他 lúc 她); không chắc thì bỏ trường này."#.to_string(),
        r#"   Nhân vật đã có trong từ điển nhưng chưa nằm ở mục "Nhân vật có mặt trong chương" mà chương này lộ giới: khai {"source": "tên Hán", "category": "names", "gender": "nam|nữ|biến thân"}."#.to_string(),
        "   Chữ Hán nào đã có âm Hán-Việt trong từ điển của prompt thì tên mới chứa chữ đó phải phiên cùng âm (họ 段 đã là Đoàn thì không đề xuất Đoạn).".to_string(),
        r#"   Ngoài tên riêng, khai category "common" cho THUẬT NGỮ LẶP LẠI NHIỀU CHƯƠNG mà một từ có thể dịch nhiều kiểu: tên chỉ số, bảng, âm báo của hệ thống (面板, 好感度, 积分, 检测到), khái niệm của thế giới truyện (末世, 丧尸, 大比, 成长体), cả thuật ngữ chuyên ngành, thể loại có thật ngoài đời (y khoa 规培 → đào tạo chuẩn hóa; game 经济 → vàng; tu tiên 玉简 → ngọc giản), tên tổ chức, chương trình (督察局, 春晚 → Gala Xuân); target chép nguyên văn cách bạn vừa dịch, viết thường nếu không phải tên riêng. KHÔNG khai (kể cả vào names) từ thường, thành ngữ, lóng/meme, biệt danh trêu chọc (小辣椒), danh xưng (老X, X阿姨, X女士, X父, X母). ID tuyển thủ, tên người Hàn / Nhật / phương Tây: target giữ dạng gốc (GimGoon, Lee Ji-hoon, Inuyama Ga), không phiên Hán-Việt."#.to_string(),
        "   Bỏ qua từ thông thường (truyện nào cũng dịch như nhau), chức danh, đại từ.".to_string(),
        format!("3. Cặp xưng hô — làm cả khi không có tên mới: ghi thêm vào cùng work/{id}.glossary.json."),
        r#"   Mỗi đôi nhân vật nói chuyện trực tiếp trong chương mà chưa có ở mục "Cặp xưng hô đang dùng": {"source": "甲→乙", "target": "X–Y", "category": "addressing"} (甲, 乙 là tên nhân vật; 甲 tự xưng X, gọi 乙 là Y, đúng như bạn vừa dịch; mỗi chiều một mục)."#.to_string(),
    ];
    let line = crate::prompt::unpaired_line(unpaired);
    if !line.is_empty() {
        lines.extend(line.lines().map(|text| format!("   {text}")));
    }
    if !hints.is_empty() {
        lines.push(format!("   {hints}"));
    }
    lines.extend([
        r#"   Cặp ĐÃ CÓ mà chương này cho thấy quan hệ hai người đã khác lúc chốt cặp (đã là người yêu, đính hôn, vợ chồng, thầy trò, chủ tớ, nhận người thân, kết nghĩa, trở mặt) nên đã dịch bằng cặp khác: khai lại cặp đó với target đúng như vừa dịch và "note": "lý do ngắn", cả hai chiều."#.to_string(),
        r#"   Xưng hô chỉ của một cảnh thì dịch theo cảnh nhưng KHÔNG khai: cải trang, giả làm, đóng kịch; xưng hô trước mặt người ngoài, thuộc hạ, sứ giả; hồi tưởng, kiếp trước, dòng thời gian khác chỉ trong một cảnh; mỉa mai, trêu đùa, giận dỗi nhất thời."#.to_string(),
        format!("   {}", crate::cast::ALT_LINE_PAIR_RULE),
        r#"   Chỉ ghi {"entries": []} khi không có cả tên mới lẫn cặp xưng hô mới."#.to_string(),
        match via {
            Via::Shell => format!("4. Chạy: qt-ai check {id} (xem AGENTS.md để biết lệnh đầy đủ)."),
            Via::Mcp => format!("4. Gọi tool qt_check với id \"{id}\" (không chạy lệnh terminal): PASS thì nó tự chốt và phát luôn chương kế."),
        },
    ]);
    lines.join("\n")
}

/// Sinh + ghi work/<id>.prompt.md (luật rồi phần riêng của chương).
fn write_prompt_file(paths: &StoryPaths, story: &StoryConfig, id: &str, via: Via) -> Result<PromptFile> {
    let story = &story.for_chapter(id);
    let source = read_raw_chapter(paths, id)?;
    let base_glossary = crate::base::BaseStore::from_env().glossary(story.genre.setting);
    let cast = crate::cast::load_cast(paths);
    let parts = build_chapter_prompt_parts(&base_glossary, story, &cast, id, &source);
    // Gợi ý tiêu đề + cách dịch các chương trước đã dùng cho cụm lặp chưa có trong từ điển (chống trôi giữa lượt).
    let note = format!(
        "{}{}",
        crate::titles::title_hint_for(paths, &source),
        crate::term_drift::established_note(paths, story, id, &source)
    );
    let chapter = crate::prompt::with_chapter_note(parts.chapter, &note);
    let unpaired = crate::prompt::chapter_unpaired(&base_glossary, story, &cast, id, &source);
    let payload = labeled_source_payload(&paragraphs_of(&source));
    // Gợi ý thuật ngữ lặp nhiều chương chưa có mục (规培, 玉简…) nối sau dòng nhân vật chưa có cặp.
    let hints = crate::term_hints::hint_line(paths, story, &source);
    let chapter_text = format!("{chapter}\n\n---\n\n{payload}\n\n---\n\n{}\n", agent_instructions(id, &unpaired, &hints, via));
    let prompt_path = work_file(paths, id, WorkKind::Prompt);
    // Atomic + ép xuống đĩa: chương chỉ sang translating khi prompt đã đọc được (xem `run_next`).
    write_atomic(&prompt_path, &format!("{}{chapter_text}", parts.rules))?;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(&parts.rules, &mut hasher);
    Ok(PromptFile {
        path: prompt_path,
        rules_key: std::hash::Hasher::finish(&hasher),
        chapter_line: parts.rules.matches('\n').count() + 1,
        chapter_text,
    })
}

fn issued(chapter_id: String, file: PromptFile) -> NextResult {
    NextResult {
        chapter_id,
        prompt_path: file.path,
        rules_key: file.rules_key,
        chapter_text: file.chapter_text,
        chapter_line: file.chapter_line,
    }
}

pub fn run_next(root: &Path) -> Result<NextResult> {
    run_next_via(root, Via::Shell)
}

pub fn run_next_via(root: &Path, via: Via) -> Result<NextResult> {
    let paths = story_paths(&resolve_root(root));
    let mut state = load_state(&paths)?;
    let story = load_story_config(&paths)?;

    let pending: Vec<String> = state
        .chapters
        .iter()
        .filter(|(_, chapter)| chapter.status == ChapterStatus::Translating)
        .map(|(id, _)| id.clone())
        .collect();
    if !pending.is_empty() {
        // Phiên trước chết mất work/*.prompt.md của chương đang translating → phát lại đúng chương đó,
        // không đụng reviewRound/status.
        if let Some(lost) = pending.iter().find(|id| !work_file(&paths, id, WorkKind::Prompt).exists()) {
            let file = write_prompt_file(&paths, &story, lost, via)?;
            return Ok(issued(lost.clone(), file));
        }
        return Err(CoreError::InvalidState(format!(
            "Chương {} đang translating chưa chốt — chạy check/accept/skip trước khi lấy chương mới.",
            pending.join(", ")
        )));
    }

    let mut queued: Vec<String> = state
        .chapters
        .iter()
        .filter(|(_, chapter)| chapter.status == ChapterStatus::Queued)
        .map(|(id, _)| id.clone())
        .collect();
    queued.sort_by(|a, b| natural_chapter_compare(a, b));
    // Chương toàn lời tác giả (xin nghỉ, cảm ngôn lên kệ…) bỏ qua luôn; khối lời tác giả cuối chương cắt khỏi raw
    // trước khi dựng prompt (xem `author_notes`).
    let mut next_id = None;
    for id in queued {
        match crate::author_notes::prepare_chapter(&paths, &id)? {
            Prepared::Skip(reason) => {
                state.chapters.insert(
                    id,
                    ChapterState { status: ChapterStatus::Skipped, reason: Some(reason), ..ChapterState::fresh(ChapterStatus::Skipped) },
                );
                save_state(&paths, &state)?;
            }
            Prepared::Ready | Prepared::Trimmed(_) => {
                next_id = Some(id);
                break;
            }
        }
    }
    let Some(next_id) = next_id else {
        return Err(CoreError::InvalidState(
            "Không còn chương nào trong hàng đợi — chạy qt-ai status để xem tổng kết.".to_string(),
        ));
    };

    let file = write_prompt_file(&paths, &story, &next_id, via)?;
    state.chapters.insert(next_id.clone(), ChapterState::fresh(ChapterStatus::Translating));
    save_state(&paths, &state)?;
    Ok(issued(next_id, file))
}
