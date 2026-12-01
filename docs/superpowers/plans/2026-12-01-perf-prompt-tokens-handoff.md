# Bàn giao nhánh `perf/prompt-tokens` (2026-12-01)

Ghi chú để làm tiếp trên máy khác. Xoá file này khi merge nhánh.

## Nhánh đã có gì

Tách từ `main` tại `7babc4a`:

| Commit | Nội dung |
|---|---|
| `cf3f2ca` | Từ điển của chương trong prompt: mỗi mục một dòng `khoá → target`, theo nhóm (`## Tên nhân vật`, …), bỏ JSON thụt lề. Khối từ điển gọn hơn 21–26%. |
| `806b6ea` | Động cơ API: vòng soát chỉ gửi các đoạn bị nêu kèm một đoạn trước / sau (`labeled_excerpt` trong `api_session.rs`). |
| `e40a5d6` | Động cơ agy: mỗi lượt agy dừng khi đã nạp đủ prompt (`SESSION_PROMPT_BUDGET_BYTES = 280_000` trong `mcp.rs`). `qt_next` trả lời "DỪNG phiên…" và app tự mở lượt mới. |
| `1e860e4` | CHANGELOG mục "Chưa phát hành". |
| `7e2c2b5` | Gỡ dòng "Ghi xong KHÔNG đọc lại draft…" khỏi template agy (nghi gây lỗi dấu phẩy, nhưng gỡ rồi vẫn còn lỗi, xem dưới). |

Đo trước khi sửa: một lượt agy giữ chung hội thoại cho mọi chương, mỗi chương làm ngữ cảnh tăng khoảng 40k token. Giới hạn của model là 256k, nên hết chỗ sẽ báo lỗi `reduce the size of the prompt or conversation history`. Ngưỡng 280 KB prompt thường tương ứng 2–4 chương mỗi lượt.

Test: `cargo test -p qt-ai-core` pass, trừ 2 test padding đã hỏng sẵn trên `main` (`liet_ke_chuong_ngan_va_chen_thu_cong`, `chen_ca_truyen_chi_dung_chuong_ngan`), không do nhánh này.

## Việc đang dở: lỗi dấu phẩy cuối đoạn (CHƯA MERGE ĐƯỢC)

Thử trên truyện `ta-mo-phong-truong-sinh-lo` (bookshelf `books/common/`), chương 0400–0405, cùng model `gemini-4-hydrogen-high`.

Số liệu đo là số đoạn mà raw kết thúc câu (`。！？”…`) nhưng bản dịch lại kết thúc bằng dấu phẩy:

| Chương | Nhánh lần 1 (còn dòng "không đọc lại") | Nhánh lần 2 (`7e2c2b5`) | `main` (1 lần chạy) | Thư viện |
|---|---|---|---|---|
| 0400 | 3 | 1 | 0 | 0 |
| 0401 | 5 | 4 | 0 | 0 |
| 0402 | 4 | 8 | 0 | 0 |
| 0403 | 4 | 6 | 0 | 0 |
| 0404 | – | 0 | – | 0 |
| 0405 | – | 3 | – | 0 |

Các chỉ số khác của nhánh vẫn ổn:
- Số đoạn khớp raw ở mọi chương.
- Lệch glossary bằng `main` và ít hơn bản trong thư viện.
- Cảnh báo và số vòng soát tương đương `main`.
- Ngưỡng dừng chạy đúng: lượt 1 dịch 0400–0403, lượt 2 dịch 0404–0405.

Phần lớn các chỗ có dấu phẩy là nơi raw ngắt một câu thành hai đoạn, nối bằng dấu phẩy đọc vẫn trôi. Nhưng có chỗ sai rõ: ch400 đoạn 42 nối vào câu thoại mới của người khác.

Sau `7e2c2b5`, nhánh chỉ còn khác `main` ở hai chỗ có tác động tới agy:
1. **Dạng từ điển `khoá → target` (`cf3f2ca`): nghi phạm chính.** Lần đo trước, cũng dạng này, dịch chương 0300–0302 thì 0 lỗi, nhưng đó là chương khác.
2. Lời dặn xử lý "DỪNG phiên" trong `apps/qt-ai-cli/antigravity/mcp/translate.md`. Lời dặn chỉ có tác dụng khi agent nhận được lời báo dừng, ít khả năng gây lỗi.

Cũng có thể là dao động của model: `main` mới chạy một lần.

### Bước tiếp theo

1. Dựng một bản qt-ai của nhánh với từ điển trả về JSON, chạy lại 0400–0403, đo dấu phẩy:
   ```bash
   git switch -c tmp/json-glossary perf/prompt-tokens
   git revert --no-edit cf3f2ca          # đã kiểm: revert sạch, không xung đột
   CARGO_INCREMENTAL=0 cargo build -q -p qt-ai-core --bin qt-ai --example try_agy
   # chép target/debug/qt-ai và target/debug/examples/try_agy ra thư mục thử, rồi:
   git switch perf/prompt-tokens && git branch -D tmp/json-glossary
   ```
   - **Hết lỗi:** do dạng từ điển. Revert `cf3f2ca` trên nhánh (bỏ luôn ý "từ điển gọn hơn khoảng 1/4" trong CHANGELOG) rồi merge phần còn lại.
   - **Vẫn lỗi:** chạy `main` thêm 1–2 lần cùng 4 chương để đo dao động. Nếu `main` cũng có lỗi thì không phải do nhánh.
