use crate::cast::{apply_address_changes, filter_new_pairs, learn_genders, load_cast, save_cast};
use crate::check::{fix_glossary_drifts, refresh_han_warnings};
use crate::commands::check::{assemble_draft, run_check_readonly};
use crate::error::{CoreError, Result};
use crate::glossary::{
    append_auto_glossary, collect_glossary_keys, drop_conflicting_readings, resolve_auto_glossary_enabled,
    sanitize_extracted, ExtractedPair,
};
use crate::paragraphs::{format_translation, strip_markers};
use crate::prompt::TranslationGlossary;
use crate::story_fs::{
    load_state, load_story_config, now_ms, read_raw_chapter, read_text, resolve_root, save_state,
    save_story_config, story_paths, work_file, write_atomic, ChapterState, ChapterStatus, StoryPaths, WorkKind, WORK_KINDS,
};
use crate::titles::{first_line, load_titles, replace_first_line, save_titles, settle_title, tidy_chapter_title};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct AcceptResult {
    pub out_path: PathBuf,
    pub added_glossary: usize,
    pub warnings: Vec<String>,
    /// Ghi chú bảng nhân vật khi chốt: đổi xưng hô theo mốc chương, khai giới ngược.
    pub cast_notes: Vec<String>,
    /// Tên lệch dấu so với glossary đã tự sửa trước khi ghi out (`"sai → đúng"`).
    pub glossary_fixes: Vec<String>,
    /// Số chỗ tự xưng `bản X` đã đổi thành `bổn X` (bổn cung, bổn tọa…).
    pub self_ref_fixes: usize,
    /// Số chỗ `đối với X mà nói` đã bỏ `mà nói`.
    pub convert_fixes: usize,
    /// Mục glossary mới nghi trùng mục cũ (gõ nhầm đồng âm, đảo chữ…) — đã vào hàng chờ hỏi người dùng.
    pub pending_notes: Vec<String>,
}

/// Người dùng sửa tay out/<id>.txt: cảnh báo chữ Hán của chương đã chốt tính lại theo `text`. Trả true nếu
/// state đổi, để giao diện nạp lại; không đổi thì không ghi state.json.
pub fn sync_han_warnings(root: &Path, id: &str, text: &str) -> Result<bool> {
    let paths = story_paths(&resolve_root(root));
    let mut state = load_state(&paths)?;
    let Some(chapter) = state.chapters.get_mut(id).filter(|chapter| chapter.status == ChapterStatus::Done) else {
        return Ok(false);
    };
    let stored = chapter.warnings.clone().unwrap_or_default();
    let fresh = refresh_han_warnings(&stored, text);
    if fresh == stored {
        return Ok(false);
    }
    chapter.warnings = (!fresh.is_empty()).then_some(fresh);
    chapter.updated_at = now_ms();
    save_state(&paths, &state)?;
    Ok(true)
}

