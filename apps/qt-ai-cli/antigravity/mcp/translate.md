---
description: Vòng lặp dịch batch next → dịch → check (PASS tự chốt, phát luôn chương kế) qua tool MCP qt-ai
---

# /translate — vòng lặp dịch batch

Mọi bước gọi tool MCP `qt_*` của server qt-ai, không chạy lệnh terminal; đọc, ghi file bằng tool file.
Lặp cho tới khi hết chương hoặc chạm giới hạn chương/phiên (xem AGENTS.md luật 4):

1. `qt_next` → nhận chương đầu tiên của lượt (id + đường dẫn `work/<id>.prompt.md`).
   - Nếu báo còn chương translating dở: xử lý chương đó trước (bước 2–3) thay vì lấy chương mới.
   - Nếu báo hết hàng đợi: gọi `qt_status`, tổng kết cho người dùng, dừng.
   - Nếu báo "DỪNG phiên" (lượt đã nạp đủ prompt): báo một dòng tiến độ rồi kết thúc lượt, không gọi thêm tool nào —
     app tự mở lượt mới dịch tiếp.
2. Dịch chương:
   - Lời đáp có "đọc prompt tại …": đọc TOÀN BỘ file đó (luật dịch + phần riêng của chương) và làm đúng theo nó.
   - Lời đáp gửi kèm phần riêng của chương (chương sau trong cùng lượt): luật dịch y hệt prompt đã đọc đầu lượt,
     KHÔNG đọc lại file prompt; dịch theo luật đó cộng phần riêng vừa nhận. Lời đáp bảo đọc "TỪ DÒNG n" thì chỉ đọc
     file từ dòng đó tới hết.
   Ghi `work/<id>.draft.md` (giữ nhãn [[n]]), ghi `work/<id>.glossary.json`.
3. `qt_check` với id chương
   - PASS (kể cả "chốt kèm cảnh báo"): chương đã tự chốt, lời đáp phát luôn chương kế như bước 1 (phần riêng của
     chương, "DỪNG phiên" hoặc hết hàng đợi). Báo một dòng tiến độ (`x/y chương của phiên`) rồi làm bước 2 với chương
     đó — KHÔNG gọi `qt_accept`, KHÔNG gọi `qt_next`.
   - FAIL còn lượt sửa: đọc `work/<id>.review.md`, sửa đúng chỗ trong `work/<id>.draft.md`
     (dịch bổ sung đoạn thiếu / thay cụm vi phạm, KHÔNG viết lại chỗ khác), rồi gọi lại bước 3.
   - Mục nào bạn chắc chắn là báo nhầm (bản dịch đã đúng y từ điển / đúng luật): để nguyên chỗ đó, sửa các mục còn lại
     rồi vẫn gọi lại `qt_check` — KHÔNG dừng lượt để hỏi người dùng, không tự `force`. Hết vòng review mà chỉ còn
     vi phạm loại này thì chương tự chốt kèm cảnh báo, người dùng xem sau.
   - Báo "quá số vòng review → error" (thiếu đoạn/quá ngắn): chương bị bỏ, lời đáp cũng phát luôn chương kế → bước 2.
4. `qt_accept` chỉ dùng khi người dùng bảo chốt ép (`force`) — force là quyết định của người dùng.

Bị `blocked by content safety filters` → sinh lại bản dịch tối đa 3 lượt theo AGENTS.md luật 6; chỉ `qt_skip` (kèm lý do) khi cả 3 lượt đều bị chặn.

Không thấy tool `qt_*` nào: làm đúng các bước trên bằng CLI dự phòng — `{{QT_AI}} next {{STORY_ROOT}}`, `{{QT_AI}} check {{STORY_ROOT}} <id>`, `{{QT_AI}} accept {{STORY_ROOT}} <id>`, `{{QT_AI}} status {{STORY_ROOT}}` — lệnh `check` của CLI không tự chốt: PASS thì chạy `accept` rồi `next`, và mỗi chương đọc toàn bộ file prompt.