2. Trước khi merge:
   - Xoá `crates/qt-ai-core/examples/` (driver tạm, không commit).
   - Xoá file note này.
   - Không add `deploy/aws-lambda/DEPLOY_COMMANDS.md`.
3. Merge xong mới tính chuyện phát hành (`npm run set-version` trong `apps/qt-ai-gui`).

Việc còn treo, chỉ làm khi được hỏi:
- Thay thế cả từ điển trong Tìm & thay (đã đề xuất thiết kế, chưa trả lời).
- Gọn khối xưng hô (mục 3 đợt rà token): truyện thường chỉ tiết kiệm khoảng 500 ký tự nên hoãn.
- Cảnh báo chính sách Antigravity trong Cài đặt.

## Cách dựng lại bản thử

Đặt `L` là đường dẫn truyện gốc, `T` là thư mục thử mới, rỗng (mỗi lần chạy dùng thư mục riêng: `s`, `m`, …). Cần `agy` đã đăng nhập trên máy.

```bash
L=<bookshelf>/books/common/ta-mo-phong-truong-sinh-lo
T=<thư mục thử>/s
mkdir -p "$T/raw" "$T/../bin"
for i in 0400 0401 0402 0403; do cp "$L/raw/chuong-$i.txt" "$T/raw/"; done
cp "$L/story.json" "$L/cast.json" "$L/titles.json" "$T/"
cp target/debug/qt-ai "$T/../bin/qt-ai"; cp target/debug/examples/try_agy "$T/../try_agy"
cd "$T/.." && timeout 5400 ./try_agy "$PWD/s" "$PWD/bin" gemini-4-hydrogen-high 4 > run.log 2>&1
grep -E "\[qt-ai\]|\[event\]|stop:|DỪNG" run.log | cut -c1-170 | tail -20
```

Driver chạy giữ hội thoại agy trong `~/.gemini/antigravity-cli/conversations/` (`agy_data_dir: None`). Thử xong thì xoá các hội thoại tạo sau giờ bắt đầu chạy.

### Driver tạm `crates/qt-ai-core/examples/try_agy.rs` (KHÔNG commit)

```rust
//! TẠM — chạy phiên agy như app, GIỮ hội thoại để đo token (không commit). args: <root> <thư mục chứa qt-ai> <model> <số lượt tối đa>
use qt_ai_core::session::{start_session, AgentLink, SessionConfig, SessionEvent, Sink};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let root = PathBuf::from(&a[1]);
    let bin_dir = PathBuf::from(&a[2]);
    qt_ai_core::commands::init::run_init(&root, "qt-ai").unwrap();
    let via_mcp = qt_ai_core::mcp_config::prepare(&root, Some(&bin_dir.join("qt-ai")), "qt-ai").unwrap();
    let config = SessionConfig {
        root,
        agy: qt_ai_core::agy::find_agy(None).unwrap(),
        model: Some(a[3].clone()),
        max_sessions: a[4].parse().unwrap(),
        poll_interval: Duration::from_secs(2),
        extra_path: Some(bin_dir),
        agy_data_dir: None,
        resume_on_quota: false,
        retry_waits: vec![],
        agent_link: if via_mcp { AgentLink::Mcp } else { AgentLink::Shell },
    };
    let sink: Sink = Arc::new(|event| match event {
        SessionEvent::AgyLog { line, .. } => eprintln!("{line}"),
        SessionEvent::Started { .. } | SessionEvent::Stopped(_) => eprintln!("[event] {event:?}"),
        _ => {}
    });
    eprintln!("stop: {:?}", start_session(config, sink).unwrap().join());
}
```

### So sánh với bản đã có

Đối số: thư mục thử, thư mục truyện gốc (thư viện), rồi tuỳ chọn thư mục chạy `main` để so cùng.

```bash
python3 -I - "<thư mục thử>/s" "$L" "<thư mục thử>/m" <<'PY'
import sys, json, os
new, old = sys.argv[1], sys.argv[2]
main = sys.argv[3] if len(sys.argv) > 3 else None
def paras(path):
    return [l.strip() for l in open(path, encoding='utf-8').read().splitlines() if l.strip()]
g = json.load(open(old + '/story.json', encoding='utf-8'))['glossary']
ents = [(k, v) for c, d in g.items() if c not in ('addressing', 'signature_phrases') and isinstance(d, dict)
        for k, v in d.items() if len(k) >= 2]
st = json.load(open(new + '/state.json'))['chapters']
for ch in sorted(f[:-4] for f in os.listdir(new + '/raw')):
    p = f'{new}/out/{ch}.txt'
    if not os.path.exists(p):
        print(ch, 'CHƯA DỊCH', st.get(ch)); continue
    r = paras(f'{old}/raw/{ch}.txt')
    comma = lambda o: sum(1 for rp, op in zip(r, o) if rp.endswith(('。', '！', '？', '”', '…')) and op.rstrip().endswith((',', '，')))
    miss = lambda o: sum(1 for k, v in ents for rp, op in zip(r, o) if k in rp and v.lower() not in op.lower())
    rows = {'nhánh': paras(p), 'thư viện': paras(f'{old}/out/{ch}.txt')}
    if main and os.path.exists(f'{main}/out/{ch}.txt'):
        rows['main'] = paras(f'{main}/out/{ch}.txt')
    cols = ' | '.join(f'{k}: đoạn {len(o)}/{len(r)} phẩy-cuối {comma(o)} lệch-glossary {miss(o)}' for k, o in rows.items())
    print(f'{ch} | {cols} | cảnh báo {len(st[ch].get("warnings") or [])} soát {st[ch].get("reviewRound")}')
PY
```
