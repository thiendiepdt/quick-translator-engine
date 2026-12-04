use qt_ai_core::commands::init::run_init;
use qt_ai_core::mcp::serve;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

/// Đưa các request (mỗi dòng một JSON) vào server tới EOF, trả các dòng server ghi ra.
fn session(root: &Path, requests: &[Value]) -> Vec<Value> {
    let input: String = requests.iter().map(|r| format!("{r}\n")).collect();
    let mut out = Vec::new();
    serve(input.as_bytes(), &mut out, root).unwrap();
    String::from_utf8(out).unwrap().lines().map(|line| serde_json::from_str(line).expect(line)).collect()
}

fn one(root: &Path, request: Value) -> Value {
    let mut replies = session(root, &[request]);
    assert_eq!(replies.len(), 1, "{replies:?}");
    replies.remove(0)
}

fn call(name: &str, arguments: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": {"name": name, "arguments": arguments}})
}

fn text(reply: &Value) -> &str {
    reply["result"]["content"][0]["text"].as_str().unwrap_or_else(|| panic!("{reply}"))
}

fn is_error(reply: &Value) -> bool {
    reply["result"]["isError"].as_bool().unwrap_or_else(|| panic!("{reply}"))
}

fn story() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("raw")).unwrap();
    fs::write(dir.path().join("raw").join("0001.txt"), "赵静文抬头看向远方的高塔。\n\n她沉默了很久没有说话。").unwrap();
    run_init(dir.path(), "qt-ai").unwrap();
    dir
}

#[test]
fn initialize_tra_phien_ban_client_xin_neu_biet_khong_thi_ban_moi_nhat() {
    let dir = story();
    let init = |version: &str| {
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize",
               "params": {"protocolVersion": version, "capabilities": {}, "clientInfo": {"name": "antigravity-client"}}})
    };
    let replies = session(dir.path(), &[init("2025-06-18"), json!({"jsonrpc": "2.0", "method": "notifications/initialized"})]);
    assert_eq!(replies.len(), 1, "notification không được trả lời: {replies:?}");
    let result = &replies[0]["result"];
    assert_eq!(replies[0]["id"], json!(1));
    assert_eq!(result["protocolVersion"], json!("2025-06-18"));
    assert!(result["capabilities"]["tools"].is_object());
    assert_eq!(result["serverInfo"]["name"], json!("qt-ai"));

    assert_eq!(one(dir.path(), init("1999-01-01"))["result"]["protocolVersion"], json!("2025-11-25"));
}