/// Mục mới nghi trùng mục cũ → thêm câu hỏi vào `glossary-pending.json` (mục vẫn vào glossary như trước).
fn queue_similar(paths: &StoryPaths, glossary: &crate::story::Glossary, pairs: &[ExtractedPair], id: &str) -> Result<Vec<String>> {
    use crate::glossary_pending::{save_pending, similar_existing, PendingEntry};
    let suspects: Vec<PendingEntry> = pairs
        .iter()
        .filter_map(|pair| {
            let (similar_source, similar_target, similar_category, kind) =
                similar_existing(&pair.source, &pair.target, &pair.category, glossary)?;
            Some(PendingEntry {
                source: pair.source.clone(),
                target: pair.target.clone(),
                category: pair.category.clone(),
                chapter: id.to_string(),
                similar_source,
                similar_target,
                similar_category,
                kind,
                source_count: 0,
                similar_count: 0,
                guessed: false,
            })
        })
        .collect();
    // Mục mới (không nghi trùng) trái cách dịch ở chương cũ: ≥3 đoạn cũ có khoá và ≥60% số đó thiếu cách dịch mới —
    // đo trên 6 truyện bắt 3,4% mục, có cả tên dịch đổi theo cảnh nên chỉ hỏi, không chặn.
    let fresh: Vec<&ExtractedPair> = pairs
        .iter()
        .filter(|pair| pair.category != "addressing" && !suspects.iter().any(|entry| entry.source == pair.source))
        .collect();
    let keys: Vec<(&str, &str)> = fresh.iter().map(|pair| (pair.source.as_str(), pair.target.as_str())).collect();
    let usage = crate::backfill::scan_keys_usage(paths, &keys)?;
    let mut suspects = suspects;
    for (pair, (with_key, lacking)) in fresh.into_iter().zip(usage) {
        if with_key >= 3 && lacking * 10 >= with_key * 6 {
            // Đoán luôn cách dịch cũ: người dùng thấy ngay hai cách để chọn giữ bên nào, ô Cụm sai điền sẵn.
            let old = crate::backfill::guess_old_rendering(paths, &pair.source, &pair.target)?;
            suspects.push(PendingEntry {
                source: pair.source.clone(),
                target: pair.target.clone(),
                category: pair.category.clone(),
                chapter: id.to_string(),
                similar_source: pair.source.clone(),
                guessed: old.is_some(),
                similar_target: old.unwrap_or_default(),
                similar_category: pair.category.clone(),
                kind: crate::glossary_pending::SimilarKind::OldUsage,
                source_count: with_key,
                similar_count: lacking,
            });
        }
    }
    if suspects.is_empty() {
        return Ok(vec![]);
    }
    // Đếm trên mọi chương raw — chỉ chạy khi có nghi trùng (hiếm), để người dùng biết bên nào là gõ nhầm.
    let raw: String = std::fs::read_dir(&paths.raw_dir)
        .map(|dir| dir.flatten().filter_map(|file| std::fs::read_to_string(file.path()).ok()).collect::<Vec<_>>().join("
"))
        .unwrap_or_default();
    let mut pending = crate::glossary_pending::load_live_pending(paths);
    let mut notes = Vec::new();
    for mut entry in suspects {
        if pending.iter().any(|old| old.source == entry.source) {
            continue;
        }
        if entry.kind == crate::glossary_pending::SimilarKind::OldUsage {
            let old = if entry.similar_target.is_empty() {
                String::new()
            } else {
                format!(" (chương cũ dịch “{}”)", entry.similar_target)
            };
            notes.push(format!(
                "{} “{}” trái cách dịch ở {} / {} đoạn cũ có khoá{old} — xem tab Glossary",
                entry.source, entry.target, entry.similar_count, entry.source_count
            ));
            pending.push(entry);
            continue;
        }
        entry.source_count = raw.matches(entry.source.as_str()).count();
        entry.similar_count = raw.matches(entry.similar_source.as_str()).count();
        if !crate::glossary_pending::worth_asking(&entry) {
            continue;
        }
        notes.push(format!(
            "{} “{}” nghi trùng {} “{}” (raw {} / {} lần) — xem tab Glossary",
            entry.source, entry.target, entry.similar_source, entry.similar_target, entry.source_count, entry.similar_count
        ));
        pending.push(entry);
    }
    save_pending(paths, &pending)?;
    Ok(notes)
}

/// Mục đề xuất (`work/<id>.glossary.json`) dạng `{source, target, category}` trong mảng `entries` hoặc mảng trơn.
fn proposed_items(entries: &mut Value) -> impl Iterator<Item = &mut serde_json::Map<String, Value>> {
    let items = match entries {
        Value::Object(envelope) => envelope.get_mut("entries"),
        other => Some(other),
    };
    items.and_then(Value::as_array_mut).into_iter().flatten().filter_map(Value::as_object_mut)
}

/// Tên người mới khai đọc sai họ theo bảng "Họ đọc khác âm thường" của prompt (段 → Đoạn): sửa target đề xuất và mọi
/// chỗ tên đó trong bản nháp trước khi ghi out. Glossary của truyện đã có người cùng họ đọc theo âm ấy (đã chọn, hoặc
/// đã học sai từ trước) thì giữ cho nhất quán — lint báo các mục đó để người dùng sửa cả loạt.
fn fix_surnames(
    entries: &mut Value,
    parsed: &mut [Option<String>],
    glossary: &TranslationGlossary,
    rules: &[crate::surnames::SurnameRule],
) -> Vec<String> {
    use crate::surnames::{fix_name_target, replace_name};
    if rules.is_empty() {
        return vec![];
    }
    let names = glossary.get("names");
    let kept: Vec<&str> = names
        .into_iter()
        .flatten()
        .filter(|(source, target)| fix_name_target(rules, source, target).is_some())
        .filter_map(|(source, _)| rules.iter().find(|rule| source.starts_with(&rule.han)).map(|rule| rule.han.as_str()))
        .collect();
    let mut fixes = Vec::new();
    for item in proposed_items(entries) {
        let category = item.get("category").and_then(Value::as_str).unwrap_or("names");
        let (Some(source), Some(target)) = (item.get("source").and_then(Value::as_str), item.get("target").and_then(Value::as_str))
        else {
            continue;
        };
        let (source, target) = (source.trim(), target.trim().to_string());
        if category != "names" || names.is_some_and(|group| group.contains_key(source)) || kept.iter().any(|han| source.starts_with(han)) {
            continue;
        }
        let Some(right) = fix_name_target(rules, source, &target) else { continue };
        for paragraph in parsed.iter_mut().flatten() {
            let (text, count) = replace_name(paragraph, &target, &right);
            if count > 0 {
                *paragraph = text;
            }
        }
        item.insert("target".to_string(), Value::String(right.clone()));
        fixes.push(format!("{target} → {right}"));
    }
    fixes
}

pub fn run_accept(root: &Path, id: &str, force: bool) -> Result<AcceptResult> {
    let lexicon = crate::vn_lexicon::Lexicon::load(&crate::base::BaseStore::from_env());
    run_accept_with(root, id, force, &lexicon)
}

/// Như `run_accept` nhưng nhận từ điển kiểm tra VN từ ngoài (test truyền bản cứng, không đọc env).
pub fn run_accept_with(root: &Path, id: &str, force: bool, lexicon: &crate::vn_lexicon::Lexicon) -> Result<AcceptResult> {
    let paths = story_paths(&resolve_root(root));
    // Chỉ chấm, không đếm vòng soát: accept không phải một lượt soát.
    let check = run_check_readonly(root, id)?;
    if !check.pass && !force {
        return Err(CoreError::InvalidState(format!(
            "Chương {id} chưa qua check (thiếu {} đoạn, {} vi phạm, ratio {:.2}) — sửa theo work/{id}.review.md hoặc dùng --force.",
            check.missing.len(),
            check.violations.len(),
            check.ratio
        )));
    }

    let draft = assemble_draft(root, id)?;
    let mut story = load_story_config(&paths)?;
    // Tên lệch dấu so với glossary (Đoạn Phong ↔ Đoàn Phong): glossary là chuẩn, sửa thẳng thay vì bắt model soát.
    // Bối cảnh của chính chương này (settingArcs) cho glossary nền, bảng prompt và luật học cặp; `story` thì vẫn là
    // hồ sơ gốc vì được ghi lại story.json.
    let chapter_genre = story.for_chapter(id).genre;
    let base_glossary = crate::base::BaseStore::from_env().glossary(chapter_genre.setting);
    let merged_glossary = crate::prompt::merge_story_glossary(&base_glossary, Some(&story));
    let mut parsed = draft.parsed.clone();
    let mut glossary_fixes = fix_glossary_drifts(&draft.paragraphs, &mut parsed, &merged_glossary);
    // Lệch hoa/thường giữa câu (judo ↔ Judo) cũng theo glossary.
    glossary_fixes.extend(crate::check::fix_glossary_case(&draft.paragraphs, &mut parsed, &merged_glossary));
    let glossary_path = work_file(&paths, id, WorkKind::Glossary);
    // Đề xuất hỏng → bỏ qua, không chặn accept.
    let mut entries: Value = if glossary_path.exists() {
        serde_json::from_str::<Value>(&read_text(&glossary_path)?).unwrap_or(Value::Array(vec![]))
    } else {
        Value::Array(vec![])
    };
    let surname_rules = crate::surnames::surname_rules(crate::prompt::base_prompt(&chapter_genre));
    glossary_fixes.extend(fix_surnames(&mut entries, &mut parsed, &merged_glossary, &surname_rules));
    // Tự xưng 本 + danh xưng một âm `bổn` (model đọc lẫn bản/bổn); glossary của truyện cố ý ghi `bản X` thì giữ.
    let keep = crate::self_ref::glossary_keeps(
        merged_glossary
            .iter()
            .filter(|(category, _)| category.as_str() != "addressing")
            .flat_map(|(_, group)| group.values())
            .map(String::as_str),
    );
    let mut self_ref_fixes = 0;
    for paragraph in parsed.iter_mut().flatten() {
        let (text, fixed) = crate::self_ref::bon_self_reference(paragraph, &keep);
        if fixed > 0 {
            *paragraph = text;
            self_ref_fixes += fixed;
        }
    }
    // Dấu lửng 6 chấm và chữ hoa đầu đoạn theo raw — tất định, không tốn lượt soát.
    let _ = crate::paragraphs::normalize_against_raw(&draft.paragraphs, &mut parsed);
    let mut convert_fixes = 0;
    for paragraph in parsed.iter_mut().flatten() {
        let (text, fixed) = crate::convert_fix::drop_ma_noi(paragraph);
        if fixed > 0 {
            *paragraph = text;
            convert_fixes += fixed;
        }
    }
    let final_text = parsed.iter().flatten().cloned().collect::<Vec<_>>().join("\n\n");
    let mut output = format_translation(&strip_markers(&final_text));
    // Tiêu đề một định dạng `Chương N: Tên`, không kèm lời xin phiếu — sửa trước để titles.json ghi tên sạch.
    if let Some(current) = first_line(&output) {
        let tidy = tidy_chapter_title(&current);
        if tidy != current {
            output = replace_first_line(&output, &tidy);
        }
    }
    // Tiêu đề lặp (truyện chia phần): tên đã chốt bản dịch thì dùng lại y nguyên, đuôi số viết theo một luật.
    let mut titles = load_titles(&paths);
    let titles_before = titles.clone();
    let raw_title = read_raw_chapter(&paths, id).ok().and_then(|raw| first_line(&raw));
    if let (Some(raw_title), Some(current)) = (raw_title, first_line(&output)) {
        if let Some(line) = settle_title(&mut titles, &raw_title, &current) {
            output = replace_first_line(&output, &line);
        }
    }
    // Chương ngắn hơn ngưỡng của nền tảng đăng truyện: bù chữ nếu người dùng bật (mặc định tắt).
    let padding = crate::base::BaseStore::from_env().padding();
    if let Some(padded) = crate::padding::pad_chapter(&output, padding.mode, &padding) {
        output = padded;
    }
    let out_path = paths.out_dir.join(format!("{id}.txt"));
    // Atomic + ép xuống đĩa: state chỉ được ghi done sau khi bản dịch đã nằm chắc trên đĩa.
    write_atomic(&out_path, &output)?;
    if titles != titles_before {
        save_titles(&paths, &titles)?;
    }

    let mut added_glossary = 0;
    let mut cast_notes = Vec::new();
    let mut pending_notes = Vec::new();
    if glossary_path.exists() && resolve_auto_glossary_enabled(story.auto_glossary, true) {
        let mut entries = match entries {
            Value::Object(mut envelope) if envelope.contains_key("entries") => envelope.remove("entries").unwrap_or_default(),
            other => other,
        };
        // Cặp xưng hô khai theo bản nháp (trước khi đổi tự xưng) — học vào phải khớp `bổn` như out.
        crate::self_ref::bon_in_addressing(&mut entries);
        let raw = read_raw_chapter(&paths, id)?;
        let mut existing = collect_glossary_keys(&TranslationGlossary::new(), &story.glossary);
        // Khoá bảng prompt / bảng thành ngữ đã có cách dịch: không để glossary tự học đè (大冤种 → "đại oan chủng").
        existing.extend(crate::glossary::prompt_table_keys(crate::prompt::base_prompt(&chapter_genre)));
        existing.extend(crate::base::BaseStore::from_env().idioms().into_keys());
        let pairs = drop_conflicting_readings(sanitize_extracted(&entries, &raw, &output, &existing), &story.glossary);
        // Bảng nhân vật: học giới trước rồi mới xét cặp xưng hô (cặp trái giới vừa học cũng bị bỏ).
        let mut names: std::collections::HashSet<String> =
            merged_glossary.get("names").map(|group| group.keys().cloned().collect()).unwrap_or_default();
        names.extend(pairs.iter().filter(|pair| pair.category == "names").map(|pair| pair.source.clone()));
        let mut cast = load_cast(&paths);
        let before = cast.clone();
        cast_notes.extend(learn_genders(&entries, &raw, &names, &mut cast, id));
        let pairs = crate::cast::drop_unbacked_titles(filter_new_pairs(pairs, &names, &cast, &chapter_genre), &raw);
        let no_pairs = crate::story::StringMap::new();
        let addressing = story.glossary.get("addressing").unwrap_or(&no_pairs);
        cast_notes.extend(apply_address_changes(&entries, &raw, addressing, &mut cast, id, &chapter_genre));
        cast_notes.extend(crate::cast::pinned_relation_notes(&crate::cast::chapter_addressing(addressing, &raw), &cast, &raw));
        if cast != before {
            save_cast(&paths, &cast)?;
        }
        if !pairs.is_empty() {
            pending_notes = queue_similar(&paths, &story.glossary, &pairs, id)?;
            story = append_auto_glossary(&story, &pairs, id);
            added_glossary = pairs.len();
        }
    }
    // Chỉ ghi story.json khi thực sự có glossary mới — load đã normalize (bỏ field lạ), ghi vô điều kiện
    // sẽ biến mất mát đó thành vĩnh viễn dù accept không đổi gì.
    if added_glossary > 0 {
        save_story_config(&paths, &story)?;
    }

    let mut state = load_state(&paths)?;
    let chapter = state
        .chapters
        .get(id)
        .cloned()
        .ok_or_else(|| CoreError::StoryNotFound(format!("Không có chương {id} trong state.json.")))?;
    // Vấn đề còn sót (hết vòng review chỉ còn vi phạm, hoặc --force) cùng rule chỉ cảnh báo ghi vào state
    // để status/GUI liệt kê.
    let stored: Vec<String> = check.issues.iter().chain(&check.advisories).cloned().collect();
    state.chapters.insert(
        id.to_string(),
        ChapterState {
            status: ChapterStatus::Done,
            review_round: chapter.review_round,
            reason: None,
            warnings: (!stored.is_empty()).then(|| stored.clone()),
            updated_at: now_ms(),
        },
    );
    save_state(&paths, &state)?;
    // Kiểm tra VN chỉ cảnh báo, trả cho CLI in ra nhưng không ghi state.json (GUI tính sống từ vn-check.json,
    // xét xong là hết); lỗi đọc/ghi vn-check.json không được chặn chốt chương.
    let mut warnings = stored;
    if let Some(warning) = crate::vn_check::check_chapter(&paths, lexicon, id).ok().and_then(crate::vn_check::chapter_warning) {
        warnings.push(warning);
    }

    for kind in WORK_KINDS {
        let _ = fs::remove_file(work_file(&paths, id, kind)); // force: true
    }
    Ok(AcceptResult { out_path, added_glossary, warnings, cast_notes, glossary_fixes, self_ref_fixes, convert_fixes, pending_notes })
}