#[test]
fn tools_list_du_tool_cua_vong_dich_kem_tham_so_bat_buoc() {
    let dir = story();
    let reply = one(dir.path(), json!({"jsonrpc": "2.0", "id": "a", "method": "tools/list"}));
    assert_eq!(reply["id"], json!("a"));
    let tools = reply["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["qt_status", "qt_next", "qt_check", "qt_accept", "qt_skip", "qt_retry"]);
    let required = |name: &str| tools.iter().find(|t| t["name"] == name).unwrap()["inputSchema"]["required"].clone();
    assert_eq!(required("qt_check"), json!(["id"]));
    assert_eq!(required("qt_accept"), json!(["id"]));
    assert_eq!(required("qt_skip"), json!(["id", "reason"]));
    for tool in tools {
        assert_eq!(tool["inputSchema"]["type"], json!("object"));
        assert!(!tool["description"].as_str().unwrap().is_empty());
    }
}

#[test]
fn vong_dich_next_check_accept_status_qua_tool_khong_can_terminal() {
    let dir = story();
    let root = dir.path();

    let next = one(root, call("qt_next", json!({})));
    assert!(!is_error(&next));
    assert!(text(&next).contains("Chương 0001 → đọc prompt tại:"), "{next}");
    let prompt = fs::read_to_string(root.join("work").join("0001.prompt.md")).unwrap();
    assert!(prompt.contains("qt_check") && !prompt.contains("Chạy: qt-ai check"), "prompt dặn gọi tool, không dặn lệnh terminal");

    fs::write(root.join("work").join("0001.draft.md"), "[[1]] Triệu Tĩnh Văn ngẩng đầu nhìn 高塔.").unwrap();
    let fail = one(root, call("qt_check", json!({"id": "0001"})));
    assert!(is_error(&fail));
    assert!(text(&fail).contains("FAIL") && text(&fail).contains("0001.review.md"), "{fail}");

    fs::write(
        root.join("work").join("0001.draft.md"),
        "[[1]] Triệu Tĩnh Văn ngẩng đầu nhìn về phía tòa tháp cao nơi xa.\n\n[[2]] Nàng im lặng hồi lâu không nói lời nào.",
    )
    .unwrap();
    // PASS thì qt_check chốt luôn (xem pass_thi_qt_check_tu_chot_va_phat_luon_chuong_ke_kem_phan_rieng).
    let pass = one(root, call("qt_check", json!({"id": "0001"})));
    assert!(!is_error(&pass) && text(&pass).contains("PASS") && text(&pass).contains("Đã chốt"), "{pass}");
    assert!(root.join("out").join("0001.txt").exists());

    assert!(text(&one(root, call("qt_status", json!({})))).contains("done: 1"));

    let empty = one(root, call("qt_next", json!({})));
    assert!(is_error(&empty) && text(&empty).contains("Không còn chương"), "{empty}");
}

#[test]
fn skip_ghi_ly_do_retry_dua_ve_hang_doi() {
    let dir = story();
    let root = dir.path();
    one(root, call("qt_next", json!({})));
    let skip = one(root, call("qt_skip", json!({"id": "0001", "reason": "model từ chối: bộ lọc chặn 3 lượt"})));
    assert!(!is_error(&skip) && text(&skip).contains("Đã skip chương 0001"), "{skip}");
    assert!(fs::read_to_string(root.join("state.json")).unwrap().contains("bộ lọc chặn 3 lượt"));

    let retry = one(root, call("qt_retry", json!({"id": "0001"})));
    assert!(!is_error(&retry) && text(&retry).contains("về hàng đợi"), "{retry}");
}

#[test]
fn tool_la_la_loi_giao_thuc_thieu_tham_so_la_loi_tool_de_model_tu_sua() {
    let dir = story();
    let unknown = one(dir.path(), call("qt_xoa_het", json!({})));
    assert_eq!(unknown["error"]["code"], json!(-32602), "{unknown}");

    let missing = one(dir.path(), call("qt_check", json!({})));
    assert!(is_error(&missing) && text(&missing).contains("id"), "{missing}");
    let missing = one(dir.path(), call("qt_skip", json!({"id": "0001"})));
    assert!(is_error(&missing) && text(&missing).contains("reason"), "{missing}");
}

#[test]
fn method_la_dong_hong_va_ping() {
    let dir = story();
    let replies = session(
        dir.path(),
        &[
            json!({"jsonrpc": "2.0", "id": 1, "method": "server/discover"}),
            json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {}}),
            json!({"jsonrpc": "2.0", "id": 2, "method": "ping"}),
        ],
    );
    assert_eq!(replies.len(), 2, "{replies:?}");
    assert_eq!((replies[0]["id"].clone(), replies[0]["error"]["code"].clone()), (json!(1), json!(-32601)));
    assert_eq!((replies[1]["id"].clone(), replies[1]["result"].clone()), (json!(2), json!({})));

    let mut out = Vec::new();
    serve("{ hỏng\n\n".as_bytes(), &mut out, dir.path()).unwrap();
    let reply: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!((reply["id"].clone(), reply["error"]["code"].clone()), (Value::Null, json!(-32700)));
}

#[test]
fn next_qua_mcp_ghi_ro_tham_so_id_nguyen_van_khi_id_la_ten_file_dai() {
    // Truyện thật đặt tên file raw kiểu "Chương 0039 - 第39章 …": model từng gọi {"id": "0039"} theo ví dụ "0001" → lỗi.
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("raw")).unwrap();
    fs::write(root.join("raw").join("Chương 0039 - 第39章 黑道.txt"), "第39章\n\n他笑了。").unwrap();
    run_init(root, "qt-ai").unwrap();

    let next = one(root, call("qt_next", json!({})));
    assert!(text(&next).contains(r#"{"id":"Chương 0039 - 第39章 黑道"}"#), "{next}");
    let tools = one(root, json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}));
    for tool in tools["result"]["tools"].as_array().unwrap() {
        if let Some(id) = tool["inputSchema"]["properties"].get("id") {
            let description = id["description"].as_str().unwrap();
            assert!(description.contains("nguyên văn") && !description.contains("0001"), "{description}");
        }
    }
}

/// Truyện id dài, số thứ tự file lệch số trong tên chương; chương đầu đang dịch dở.
fn story_dich_do() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("raw")).unwrap();
    fs::write(root.join("raw").join("0108 第107章 悲凉.txt"), "第107章\n\n他笑了。").unwrap();
    fs::write(root.join("raw").join("0109 第108章 怒火.txt"), "第108章\n\n她哭了。").unwrap();
    run_init(root, "qt-ai").unwrap();
    assert!(!is_error(&one(root, call("qt_next", json!({})))));
    dir
}

const ID_DICH_DO: &str = r#"{"id":"0108 第107章 悲凉"}"#;

#[test]
fn next_khi_con_chuong_dich_do_dua_san_tham_so_id_nguyen_van() {
    // Phiên mới vào lại chương dở chỉ thấy câu báo lỗi, model tự rút id thành "0108" rồi kẹt cả phiên.
    let dir = story_dich_do();
    let next = one(dir.path(), call("qt_next", json!({})));
    assert!(is_error(&next), "{next}");
    assert!(text(&next).contains("đang translating chưa chốt"), "{next}");
    assert!(text(&next).contains(&format!("Tham số cho qt_check: {ID_DICH_DO}")), "{next}");
}

#[test]
fn goi_sai_id_bao_lai_id_chuong_dich_do_va_khong_doan_chuong_nao() {
    let dir = story_dich_do();
    let root = dir.path();
    let before = fs::read_to_string(root.join("state.json")).unwrap();
    // "0108" là số file của chương dở, "108" lại là số trong tên chương KHÁC: cả hai đều không được đoán.
    for wrong in ["0108", "108", "第107章"] {
        for (tool, args) in [
            ("qt_check", json!({"id": wrong})),
            ("qt_accept", json!({"id": wrong})),
            ("qt_skip", json!({"id": wrong, "reason": "x"})),
            ("qt_retry", json!({"id": wrong})),
        ] {
            let reply = one(root, call(tool, args));
            assert!(is_error(&reply), "{tool} {reply}");
            assert!(text(&reply).contains(&format!("Không có chương \"{wrong}\"")), "{tool} {reply}");
            assert!(text(&reply).contains(ID_DICH_DO), "{tool} {reply}");
        }
    }
    assert_eq!(fs::read_to_string(root.join("state.json")).unwrap(), before, "gọi sai id không được đổi tiến độ");
}

#[test]
fn nhieu_chuong_dich_do_thi_liet_ke_du_id() {
    let dir = story_dich_do();
    let root = dir.path();
    let mut state: Value = serde_json::from_str(&fs::read_to_string(root.join("state.json")).unwrap()).unwrap();
    state["chapters"]["0109 第108章 怒火"]["status"] = json!("translating");
    fs::write(root.join("state.json"), state.to_string()).unwrap();

    let reply = one(root, call("qt_check", json!({"id": "0108"})));
    assert!(text(&reply).contains(ID_DICH_DO) && text(&reply).contains(r#"{"id":"0109 第108章 怒火"}"#), "{reply}");
}

#[test]
fn khong_co_chuong_dich_do_thi_giu_thong_bao_cu() {
    let dir = story();
    let reply = one(dir.path(), call("qt_check", json!({"id": "0108"})));
    assert!(is_error(&reply), "{reply}");
    assert_eq!(text(&reply), "Không có chương 0108 trong state.json.");
}

#[test]
fn next_qua_terminal_van_dan_lenh_check_nhu_cu() {
    let dir = story();
    qt_ai_core::commands::next::run_next(dir.path()).unwrap();
    let prompt = fs::read_to_string(dir.path().join("work").join("0001.prompt.md")).unwrap();
    assert!(prompt.contains("Chạy: qt-ai check 0001") && !prompt.contains("qt_check"));
}

/// Một lượt agy giữ cả hội thoại: mỗi prompt đọc vào nằm lại trong ngữ cảnh (đo 2026-12-01: +~40k token mỗi
/// chương, trần 256k). Server đếm byte prompt đã phát trong lượt; vượt ngưỡng thì qt_next bảo dừng để app mở
/// lượt mới — chương đầu của lượt luôn được phát.
#[test]
fn qt_next_bao_dung_phien_khi_luot_da_nap_du_prompt() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("raw")).unwrap();
    for id in ["0001", "0002", "0003"] {
        fs::write(root.join("raw").join(format!("{id}.txt")), "第一章\n\n他笑了。").unwrap();
    }
    run_init(root, "qt-ai").unwrap();
    let requests = [
        call("qt_next", json!({})),
        call("qt_skip", json!({"id": "0001", "reason": "thử"})),
        call("qt_next", json!({})),
    ];
    let input: String = requests.iter().map(|r| format!("{r}\n")).collect();
    let mut out = Vec::new();
    qt_ai_core::mcp::serve_with_budget(input.as_bytes(), &mut out, root, 1).unwrap();
    let replies: Vec<Value> = String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert!(!is_error(&replies[0]) && text(&replies[0]).contains("0001"), "chương đầu lượt luôn phát: {}", replies[0]);
    let stop = &replies[2];
    assert!(!is_error(stop), "dừng vì đủ prompt không phải lỗi: {stop}");
    assert!(text(stop).contains("DỪNG phiên") && !text(stop).contains("0002"), "{stop}");
    let state = qt_ai_core::story_fs::load_state(&qt_ai_core::story_fs::story_paths(root)).unwrap();
    assert_eq!(state.chapters["0002"].status, qt_ai_core::story_fs::ChapterStatus::Queued, "chưa phát chương mới");
}

#[test]
fn nguong_mac_dinh_van_phat_nhieu_chuong_ngan_trong_mot_luot() {
    let dir = story();
    fs::write(dir.path().join("raw").join("0002.txt"), "第二章\n\n他哭了。").unwrap();
    run_init(dir.path(), "qt-ai").unwrap();
    let replies = session(dir.path(), &[
        call("qt_next", json!({})),
        call("qt_skip", json!({"id": "0001", "reason": "thử"})),
        call("qt_next", json!({})),
    ]);
    assert!(text(&replies[2]).contains("0002") && !text(&replies[2]).contains("DỪNG phiên"), "{}", replies[2]);
}

const RAW: &str = "赵静文抬头看向远方的高塔。\n\n她沉默了很久没有说话。";
const DRAFT: &str = "[[1]] Triệu Tĩnh Văn ngẩng đầu nhìn về phía tòa tháp cao nơi xa.\n\n[[2]] Nàng im lặng hồi lâu không nói lời nào.";

/// Truyện nhiều chương cùng raw, bản dịch PASS ghi sẵn cho từng chương (server chạy một lượt không chen ghi file được).
fn story_chapters(ids: &[&str]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("raw")).unwrap();
    for id in ids {
        fs::write(root.join("raw").join(format!("{id}.txt")), RAW).unwrap();
    }
    run_init(root, "qt-ai").unwrap();
    fs::create_dir_all(root.join("work")).unwrap();
    for id in ids {
        fs::write(root.join("work").join(format!("{id}.draft.md")), DRAFT).unwrap();
    }
    dir
}

fn status_of(root: &Path, id: &str) -> qt_ai_core::story_fs::ChapterStatus {
    qt_ai_core::story_fs::load_state(&qt_ai_core::story_fs::story_paths(root)).unwrap().chapters[id].status
}

/// Agent nào cũng accept ngay sau PASS rồi gọi next: gộp vào qt_check bớt hai lượt gọi model mỗi chương (mỗi lượt
/// gửi lại cả ngữ cảnh). Chương sau trong cùng lượt agy chỉ nhận phần riêng của chương, gửi kèm luôn — luật dịch
/// agent đã đọc ở chương đầu lượt, không nạp lại vào ngữ cảnh.
#[test]
fn pass_thi_qt_check_tu_chot_va_phat_luon_chuong_ke_kem_phan_rieng() {
    let dir = story_chapters(&["0001", "0002"]);
    let root = dir.path();
    let replies = session(root, &[
        call("qt_next", json!({})),
        call("qt_check", json!({"id": "0001"})),
        call("qt_check", json!({"id": "0002"})),
    ]);
    assert!(text(&replies[0]).contains("Chương 0001 → đọc prompt tại:"), "chương đầu lượt đọc cả file: {}", replies[0]);

    let first = &replies[1];
    assert!(!is_error(first), "{first}");
    assert!(text(first).contains("0001 PASS") && text(first).contains("Đã chốt"), "{first}");
    assert!(root.join("out").join("0001.txt").exists());
    let inline = text(first);
    assert!(inline.contains("Chương 0002") && inline.contains(r#"{"id":"0002"}"#), "{inline}");
    assert!(inline.contains("KHÔNG đọc lại file prompt") && inline.contains("她沉默了很久没有说话"), "{inline}");
    assert!(inline.contains("# Việc của agent sau khi dịch xong") && inline.contains("work/0002.draft.md"), "{inline}");
    assert!(!inline.contains("# Quy tắc dịch thuật") && !inline.contains("đọc prompt tại"), "luật không gửi lại: {inline}");

    let last = &replies[2];
    assert!(!is_error(last) && text(last).contains("0002 PASS") && text(last).contains("Không còn chương"), "{last}");
    assert_eq!(status_of(root, "0002"), qt_ai_core::story_fs::ChapterStatus::Done);
}

#[test]
fn luot_agy_moi_doc_lai_luat_day_du() {
    let dir = story_chapters(&["0001", "0002", "0003"]);
    let root = dir.path();
    session(root, &[call("qt_next", json!({})), call("qt_check", json!({"id": "0001"}))]);
    // Server mới = lượt agy mới (hội thoại mới): chương kế phải đọc lại cả prompt có luật.
    let reply = one(root, call("qt_check", json!({"id": "0002"})));
    assert!(text(&reply).contains("0002 PASS") && text(&reply).contains("Chương 0003 → đọc prompt tại:"), "{reply}");
}

#[test]
fn qt_next_sau_skip_trong_luot_cung_chi_gui_phan_rieng() {
    let dir = story_chapters(&["0001", "0002"]);
    let replies = session(dir.path(), &[
        call("qt_next", json!({})),
        call("qt_skip", json!({"id": "0001", "reason": "thử"})),
        call("qt_next", json!({})),
    ]);
    let inline = text(&replies[2]);
    assert!(inline.contains("Chương 0002") && inline.contains("她沉默了很久没有说话") && !inline.contains("# Quy tắc dịch thuật"), "{inline}");
}

#[test]
fn qt_check_pass_bao_dung_phien_khi_luot_da_nap_du_prompt() {
    let dir = story_chapters(&["0001", "0002"]);
    let root = dir.path();
    let input: String = [call("qt_next", json!({})), call("qt_check", json!({"id": "0001"}))].iter().map(|r| format!("{r}\n")).collect();
    let mut out = Vec::new();
    qt_ai_core::mcp::serve_with_budget(input.as_bytes(), &mut out, root, 1).unwrap();
    let reply: Value = serde_json::from_str(String::from_utf8(out).unwrap().lines().nth(1).unwrap()).unwrap();
    assert!(!is_error(&reply) && text(&reply).contains("Đã chốt") && text(&reply).contains("DỪNG phiên"), "{reply}");
    assert_eq!(status_of(root, "0002"), qt_ai_core::story_fs::ChapterStatus::Queued);
}

#[test]
fn qt_check_fail_khong_chot_khong_phat_chuong_ke() {
    let dir = story_chapters(&["0001", "0002"]);
    let root = dir.path();
    fs::write(root.join("work").join("0001.draft.md"), "[[1]] Triệu Tĩnh Văn ngẩng đầu.").unwrap();
    let replies = session(root, &[call("qt_next", json!({})), call("qt_check", json!({"id": "0001"}))]);
    assert!(is_error(&replies[1]) && text(&replies[1]).contains("FAIL") && !text(&replies[1]).contains("0002"), "{}", replies[1]);
    assert_eq!(status_of(root, "0002"), qt_ai_core::story_fs::ChapterStatus::Queued);
}

#[test]
fn qt_accept_sau_khi_check_da_tu_chot_chi_bao_da_chot() {
    let dir = story_chapters(&["0001"]);
    let replies = session(dir.path(), &[
        call("qt_next", json!({})),
        call("qt_check", json!({"id": "0001"})),
        call("qt_accept", json!({"id": "0001"})),
    ]);
    assert!(!is_error(&replies[2]) && text(&replies[2]).contains("đã chốt rồi"), "{}", replies[2]);
}

#[test]
fn phan_rieng_qua_dai_thi_tro_doc_file_prompt_tu_dong_bat_dau_phan_rieng() {
    let dir = story_chapters(&["0001", "0002"]);
    let root = dir.path();
    let long: String = (0..1500).map(|n| format!("第{n}句：她沉默了很久没有说话。")).collect::<Vec<_>>().join("\n\n");
    fs::write(root.join("raw").join("0002.txt"), &long).unwrap();
    let replies = session(root, &[
        call("qt_next", json!({})),
        call("qt_skip", json!({"id": "0001", "reason": "thử"})),
        call("qt_next", json!({})),
    ]);
    let reply = text(&replies[2]);
    assert!(!reply.contains("第1句") && reply.contains("0002.prompt.md"), "không gửi kèm phần quá dài: {reply}");
    let line: usize = reply.split("TỪ DÒNG ").nth(1).and_then(|rest| rest.split_whitespace().next()).unwrap().parse().unwrap();
    let prompt = fs::read_to_string(root.join("work").join("0002.prompt.md")).unwrap();
    let lines: Vec<&str> = prompt.lines().collect();
    let (rules, chapter) = (lines[..line - 1].join("\n"), lines[line - 1..].join("\n"));
    assert!(rules.contains("# Quy tắc dịch thuật") && !rules.contains("第1句"), "trước dòng {line} là luật");
    assert!(chapter.contains("第1句") && chapter.contains("# Việc của agent") && !chapter.contains("# Quy tắc dịch thuật"));
}

/// Luật đọc một lần mỗi lượt nên prompt chương sau nhỏ, ngưỡng byte không còn chặn: đo 2026-12-02, 10 chương một
/// lượt thì ngữ cảnh lên 244k và tổng input cache còn cao hơn bản cũ. Lượt dừng sau 4 chương dù prompt còn dưới ngưỡng.
#[test]
fn luot_agy_dung_sau_4_chuong_du_prompt_con_duoi_nguong() {
    let ids = ["0001", "0002", "0003", "0004", "0005"];
    let dir = story_chapters(&ids);
    let root = dir.path();
    let mut requests = vec![call("qt_next", json!({}))];
    requests.extend(ids[..4].iter().map(|id| call("qt_check", json!({"id": id}))));
    let replies = session(root, &requests);
    assert!(text(&replies[3]).contains("Chương 0004") && !text(&replies[3]).contains("DỪNG phiên"), "{}", replies[3]);
    let stop = &replies[4];
    assert!(!is_error(stop) && text(stop).contains("0004 PASS") && text(stop).contains("DỪNG phiên"), "{stop}");
    assert_eq!(status_of(root, "0005"), qt_ai_core::story_fs::ChapterStatus::Queued);
}

/// Tuyến if, ngoại truyện kéo dài nhiều chương mà quan hệ khác cặp đang dùng: không khai thì mỗi lượt agy (4 chương)
/// tự chọn lại (Bạn Học Số Bảy 2026-12-03: tớ–cậu ở ch.80–84, tôi–cậu ở ch.85–88).
#[test]
fn prompt_dan_khai_cap_rieng_cho_tuyen_if_ngoai_truyen() {
    let dir = story();
    one(dir.path(), call("qt_next", json!({})));
    let prompt = fs::read_to_string(dir.path().join("work").join("0001.prompt.md")).unwrap();
    assert!(prompt.contains(qt_ai_core::cast::ALT_LINE_PAIR_RULE), "{prompt}");
    assert!(prompt.contains("dòng thời gian khác chỉ trong một cảnh"), "luật một cảnh vẫn giữ, giới hạn rõ");
}

/// Bộ kiểm bắt nhầm (Sổ Tay Tiến Hoá Thế Giới ch.540, 2026-12-04: tên có dấu câu viết đúng y từ điển vẫn báo lệch) →
/// agent dừng lượt để hỏi có chốt ép không, hai lượt liền không chốt được chương nào thì app dừng cả phiên. Template dặn:
/// mục chắc chắn báo nhầm thì để nguyên, vẫn gọi check lại — hết vòng soát chương tự chốt kèm cảnh báo.
#[test]
fn template_dan_check_lai_khi_vi_pham_bao_nham_khong_dung_luot_hoi() {
    let shell = qt_ai_core::templates::WORKFLOWS.iter().find(|(name, _)| *name == "translate.md").unwrap().1;
    for template in [qt_ai_core::templates::TRANSLATE_MCP_MD, shell] {
        assert!(template.contains("báo nhầm") && template.contains("KHÔNG dừng lượt"), "{template}");
        assert!(template.contains("tự chốt kèm cảnh báo"), "{template}");
    }
}
