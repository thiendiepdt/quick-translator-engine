# Có gì mới

## 1.0.40 — 2026-12-05
- Chương lời tác giả (cảm nghĩ lên kệ, hoàn truyện, xin nghỉ, quảng cáo sách mới) lại được dịch đầy đủ như chương thường, không còn tự chuyển **Bỏ qua** như bản 1.0.39. Đoạn xin phiếu, báo lịch cập nhật hay PS ở cuối chương cũng dịch, không bị cắt khỏi raw nữa. App chỉ còn bỏ dòng dấu kết chương đứng riêng như (本章完), 未完待续, để bản dịch không có dòng "(Hết chương)" ở mọi chương. Chương đã bị 1.0.39 bỏ qua: bấm dịch lại chương đó.

## 1.0.39 — 2026-12-04
- Lời tác giả (xin phiếu, xin nghỉ, cảm ngôn lên kệ…) không còn lọt vào bản dịch: chương toàn lời tác giả tự chuyển sang **Bỏ qua**, khối xin phiếu, PS cuối chương được cắt trước khi dịch. Nếu app nhận nhầm, bấm dịch lại chương đó là app dịch như thường; phần bị cắt lưu trong thư mục `notes/` của truyện để xem lại.
- Thuật ngữ lặp lại nhiều chương mà chưa có trong glossary không còn bị mỗi đợt dịch một kiểu (như 王后 lúc "vương hậu" lúc "hoàng hậu"): khi dịch chương mới, app nhắc cách các chương trước đã dùng. Áp dụng cho cả agy lẫn API key, không cần làm gì thêm.
- Bản dịch nhất quán hơn giữa các lượt agy: hậu tố lặp ở tiêu đề (như "(tuyến if đại học)") giữ đúng cách đã dịch ở chương trước, tuyến if / ngoại truyện dài được khai cặp xưng hô riêng nên không đổi "tớ"/"tôi" giữa chừng; ghi chú sửa bài của tác giả ("sửa nhẹ đoạn kết"…) tự bỏ khỏi tiêu đề.
- Họ đọc khác âm thường được tự sửa lúc chốt chương, cả trong bản dịch lẫn glossary: 段 là Đoàn (không phải Đoạn), 单 là Thiện, 从 là Tòng… Truyện mà glossary đã có người cùng họ đọc theo cách khác thì giữ nguyên để cả truyện nhất quán.
- Chữ hoa/thường lệch glossary được tự sửa lúc chốt chương: tên người viết thường được viết hoa lại ("chung linh" thành "Chung Linh"), thuật ngữ viết hoa thừa giữa câu được đưa về đúng glossary ("Cấm vệ quân" thành "cấm vệ quân").
- Tab Glossary: mục mới khác cách dịch ở các chương trước giờ hiện luôn cách dịch cũ (như "dân chài" ↔ "ngư hộ") để chọn **Giữ cách cũ** hoặc dùng cách mới và rà chương cũ; Rà chương cũ thay cả chữ viết hoa đầu câu.
- Sửa lỗi phiên agy dừng giữa chừng vì báo oan tên có dấu câu viết đúng y từ điển (như "Honkai: Star Rail", "Portgas D. Ace"); gặp vi phạm báo nhầm thì agent check lại thay vì dừng lượt để hỏi.
- Sửa lỗi tiêu đề dạng khoảng số bị mất gạch nối (raw "2005-2013" thành "2005 2013").

## 1.0.38 — 2026-12-02
- Cài đặt → Giao diện có ô **Bấm X thì thu xuống khay hệ thống**. Mặc định tắt: bấm X vẫn tắt hẳn app như trước. Bật thì bấm X chỉ ẩn cửa sổ xuống khay ở góc phải thanh tác vụ, truyện đang dịch vẫn chạy tiếp; bấm icon ở khay để mở lại, chuột phải vào icon → **Thoát** để tắt hẳn (đang dịch thì app hỏi **Dừng và đóng** như khi bấm X). Mở app lần nữa lúc đang ẩn ở khay thì cửa sổ cũ hiện lên. Icon khay chỉ có từ lần ẩn đầu tiên và mất đi khi tắt ô này.

## 1.0.37 — 2026-12-02
- Động cơ agy tốn ít quota hơn hẳn (ước chỉ còn khoảng một nửa so với bản trước), chất lượng và xưng hô giữ nguyên, hết lỗi "reduce the size of the prompt or conversation history": luật dịch chỉ đọc một lần mỗi lượt agy, chương đạt được chốt và nhận chương kế ngay trong một bước, mỗi lượt dịch tối đa 4 chương rồi app tự mở lượt mới.
- Prompt gọn hơn ở cả hai động cơ: bảng tra thuật ngữ trong luật (cảnh giới, vật phẩm, cung đình, lóng mạng…) chỉ giữ dòng chương dùng tới, từ điển gọn hơn khoảng 1/4; bước soát của động cơ API chỉ gửi các đoạn bị nêu kèm đoạn liền kề thay vì cả chương.

## 1.0.36 — 2026-12-01
<!-- bắt buộc -->
- Từ bản này, bản cập nhật sửa lỗi nặng có thể được đánh dấu **bắt buộc**. Khi đó app báo lý do rồi tự tải, cài và khởi động lại, không có nút Không; tải lỗi thì chọn Thử lại hoặc Thoát app. Các bản thường vẫn hỏi Có/Không như trước.
- Màn chọn truyện: danh sách thư viện tự nạp thêm khi cuộn gần cuối, không phải bấm **Xem thêm** từng lần nữa. Mở một truyện rồi quay lại thì màn giữ nguyên ô tìm, bộ lọc, số truyện đã nạp và vị trí cuộn, danh sách hiện ngay chứ không phải chờ quét lại thư viện. Cột **Phiên này** bên phải và hộp **Chuyển truyện** (Ctrl+K) cũng tự nạp thêm khi cuộn như vậy.
- Màn chọn truyện có ô **Sắp xếp** cạnh ô tìm: Mới cập nhật (như trước), Tên A → Z, Còn nhiều chương chưa dịch, Còn ít chương chưa dịch. "Chưa dịch" là tổng trừ đã dịch, đúng số trên thẻ (gồm cả chương lỗi, bỏ qua). Hai chế độ theo số chương chỉ xếp các truyện còn dở; truyện đã dịch xong luôn nằm sau, truyện chưa khởi tạo nằm cuối. App nhớ lựa chọn khi mở lại. Nút **Dịch tất cả truyện chưa xong** chọn truyện theo đúng thứ tự đang hiện.
- Cải thiện prompt dịch: 鲛人 luôn dịch là "giao nhân" (không còn "người giao"), 人鱼 là "nhân ngư" / "người cá", 美人鱼 là "mỹ nhân ngư" hoặc "nàng tiên cá"; thuật ngữ, sinh vật mới gặp lần đầu được chốt một cách dịch và dùng thống nhất cả chương.
- Sửa lỗi giao diện ở khối **Xưng hô đổi theo chương** (Hồ sơ truyện → Nhân vật) với truyện có tên chương dài: cả khối không còn tràn ngang, ô **Xưng hô mới** và nút **Thêm mốc** không bị đẩy ra ngoài hay bóp còn một ký tự. Tên chương dài trong mỗi mốc và trong ô chọn **Từ chương** được cắt gọn; rê chuột để xem đủ, danh sách thả xuống vẫn hiện đủ tên.
- Ô chọn **Cặp xưng hô** ở khối đó ghi tên Việt trước chữ Hán (`Mặc Họa → Liễu Như Họa · 墨画→柳如画`) và xếp theo tên Việt, nên các cặp của cùng một người nằm liền nhau; mở ô rồi gõ chữ cái đầu là nhảy tới nhóm đó. Vế không phải tên riêng (皇后, 师尊…) vẫn giữ chữ Hán. Tiêu đề mỗi mốc đổi xưng hô cũng có tên Việt.
- Glossary → **Chờ xác nhận**: bấm **Rà chương cũ** không còn làm mất câu hỏi. Trước đây câu hỏi bị bỏ ngay lúc mở hộp thoại, nên lỡ đóng (kể cả lúc đang rà) là mất luôn. Giờ câu hỏi chỉ mất khi đã thay xong và rà lại không còn đoạn nào dịch khác, hoặc khi bấm **Đã xem**. Chọn **Cùng một — dùng …** thì glossary vẫn đổi ngay, còn việc thay ở chương cũ thành một câu Rà chương cũ có sẵn cụm cần thay, đóng app mở lại vẫn còn.
- Tải raw bằng extension cần đăng nhập (như QQ阅读): phiên đăng nhập hết hạn thì cửa sổ đăng nhập không còn tự bật lên khi đang ở màn dịch. Lúc mở truyện, app tự tải mục lục để đếm chương mới; lượt này không mở cửa sổ đăng nhập nữa, mà icon Tải raw trên thanh bên hiện chấm cảnh báo "… cần đăng nhập lại — mở trang Tải raw để đăng nhập". Vào trang Tải raw thì cửa sổ đăng nhập mới mở.
- Đăng nhập xong (bấm Đăng nhập lại, hoặc đăng nhập trong cửa sổ bật lên lúc tải mục lục / tải chương), dòng tài khoản ở trang Tải raw tự kiểm lại và hiện "đã đăng nhập: …". Trước đây đăng nhập lại đúng tài khoản cũ thì dòng này vẫn báo "phiên đã hết hạn" tới khi bấm Kiểm tra.
- Truyện **Hỗn hợp** (xuyên qua lại cổ đại ↔ hiện đại, vô hạn lưu) giờ tự xưng theo cảnh: cảnh hiện đại xưng tôi / em / tớ theo quan hệ, cảnh cổ đại xưng ta. Trước đây cảnh nào cũng "ta". Hồ sơ truyện có thêm ô **Tự xưng trong thoại** khi bối cảnh là Hỗn hợp; truyện đô thị tu tiên muốn "ta" mọi cảnh thì chọn ở ô này.
- Mục glossary có khoá trùng từ thường (阳光, 努力, 十八…) không còn bị ép dùng ở mọi chỗ: model chỉ dùng cách dịch trong glossary khi raw dùng chữ đó làm tên riêng. Trước đây "ánh nắng" có thể bị dịch thành tên "Ánh Dương".
- Tiêu đề chương theo loạt có số ở giữa (沧澜爽五把 → 沧澜爽六把) được dịch cùng khuôn với chương trước; số khoanh tròn (①①) đổi thành số thường khi chốt chương. Tiêu đề kiểu Tấn Giang không có 第N章 (`[21] Tên`) chốt thành `Chương 21: Tên`, số viết chữ trong ngoặc như `(mười bảy)` đổi thành `(17)`.
- Truyện cổ đại (và cảnh cổ đại của truyện hỗn hợp): bước kiểm tự động bắt danh xưng họ hàng dịch kiểu hiện đại (cậu, mợ, dì, thím, dượng…) khi raw là 舅舅, 舅母, 姨母, 婶婶, 姑父…, để vòng soát sửa về cữu cữu, cữu mẫu, di mẫu, thẩm thẩm, cô phụ. Glossary của truyện đã chốt cách gọi khác thì theo glossary.
- Dòng lệnh có thêm `qt-ai lint <thư mục truyện>`: soát cả truyện trước khi xuất bản (chữ Hán sót, đoạn lệch, ngoặc kép thẳng, loạt tiêu đề lệch khuôn, tên lệch dấu, lời tác giả, đoạn kết bằng dấu phẩy…). Reset truyện cất `glossary-pending.json` sang bản `.bak`. Bảng thành ngữ thêm 众生平等器, 人畜无害, 半场开香槟, 暴雨梨花.

## 1.0.35 — 2026-11-21
- Truyện đặt ngôi kể **Ngôi một — người kể xưng tôi** luôn có một dòng cảnh báo ở màn dịch, ngay dưới nút Bắt đầu dịch, để chắc là không chọn nhầm. Dòng này kèm kết quả đọc thử raw: raw kể ngôi một thì ghi tỉ lệ đoạn có 我 ở lời kể; raw có vẻ kể ngôi ba thì báo đỏ "rất có thể chọn nhầm". Nút **Đổi ở Hồ sơ truyện…** mở trang Hồ sơ truyện để đổi.
- Cột **Phiên này** bên phải: rê chuột lên thẻ một truyện không đang dịch sẽ hiện nút ✕ để gỡ truyện đó khỏi cột. Truyện không bị xoá; mở lại thì nó hiện lại. Truyện đang dịch không có nút này.
- Đánh dấu được truyện nào tải raw trong app: tick ô **Truyện này tải raw trong app** ở trang Tải raw. Màn chọn truyện hiện biểu tượng tải trên chip nguồn của các truyện đã đánh dấu, và có thêm nút lọc **Tải raw trong app (N)** cạnh nút Có lỗi/bỏ qua. Chip nguồn giờ chỉ có nền màu khi truyện đã đánh dấu: có extension khớp link chưa chắc là truyện tải trong app, vì có truyện lấy raw miễn phí bên ngoài. Truyện chưa đánh dấu thì chip chỉ có viền; rê chuột vẫn thấy extension nào khớp link.
- Khung cảnh báo của chương gom theo luật: mỗi luật một dòng kèm số các đoạn dính luật. Trước đây chương có 217 cảnh báo cùng một luật thì hiện đủ 217 câu, che hết nội dung truyện; giờ chỉ còn một dòng. Rê chuột lên số đoạn để xem câu trích, bấm số thì app mở tab Bản dịch và cuộn tới đúng đoạn, viền sáng đoạn đó. Mỗi luật hiện 20 số đầu, bấm "+N" để xem hết. Khung cao tối đa 1/4 màn hình và có nút Thu gọn; đã thu gọn thì giữ nguyên khi chuyển sang chương khác.
- Trang Cài đặt có cột mục lục bên trái, liệt kê đủ 12 khối (Giao diện, Thư viện, Mặc định, Nhạy cảm VN…). Bấm một mục là cuộn thẳng tới khối đó; khi cuộn, mục của khối đang xem được tô sáng. Cột mục lục đứng yên trong lúc cuộn.
- Sửa lỗi từ 1.0.34: truyện từng xoá một chương đã dịch (thường là chương giới thiệu sách) thì chốt chương báo "Lỗi IO … raw\…: The system cannot find the file specified" và không chốt được, cứ chương nào học thêm glossary là hỏng. Lỗi nằm ở bước rà các chương cũ để nhắc mục glossary mới trái cách dịch cũ: bước này đọc mọi file trong `out/`, kể cả bản dịch của chương đã xoá (xoá chương giữ bản dịch nhưng xoá raw). Giờ app chỉ xét bản dịch của các chương còn trong danh sách. Rà và thay ngược glossary, Tìm & thay và chip **Ngắn** cũng vậy: trước đây chương giới thiệu sách đã xoá vẫn hiện thành một chương ngắn mà bấm vào không mở được.
- Hồ sơ truyện có thêm ô **Ngôi kể**: Ngôi ba; Ngôi một, người kể xưng "ta"; Ngôi một, người kể xưng "tôi" (chỉ truyện hiện đại, dành cho truyện nhân vật chính tự kể). Chọn "xưng tôi" thì prompt, bước tự soát và check đổi theo: lời kể xưng "tôi", check bắt "ta" còn sót ở lời kể thay vì bắt "tôi". Chưa chọn thì dịch như trước.
- App tự đoán ngôi kể từ raw: đếm tỉ lệ đoạn có 我 ở lời kể, ngoài ngoặc thoại. Truyện kể ngôi ba thường dưới 11%, truyện nhân vật chính tự kể khoảng 60%. Ô Ngôi kể lệch raw thì Hồ sơ truyện cảnh báo, có nút đặt lại một chạm. **AI điền** tự đặt ô này khi chưa chọn; truyện hiện đại kể ngôi một mặc định xưng "tôi".
- Ngôi kể giờ chỉ đặt ở ô Ngôi kể. AI điền không ghi luật "người kể xưng tôi / ta" vào giọng văn hay luật giọng điệu nữa, dòng như vậy model lỡ ghi thì bị bỏ. Style cũ còn dòng như vậy thì Hồ sơ truyện chỉ đích danh để xoá: để cả hai thì prompt nói hai ý ngược nhau, chương ra lẫn "ta" với "tôi".
- Đổi ngôi kể khi đã có chương dịch: app nhắc rằng các chương đó vẫn giữ cách xưng cũ, muốn đồng bộ thì dịch lại.

## 1.0.34 — 2026-11-20
- Truyện cổ đại (và cảnh cổ đại của truyện hỗn hợp) dịch danh xưng họ hàng thống nhất theo Hán-Việt: 舅爷 cữu gia, 舅奶 cữu nãi, 舅舅 cữu cữu, 舅妈 / 舅母 cữu mẫu, 婶婶 thẩm thẩm, 姑父 / 姨父 cô phụ / di phụ, 姨母 di mẫu, 叔公 thúc công, 外公 ngoại công; 外婆 và 姥姥 là bà ngoại. Trước đây cùng một từ có chương ra “cữu cữu”, có chương ra “cậu”, thậm chí có cả dạng ghép lai như “mợ công”. Glossary của truyện đã chốt cách gọi khác thì vẫn theo glossary.
- Thoại mở bằng dấu lửng hay dấu hỏi (`"...Một chút"`, `"?"`) không còn bị đổi ngoặc mở thành ngoặc đóng (`”...`).
- Chốt chương tự bỏ "mà nói" trong "đối với X mà nói" (“Thế nên đối với ta, đồ vật…”). "Với giọng lạnh lùng mà nói:" vẫn giữ nguyên.
- Truyện hiện đại kể ngôi ba: ý nghĩ không đặt trong ngoặc (心想：我…) tự xưng "mình"; đáp thầm người đang có mặt thì dùng cặp xưng hô của hai người. Không đổi thành "hắn / cô", không dùng "ta". Người kể ngôi một và truyện cổ đại vẫn "ta".
- `自己的` + danh từ: đã rõ của ai thì lược, cần nhấn mạnh thì "của mình", không lặp "của hắn" hai lần trong một câu.
- Truyện cổ đại gọi họ nhà chồng theo Hán-Việt, không dùng chữ "chồng": 公公 công công, 婆婆 bà bà, 婆母 bà mẫu, 公婆 công công bà bà, 夫家 phu gia, 婆家 nhà phu quân. Câu dễ hiểu nhầm là thái giám thì viết "cha của phu quân".
- Tên sách, công pháp trong `《》` luôn giữ `《》`; tiêu đề chương vẫn bỏ. Check cảnh báo khi raw có `《》` mà bản dịch mất.
- 恐怖 chỉ dịch "khủng bố" khi tả sức mạnh, uy áp, chiêu thức (và 恐怖如斯); cảnh tượng, vết thương, ma quỷ dịch "đáng sợ / ghê rợn". 倒吸一口凉气 dịch "hít một hơi khí lạnh", không "hít sâu"; hít vì đau thì "hít hà".
- Check bắt thêm "công điệp / công đa" (公爹), "công bà" (公婆) và "hít sâu một hơi khí lạnh".
- **AI điền** hồ sơ truyện không ghim cặp xưng hô nữa, nên khi quan hệ hai người đổi (yêu nhau, thành thân…) harness vẫn cập nhật được. Cặp viết kiểu "tôi - cô", "tôi-anh", "sư huynh/sư đệ" được chuẩn hoá về "tôi–cô"; cặp viết thành câu thì bỏ để học lại khi dịch.
- Bảng thành ngữ thêm 公说公有理，婆说婆有理 → "ông nói ông có lý, bà nói bà có lý".
- Tab **Glossary** có khối **Chờ xác nhận**: khi tên mới tự học nghi trùng tên cũ, ví dụ tác giả gõ nhầm một chữ đồng âm (萧姹 / 萧诧), đảo chữ (尹戈凡 / 尹凡戈), tên ngắn lệch tên đầy đủ có `·` (Gavin / Garvin), hoặc hai mục đọc cùng chữ khác âm (Thái Thản / Thái Thán), app hỏi lại. Bấm "cùng một" thì chọn giữ tên cũ hay đổi sang tên mới, glossary đổi theo và mở sẵn **Rà chương cũ**; bấm "khác nhau" thì giữ cả hai. Có kèm số lần mỗi tên xuất hiện trong raw để biết bên nào là gõ nhầm. Tên hai chữ đồng âm chỉ hỏi khi một bên hiếm hẳn.
- Glossary tự học không còn chốt từ đã có trong bảng của prompt hay bảng thành ngữ (đại oan chủng, Đột Như Kỳ Lai…), và không chốt danh xưng như 沈父 / 许母 thành tên riêng ("Thẩm phụ"). Thuật ngữ chuyên ngành có thật (规培, 玉简, 经济 trong game) được khai để dịch thống nhất.
- Truyện hiện đại và hỗn hợp: check bắt lời kể còn "cậu ta / anh ấy / cô ấy / ông ta" (trong thoại thì vẫn được) và đưa chương vào vòng soát. Truyện cổ đại bắt thêm "cậu ta / cậu ấy".
- Cặp xưng hô chỉ áp cho 我 / 你 thường: danh xưng riêng như lão nương, bần đạo, thiếp, nô gia chỉ dùng ở câu raw có đúng chữ đó, tên riêng chỉ dùng khi gọi, không thay mọi 你 bằng tên.
- Bảng chống văn convert thêm gần 30 dòng: 把 / 将 không dịch "đem X + động từ"; 对方 chỉ là "đối phương" khi đối địch, còn lại "nhau / người kia"; 说起来 → "nhắc mới nhớ" (không "nói đi cũng phải nói lại"); 话音未落 → "lời còn chưa dứt" (không "dứt lời"); 半点 → "chút nào" (không "nửa điểm"); 好处 → "lợi lộc" (không "chỗ tốt"); 三五 → "dăm ba"; 接风 → tiệc tẩy trần; 关门弟子 → đệ tử quan môn… Cụm gần như luôn sai thì check đưa vào vòng soát, cụm có lúc đúng chỉ cảnh báo.
- Bảng meme thêm 22 mục: 咸鱼 cá mặn, 大聪明 “thiên tài”, 节目效果 độ giải trí, 社畜 kiếp trâu ngựa công sở, 牢X lão X, 阿三 / 大毛 / 漂亮国 Ấn Độ / Nga / Mỹ, 为爱发电 làm không công vì đam mê… (lão lục, tra nam, đụng phải đại vận, khảo vấn linh hồn giữ như cũ).
- Truyện hiện đại: 气息 của sức mạnh, linh lực dịch "khí tức"; 脑海里 → "trong đầu" (không "trong đầu óc").
- Sửa vài dòng prompt dạy sai: 坊市 là phường thị (check bắt "phương thị"), 阿爹 là cha, 本命 / 本源 / 本体 / 本家 giữ "bản" (bản mệnh pháp khí, không "bổn mạng"), 科长 là trưởng phòng còn 科主任 mới là trưởng khoa, "động phủ / linh điền" viết thường.
- Truyện cổ đại: check đưa vào vòng soát các câu thoại gọi bề trên mà xưng "ta / ngươi" ("Sư phụ, ngươi…", "Phụ thân, ta…"), thoại còn "mày / tao", và lời kể dịch 你 phiếm chỉ thành "ngươi" ("khi ngươi bước vào…"). Thoại cổ đại gọi "Mẹ" (thường là 娘 → nương) và 啧 dịch thành "Tặc" thì cảnh báo.
- Harness không học cặp xưng hô tự xưng "ta" với bề trên (ta–sư phụ, ta–phụ thân, ta–chủ nhân…) ở truyện cổ đại và hỗn hợp. Danh xưng tự xưng riêng như lão nương, bần đạo, ai gia chỉ được học khi raw có đúng chữ đó. 娶 được tính là dấu hiệu quan hệ đã đổi. Tên ngắn chỉ xuất hiện trong tên dài hơn (安然 trong 安然郡主) không còn bị tính là một nhân vật khác có mặt. Cặp xưng hô đổi theo mốc mà đã dùng ít nhất 3 chương thì harness nhận đổi lại cặp cũ (chia tay, trở mặt), trước đây cặp cũ bị coi là lặp lại và bỏ.
- Bảng nhân vật có thêm ô **Bí danh**: tên khác của cùng một người trong raw (tác giả gõ nhầm 朱微娖 thay 朱媺娖, biệt hiệu), cách nhau bởi dấu phẩy. Chương chỉ có bí danh thì nhân vật vẫn được tính là có mặt, cặp xưng hô và giới đi theo tên chính, prompt ghi rõ hai tên là một người.
- Hồ sơ truyện có thêm ô **Đổi bối cảnh theo chương** cho truyện xuyên qua lại giữa các thời: mỗi dòng `số chương bối cảnh`, ví dụ `0843 cổ đại` rồi `0868 hiện đại`. Prompt, check và luật xưng hô của từng chương theo bối cảnh của đoạn đó.
- Tên mới vừa chốt mà các chương đã dịch trước đó viết khác (ít nhất 3 đoạn có tên, quá nửa không dùng cách mới) thì hiện ở khối **Chờ xác nhận** của tab Glossary, kèm nút **Rà chương cũ**.
- Check cảnh báo khi thuật ngữ đã chốt trong từ điển (mục common từ hai tiếng trở lên) có trong raw mà bản dịch không dùng, mỗi thuật ngữ báo một lần kèm số đoạn. Bản dịch chỉ lệch dấu thì không báo, vì lúc chốt chương app tự sửa theo từ điển.
- Agent được gợi ý các thuật ngữ lặp lại nhiều chương mà từ điển chưa có (truyện y khoa ra 手术室, 主刀, 规培, 病历…) để khai cho dịch thống nhất. ID tuyển thủ và tên người Hàn, Nhật, phương Tây giữ dạng gốc; raw ghi tên Latin trong ngoặc (雅拉（Yalla）) thì dùng tên Latin. **AI điền** dịch nghĩa biệt danh, tên lóng của nước, danh xưng họ hàng.
- Tên có `·` (威廉·加文) được nạp từ điển cả khi raw chỉ gọi một phần tên (加文). Tên viết hoa lệch y / i so với từ điển (Bát Tí ↔ Bát Tý) được chốt chương tự sửa như lệch dấu.
- Prompt thêm: dấu lửng giữ đúng độ dài của raw, số lớn có dấu phân cách hàng nghìn, thông báo hệ thống game xưng một ngôi suốt truyện, thuộc hạ nói với bề trên thì 我们 là "bọn tại hạ", và các danh xưng 表哥 / 表姐…, 大伯, 伯母, 舅婆, 姐夫 / 妹夫, 小舅子 / 小姨子, 爷爷 / 奶奶, 阿娘 (nương). Truyện hiện đại có dòng riêng cho 夫君 / 相公 / 娘子 và 你 phiếm chỉ. Thán từ 唉, 啧, 嘤, 嘎 có cách dịch.
- Chốt chương tự đổi "..." thành "......" khi raw dùng "……", và viết hoa chữ đầu đoạn sau một câu đã kết thúc.
- Tiêu đề chương kiểu `42~ Tên chương` thành "Chương 42: Tên chương"; dòng tác giả xin phiếu, cầu phiếu, báo số chữ bị bỏ khỏi tiêu đề.
- **Quét lại** thư viện báo các file raw trùng nhau (cùng nội dung, tải trùng chương) để bạn xoá bớt.

## 1.0.33 — 2026-11-18
- Sửa lỗi động cơ agy kẹt ở chương đang dịch dở, báo "Không có chương … trong state.json" rồi thử lại mãi với truyện có tên chương dài: agent giờ luôn được chỉ đúng mã chương để làm tiếp.

## 1.0.32 — 2026-11-14
- Thêm trang **Tải raw** (thanh bên, dưới Hồ sơ truyện): tải mục lục và chương raw từ trang nguồn qua extension, rồi đưa chương mới vào hàng đợi dịch. Có **Tải chương mới**, **Tải đã chọn** và tải lại từng chương; bản cũ được chép vào `work/raw-backup/` trước khi ghi đè. File đặt tên theo mẫu, mặc định `{chuong:4}_{chapter-id}`; truyện cũ thì app tự theo kiểu tên đang có, ví dụ `chuong-0001`. Chương xin nghỉ một câu vẫn được ghi, chỉ chương trống mới báo lỗi. Truyện cũ được khớp với mục lục theo thứ tự, kèm kiểm tiêu đề; lệch thì app hỏi chương cuối đã có là mục số mấy.
- Thêm Cài đặt → **Extension tải raw**: cài extension từ file .zip (chọn file hoặc kéo thả) hoặc dán link https. Trước khi cài, app hiện domain extension được tải dữ liệu, quyền mở cửa sổ trình duyệt và việc cần nhập API key hay không; bạn đồng ý mới cài. Mỗi extension có nút bật/tắt, **Kiểm tra cập nhật** (với extension cài từ link; bản mới xin thêm domain hoặc quyền thì app hỏi lại, không thì cập nhật luôn), **Auth và cài đặt…** và **Gỡ** (xoá cả auth, cài đặt, cache, phiên đăng nhập; raw đã tải giữ nguyên). Trang Tải raw chưa có extension khớp link thì có nút dẫn thẳng tới đây. Log trên trang Tải raw giờ hiện cả dòng extension tự ghi và tiến độ đọc mục lục.
- Thêm **Kho extension** ở Cài đặt → Extension tải raw: dán link kho (một file `index.json` liệt kê nhiều extension) một lần, rồi cài từ danh sách **Có trong kho**, cập nhật từng cái hoặc **Cập nhật hết**. App kiểm mã sha256 của từng gói với kho trước khi cài, bản cập nhật xin thêm domain hoặc quyền thì vẫn hỏi lại. Kho có thể khai API key dùng chung: bạn nhập một lần ở **API key của kho…**, mọi extension của kho dùng luôn; đổi key một chỗ là xong.
- Cho người viết extension: **Nạp thư mục (developer)…** chạy extension từ thư mục đang viết (sửa file là lượt sau dùng bản mới, được gọi máy chủ trên máy, log có thêm từng request), **Chạy thử…** gọi mục lục rồi một chương với link bất kỳ, xem kết quả, nội dung sẽ ghi, request và log mà không ghi gì vào truyện. Hướng dẫn tiếng Việt, gợi ý code cho VS Code và 2 extension mẫu ở `docs/extensions/` trong repo.
- Hộp **Tạo truyện mới** và **Hồ sơ truyện** có thêm ô **Link tải raw**, mặc định theo link nguồn. Truyện cũ dùng luôn link nguồn, muốn khác thì sửa ở đây.
- Extension của nguồn cần tài khoản giờ dùng được: trang **Tải raw** hiện trạng thái auth (ví dụ “Đã đăng nhập (API key), hết hạn 09:05 14/11”), có nút **Đăng nhập** và **Auth và cài đặt…** để nhập API key hoặc tên đăng nhập, mật khẩu theo kiểu extension khai, sửa cài đặt chung của extension, **Đăng xuất** và **Xoá cache**. Khoá và mật khẩu lưu trong Credential Manager của Windows, không nằm trong thư mục truyện và không hiện lại trên màn hình; ô để trống khi lưu là giữ giá trị cũ. Extension tự đăng nhập lại một lần khi phiên hết hạn giữa lượt tải. Cài đặt riêng cho từng truyện (ví dụ proxy) sửa ngay trên trang Tải raw và lưu cùng nút **Lưu**.
- Extension của nguồn phải đăng nhập trên web hoặc giải captcha giờ mở được cửa sổ trình duyệt riêng: bạn đăng nhập xong, cửa sổ tự đóng (hoặc bạn đóng khi xong), extension nhận cookie để tải tiếp. Trang chỉ chạy JS mới ra nội dung thì extension mở cửa sổ ẩn. Mỗi extension có hồ sơ trình duyệt riêng nên lần sau không phải đăng nhập lại; **Đăng xuất** xoá hồ sơ này. Cửa sổ chỉ mở được các trang thuộc domain extension đã khai (bấm link ra trang khác không đi, popup bị chặn), không gọi được lệnh nào của app, và tiêu đề luôn ghi tên extension cùng domain đang mở.
- Thanh bên trái: icon **Tải raw** hiện số chương mới chưa tải (mở truyện đã cài đủ tải raw là app tự đọc mục lục). Truyện chưa tải raw được thì icon có chấm vàng, rê chuột thấy lý do: chưa có link tải raw, chưa có extension cho nguồn đó (ví dụ book.qq.com), có nhiều extension khớp mà chưa chọn, hay extension chưa nhập API key / chưa đăng nhập.
- Trang **Tải raw** chọn chương dễ hơn: vào trang là tự tải mục lục (trang hiện ngay, chỉ chỗ mục lục chờ); mục lục mặc định xếp mới đến cũ, có nút đổi chiều; ô chọn to hơn, bấm tên chương cũng chọn, giữ Shift để chọn cả dải, ô chọn / bỏ chọn hết và **Chọn theo khoảng** (từ mục số … đến …). Nút **Dọn raw cũ…** chuyển mọi file trong `raw/` sang `work/raw-backup/xoa-<thời điểm>/` để tải lại từ đầu; file không bị xoá hẳn, bản dịch giữ nguyên.
- Tab **Raw trong máy** trên trang Tải raw: các file chương đang có trong `raw/` với tiêu đề, số chữ, khớp mục số mấy của mục lục và trạng thái dịch; lọc theo tên, nút **Xem** mở chương đó ở trang Dịch, nút **Mở thư mục raw/**.
- Ô **Mẫu tên file** có hàng chip biến (`{chuong:4}`, `{chapterTitle}`, …) bấm để chèn vào chỗ con trỏ, và nút mẫu có sẵn theo cách các tool tải truyện khác đặt tên, để chương mới nối đúng thứ tự file cũ: **Chinese Web Downloader** (`0001_<mã chương>`, fanqie và qimao), **STV Web Downloader** (`<mã truyện>_0001_<tiêu đề>`, mã truyện lấy từ link), **Novel Reader** (`0001 <tiêu đề>`), **DTH** (`0001 - <tiêu đề>`) và **DTH không cách** (`0001-<tiêu đề>`). Truyện cũ tải bằng Novel Reader hay DTH giờ cũng được app tự nhận kiểu tên.
- Thẻ truyện ở màn chọn truyện và hộp **Chuyển truyện** có nhãn nguồn: tên extension sẽ tải raw (ví dụ “Fanqie”, “SangTacViet · qidian”), chưa có extension thì tên miền màu nhạt (ví dụ “book.qq.com”). Ô tìm khớp cả nguồn: gõ “fanqie” là ra các truyện Fanqie.
- Nguồn cần đăng nhập tài khoản của chính trang nguồn (ví dụ QQ阅读) giờ có dòng **Tài khoản** riêng trên trang Tải raw, tách khỏi API key: đang đăng nhập tài khoản nào hay đang tải kiểu khách (chỉ chương miễn phí), hướng dẫn đăng nhập của extension, nút **Đăng nhập**, **Kiểm tra**, **Đăng xuất**. Mở trang là app tự kiểm phiên còn dùng được không; trước đây trang ghi “Đã đăng nhập” cả khi đang là khách.
- Mở app thì extension tải raw tự cập nhật lên bản mới. Bản mới xin thêm domain hoặc quyền thì không tự cài mà app báo để bạn vào Cài đặt → Extension tải raw bấm **Cập nhật** và đồng ý. Muốn giữ bản cũ thì bỏ tick **Tự cập nhật extension khi mở app**. Danh sách extension giờ có icon (extension chưa có icon thì hiện chữ cái đầu); lưu API key của kho xong hộp tự đóng, dòng kho ghi rõ đã hay chưa nhập API key.
- Cài đặt → **Model mặc định** có chip chọn nhanh `gemini-3.8-flash-high` và `gemini-4-hydrogen-high`; để trống thì app ghi rõ agy đang dùng model nào (đọc từ cài đặt của agy). Model đang dùng ở mức Low hoặc Medium thì app cảnh báo chất lượng dịch giảm khá nhiều, ở Cài đặt và ngay dưới thanh công cụ trang Dịch, kèm nút **Đổi model mặc định…** đi thẳng tới ô đó.
- Rời trang **Cài đặt** khi còn thay đổi chưa lưu thì app hỏi **Ở lại**, **Bỏ thay đổi** hay **Lưu rồi đi tiếp**; trước đây sửa xong mà sang trang khác là thay đổi mất, mở lại thấy giá trị cũ.

## 1.0.31 — 2026-11-11
- Sửa lỗi dịch lâu bằng agy thì máy lag dần, kéo cửa sổ bị giật (gặp trên Windows 10): mỗi lệnh terminal agy chạy để lại rác trong Desktop Window Manager mà phải khởi động lại máy hoặc đăng xuất mới hết, khoảng 3–4 lệnh mỗi chương, dịch 8 truyện cùng lúc là thêm chừng 1.700 đối tượng mỗi giờ. Giờ agent gọi qt-ai qua tool MCP (`qt_next`, `qt_check`, `qt_accept`…) của một tiến trình chạy suốt phiên, không chạy lệnh terminal nào nữa; dịch thử 12 chương, DWM không tăng. Truyện cũ tự chuyển sang lúc bắt đầu dịch (AGENTS.md và workflow dịch được làm mới, file bạn đã sửa tay thì giữ nguyên). Nếu agy báo lỗi tool, tắt ở Cài đặt → **Gọi qt-ai qua MCP**: agent quay về chạy lệnh terminal như cũ.
- Tab **Log** giờ ghi tiến độ từng chương trong lúc dịch bằng agy, ví dụ `[qt-ai] Đang dịch: Chương 0046 - 第46章 …` rồi `[qt-ai] Chốt: Chương 0046 - 第46章 … (3/10 của phiên này)`, kèm dòng báo chương lỗi, bỏ qua hay về hàng đợi. Trước đây agy không in gì cho tới khi xong cả phiên 10 chương. Thẻ truyện ở cột **Phiên này** và thanh công cụ màn Dịch gắn nhãn **MCP** hoặc **Shell** cho biết phiên đang gọi qt-ai bằng đường nào.
- Màn chọn truyện và hộp **Chuyển truyện** (Ctrl+K) giờ gắn chip **Lỗi N** (đỏ) hoặc **Bỏ qua N** (vàng) cạnh tên truyện có chương lỗi hay bị bỏ qua, vì các chương này không tự được dịch lại. Truyện đang dịch thì chip cập nhật ngay khi một chương vừa lỗi. Nút **Có lỗi/bỏ qua (N)** cạnh ô tìm lọc thư viện chỉ còn các truyện cần xử lý.

## 1.0.30 — 2026-11-06
- Chương báo **Lỗi** có bản nháp giờ bấm được **Chốt --force** (trước đây nút này chỉ bật khi chương đang dịch). Dùng khi AI dịch đúng mà bản kiểm tra vẫn chặn, ví dụ truyện bàn về chính con chữ nên bản dịch phải giữ chữ Hán: “chữ 攜 trong 攜帶”. Chương chốt theo cách này vẫn ghi cảnh báo.
- Chương còn chữ Hán giờ được báo rõ: chip **Còn Hán** ở danh sách chương và trên thanh công cụ màn Dịch (bấm để lọc), nhãn **Hán** trên từng dòng chương, và dòng báo ở trang Export liệt kê số thứ tự các chương sắp xuất mà bản dịch vẫn còn chữ Hán.
- Dòng còn chữ Hán ở tab **Bản dịch** giờ có sẵn nút thay bằng phiên âm Hán-Việt ngay dưới dòng, ví dụ `攜帶 → Huề Đái`; bấm là ghi vào bản dịch, dòng nhiều cụm có thêm nút **Thay cả dòng**. Chữ trong ngoặc viết hoa từng âm, chữ trần viết thường. Thay hoặc sửa tay xong, cảnh báo chữ Hán và chip **Còn Hán** tự cập nhật theo bản mới.
- Thêm **bảng thành ngữ** (Cài đặt → **Thành ngữ**): chương có thành ngữ nào trong bảng thì AI dịch theo cách đã ghi, chỉ diễn đạt lại khi cách đó làm câu gượng, ví dụ 三十年河东，三十年河西 → “ba mươi năm hà đông, ba mươi năm hà tây” (trước đây gần một nửa số lần ra “sông Đông”), 打草惊蛇 → “đánh rắn động cỏ”. Bản dịch không theo bảng thì chương vẫn chốt nhưng có cảnh báo. Bảng chung được cập nhật trên GitHub, app tự tải bản mới mỗi lần mở; bạn thêm câu riêng, sửa hoặc tắt câu của bảng chung trong bảng của mình, và bảng của bạn luôn được ưu tiên.
- Bớt văn convert: AI không còn dịch 不过 thành “bất quá”, 气场 thành “khí tràng”, 委屈 thành “ủy khuất”, 为什么 thành “vì cái gì”, 我叫 thành “ta gọi là”. Tiếng động như 咕噜, 吱呀, 嘟嘟, 汪汪 ra “ùng ục”, “cót két”, “tút tút”, “gâu gâu”. Chương còn sót “bất quá”, “khí tràng”, “ủy khuất”, “vì cái gì” sẽ được AI soát lại trước khi chốt; “ta gọi là” chỉ cảnh báo.

## 1.0.29 — 2026-10-30
- Cảnh báo chương ngắn cho nền tảng đăng truyện (không nhận chương dưới 500 chữ, không tính tên chương): chip **Ngắn** ở danh sách chương, báo ở trang Export và trong khung đọc chương, kèm nút **Chèn cho đủ 500 chữ**. Cài đặt → **Chương ngắn** cho phép tự chèn văn mẫu hài hước (sửa được) hoặc lặp lại nội dung chương lúc chốt chương, từng đoạn nguyên vẹn tới khi vừa đủ; mặc định tắt. Phần chèn nằm cuối chương, bọc giữa hai dòng ❖❖❖❖❖❖❖❖❖❖ để tool khác tách được (kể cả khi gộp chương), và không bị Tìm & thay, rà glossary hay kiểm tra VN đụng tới.
- Sửa lỗi thỉnh thoảng bấm Dịch thì báo “Truyện đang có phiên khác chạy (PID …)” dù không có phiên nào: gặp ở truyện đang dịch dở lúc app bị tắt ngang (tắt máy, crash, End task), khi Windows cấp lại số PID cũ cho một chương trình khác. App giờ nhận ra khoá cũ này và tự gỡ.
- Thêm bảng **Tiến trình** (nút trên thanh bên trái, ở màn chọn truyện, và trên thanh công cụ của truyện): xem từng truyện đang có phiên dịch nào, agy nào đang chạy (RAM, CPU, chạy bao lâu) và ai đang giữ khoá phiên. Bấm Dừng mà treo thì **Kill** giết agy ngay; truyện báo “đang có phiên khác chạy” mà không có phiên nào thì **Gỡ khoá**, nhiều truyện kẹt khoá mồ côi một lúc (vd sau khi app bị tắt ngang) thì gỡ hết bằng một nút. agy sót lại sau khi app bị tắt ngang cũng hiện ra để kill; agy bạn tự chạy trong Antigravity IDE không bị đụng tới.
- Sửa lỗi treo máy dịch qua đêm thì sáng ra vài truyện đã dừng mà không biết vì sao. Khi bật **Tự dịch tiếp khi quota agy reset**, các sự cố thoáng qua (agy lỗi do mạng chập chờn hoặc server tạm lỗi, một lượt không dịch được chương nào, file truyện bị Google Drive hay phần mềm diệt virus khoá) không làm dừng phiên nữa: app chờ 5 phút, 15 phút, 30 phút rồi 1 giờ và thử lại, tối đa 6 lần. Thẻ truyện ghi “thử lại lúc …”.
- Truyện có chương ngắn giờ hiện chip **Ngắn N** màu cảnh báo ngay trên thanh công cụ màn Dịch (bấm để lọc ra các chương đó), kèm nút **Chèn cho cả N chương** để bù chữ cho mọi chương ngắn của truyện một lần. Cài đặt đang tắt tự chèn thì có thêm lời nhắc kèm link **Bật trong Cài đặt** dẫn thẳng tới Cài đặt → Chương ngắn.
- Số phiên agy tối đa mỗi lần Bắt đầu tăng từ 50 lên 500 (khoảng 5.000 chương với 10 chương mỗi phiên), để truyện dài treo qua đêm không bị dừng giữa chừng. Nếu bạn vẫn để mặc định cũ 50, app tự nâng lên 500; số bạn đã tự đổi thì giữ nguyên. Giới hạn này chỉ áp dụng cho agy, dịch bằng API key không bị giới hạn.
- Truyện dừng bất thường giờ hiện lý do và giờ dừng ngay trên thẻ truyện ở thanh bên phải và trên thanh công cụ, kể cả sau khi mở lại app; trước đây lý do chỉ hiện vài giây rồi mất. App cũng ghi lại vào `work/session-log.jsonl` của truyện, kèm những dòng log cuối, để xem lại khi cần.
- Dịch bằng API key: một lần đọc hoặc ghi file truyện bị lỗi (file đang bị khoá chốc lát) không còn làm dừng cả phiên; app thử lại sau vài giây.
- Hộp **Dịch tất cả truyện chưa xong** giờ có ô tick cho từng truyện: bỏ tick truyện không muốn dịch, tick truyện khác thay vào (tối đa bằng số truyện còn được chạy song song).
- Mở app lần nữa khi app đang chạy thì đưa cửa sổ đang có lên trước, không mở thêm cửa sổ thứ hai (hai cửa sổ cùng dịch một truyện sẽ chặn nhau).
- App nhẹ máy hơn khi bạn làm việc khác: thu nhỏ cửa sổ thì app ngừng vẽ hẳn, còn lúc chuyển sang cửa sổ khác thì các chấm nhấp nháy “đang dịch” đứng yên. Trước đây app vẫn vẽ liên tục dù không ai nhìn, làm máy đồ hoạ onboard thêm giật. Phiên dịch vẫn chạy bình thường, mở lại là thấy tiến độ mới nhất.

## 1.0.28 — 2026-10-25
- Truyện cổ đại gọi trẻ con theo cách các bản dịch kiếm hiệp vẫn dùng: “thằng bé”, “con bé”, đứa trẻ mới xuất hiện là “một đứa bé trai” / “một đứa bé gái”, 小姑娘 là “tiểu cô nương”, 女孩子 nói chung là “con gái”; không còn “cậu bé”, “cô bé”, “nam hài”, “nữ hài”. Chỗ còn sót được bắt khi kiểm tra chương để bước soát sửa lại. Truyện hỗn hợp chọn theo cảnh: cảnh cổ đại như trên, cảnh hiện đại vẫn “cậu bé”, “cô bé”.
- Thêm nút **Phồn → Giản…** ở trang Dịch: chuyển raw phồn thể (và file GBK, Big5) sang giản thể UTF-8 để glossary và tên riêng khớp, bản gốc giữ ở folder `raw-phon-the/`, hoàn tác được. Khoá chữ Hán trong glossary, bảng nhân vật, sổ tiêu đề đổi theo; chương vốn là giản thể giữ nguyên. Mở truyện có raw phồn thể thì app nhắc ngay dưới thanh công cụ. Bộ chuyển đổi theo cụm từ nên giữ đúng 著名, 乾隆, tên riêng như 大乾王朝, và đổi cả từ vựng Đài Loan sang Đại lục (滑鼠 → 鼠标).
- Thêm công cụ riêng **Chuyển phồn → giản**, không gắn với truyện nào: mở ở màn chọn truyện hoặc nút trên thanh bên trái. Có ô dán cụm chữ để chuyển ngay khi gõ (kèm nút Chép), chuyển một hay nhiều file, hoặc cả folder (gồm thư mục con, lọc theo đuôi file). Kết quả ghi ra folder khác (giữ cấu trúc thư mục), cạnh file gốc với tên thêm hậu tố (mặc định `_gian`), hoặc ghi đè file gốc. File GBK, Big5, UTF-16 đọc đúng và ghi ra UTF-8.
- Sửa lỗi thả file chương mã hoá GBK hoặc Big5 (hay gặp ở raw tải từ web Trung Quốc, Đài Loan) vào truyện thì raw thành chữ rác: app tự nhận mã hoá và ghi lại UTF-8; file không phải text bị bỏ qua.
- Mở truyện lớn nhanh hơn: danh sách chương chỉ vẽ các dòng đang thấy, nên truyện 2.500 chương vẽ trong khoảng 50 ms thay vì 250 ms, và lúc đang dịch danh sách không còn khựng mỗi khi một chương xong. Dữ liệu truyện gửi sang giao diện mỗi lần cập nhật cũng nhỏ đi (bỏ nhật ký tự thêm glossary, hàng trăm KB ở truyện lớn) và được đọc ở luồng nền, cửa sổ không đứng trong lúc đọc. Bấm mở truyện là vào màn Dịch ngay; quét kiểm tra VN và đối chiếu tiến độ với out/ chạy nền sau đó, cảnh báo hiện lên khi quét xong. Trong lúc đang mở, dòng truyện vừa bấm hiện “Đang mở…” thay vì mờ đi như không phản hồi.

## 1.0.27 — 2026-10-24
- Sửa lỗi đóng app khi đang dịch làm agy chạy ngầm tiếp (vẫn dịch, ăn quota, giữ folder truyện không xoá được): bấm đóng khi đang dịch giờ hỏi trước rồi dừng hết phiên; app bị tắt đột ngột (crash, Task Manager) thì agy cũng dừng theo.
- Thêm kiểm tra chữ tiếng Việt viết sai khi chốt chương: bắt các chữ không thể có trong tiếng Việt do AI sinh hỏng (kiểu “mồhôi”, “pháthuy”, “tươnglai”) rồi đưa vào bước soát để AI sửa lại; chữ kéo dài, nói lắp hay tiếng lóng cố ý trong lời thoại vẫn được giữ.
- Cải thiện bước soát khi dịch bằng API key: AI chỉ trả lại những đoạn cần sửa thay vì in lại cả chương, nên tốn ít token hơn, soát nhanh hơn và không sửa lan sang đoạn khác; AI cũng được xem nguyên văn tiếng Trung của đoạn bị nêu để sửa cho đúng.
- Sửa lỗi xưng hô chỉ dùng trong một cảnh (cải trang, đóng kịch, nói trước mặt người ngoài, hồi tưởng, kiếp trước, mỉa mai) bị lưu thành cặp xưng hô mới và dính sang các chương sau; app giờ bỏ những lần đổi cặp kiểu này, còn đổi vì quan hệ thật (thành người yêu, bái sư, trở mặt, hết đóng kịch) vẫn nhận như cũ.
- Cải thiện văn dịch: AI được dặn bỏ thêm 5 cấu trúc văn convert (“đối với X mà nói”, “đem ánh mắt”, “tiến hành một phen”, “một loại cảm giác”, “lộ ra thần sắc”); bốn cấu trúc sau còn sót thì chương được ghi cảnh báo khi chốt.
- Cải thiện văn dịch truyện cổ đại và hỗn hợp: 气息 tỏa ra từ người, vật, cảnh giới được dịch là “khí tức” thay vì “hơi thở”; chỉ khi nhân vật thở thật mới dùng “hơi thở”.
- Cải thiện xưng hô họ hàng trong truyện hiện đại: thống nhất theo quy ước cha / mẹ (cha vợ, mẹ vợ, cha chồng, mẹ chồng, cha dượng, mẹ kế, anh rể, chị dâu…) thay vì lẫn “bố vợ”, “ba vợ”, “nhạc phụ” trong cùng một truyện; còn sót “bố vợ / bố chồng / bố dượng” thì chương được ghi cảnh báo khi chốt.
- Thống nhất tự xưng 本 đọc “bổn” (bổn cung, bổn vương, bổn tọa, bổn tiểu thư, bổn cô nương…) thay vì lẫn “bản”/“bổn” trong cùng một truyện: AI được dặn trước, chỗ còn sót app tự sửa khi chốt chương (không đụng “bản tôn” chỉ chân thân, “văn bản”, “phiên bản”, tên Nhật như Cung Bản); từ điển của truyện ghi “bản …” thì vẫn theo từ điển.
- Cải thiện dịch thành ngữ và thơ: ưu tiên thành ngữ tiếng Việt tương đương (打草惊蛇 → “đánh rắn động cỏ”), rồi diễn đạt tự nhiên, vẫn giữ thành ngữ Hán-Việt quen thuộc (“danh chính ngôn thuận”, “tâm phục khẩu phục”); thơ, câu đối giữ ý, giữ số câu, không sáng tác thêm.
- Thống nhất vài thuật ngữ ngôn tình, cung đình hay bị dịch lẫn: 白月光 → “bạch nguyệt quang”, 白莲花 → “bạch liên hoa”, 朋友圈 → “vòng bạn bè”, 赐婚 → “ban hôn”.
- Giọng văn ngôn tình: AI được dặn không đẩy nhanh tình cảm (thiện cảm chưa phải yêu) và không thêm cử chỉ thân mật, từ ngọt mà nguyên tác không có.
- Lời kể: nhân vật nữ phản diện, kẻ đáng khinh được gọi “ả” / “mụ” khi nguyên tác lộ giọng khinh (nữ chính vẫn “nàng” / “cô”); không dùng “chàng” làm đại từ ngôi ba trong lời kể (vẫn dùng trong thoại và trong “chàng trai”, “anh chàng”). Đại từ ghi riêng trong bảng nhân vật vẫn được ưu tiên.
- AI điền hồ sơ truyện theo các quy ước mới: luật giọng ghi tự xưng “bổn” (bổn tọa, bổn cung…), truyện hiện đại gọi cha mẹ là “cha”/“mẹ”, không đặt luật dùng “chàng” trong lời kể; luật giọng và cặp xưng hô AI đề xuất còn ghi “bản tọa”, “bản cung” thì app tự đổi sang “bổn”.
- Dịch “đường” / “phố” theo cách nói miền Nam: chỗ đi lại dùng “đường” (trên đường, góc đường, đầu đường, ra đường), còn “phố” dành cho nơi ở, buôn bán (khu phố, phố xá, phố ẩm thực, dạo phố, thành phố); tên đường gọi “đường X”. Truyện cổ đại chỉ giữ “phố xá”, “phố phường”: 街 → “đường”, 街市 → “chợ”, 逛街 → “dạo chơi”.
- Truyện cổ đại: lời kể dùng “mẹ”, “cha mẹ”, và các từ “mẹ ruột”, “mẹ đẻ”, “mẹ kế”, “cha ruột”, “cha dượng” thay vì “nương ruột”, “nương kế”; trong thoại con vẫn gọi mẹ là “nương”.
- AI điền hồ sơ không còn đưa từ thường vào từ điển của truyện (như 入赘 thành “nhập chuế” thay vì “ở rể”), không ghi luật cấm chữ “mẹ” cho truyện cổ đại, và bỏ cặp xưng hô sai định dạng.
- **Tìm & thay** tìm cả trong hồ sơ truyện, kết quả chia tab **Chương / Hồ sơ / Nhân vật / Tiêu đề chương**: đổi tên một nhân vật thì sửa luôn glossary, cặp xưng hô, tóm tắt, tone rules, mốc đổi xưng hô và sổ tiêu đề chương, để các chương dịch sau không quay về tên cũ. Mọi chỗ được tick sẵn, bỏ tick chỗ nào không muốn thay; một lần **Hoàn tác** trả lại cả chương lẫn hồ sơ.

## 1.0.26 — 2026-10-17
- Thêm nút **Đang dịch #N** trên thanh trang Dịch: bấm để cuộn tới và mở ngay chương đang dịch.
- Thay nút **AI xét** của trang Kiểm tra VN bằng nút **AI giải thích** trên từng chỗ: AI dịch nhanh đoạn raw sang tiếng Việt (khi chương chưa dịch), diễn giải đoạn đó nói gì, có nhạy cảm không, và gợi ý cách xử lý; kết quả được lưu lại, mở lại vẫn thấy.
- Thêm trang **Kiểm tra VN** riêng trên thanh bên trái (dưới **Hồ sơ truyện**) để dễ tìm; mục cũ trong Hồ sơ truyện vẫn giữ.
- Thêm nút **Quét nhạy cảm VN** ở thư viện (màn chọn truyện): quét mọi truyện chạy nền, ít luồng để máy không giật, hiện tiến độ trên nút và bấm lại để dừng; lần sau chỉ đọc chương mới hoặc đã sửa nên gần như tức thì. Quét xong huy hiệu **⚠ VN** của từng truyện cập nhật luôn.
- Sửa lỗi hộp **Dịch lại nhiều chương** bị che mất nút **Reset cả truyện…** khi hàng nút quá dài; các nút giờ chia thành hai hàng.
- Sửa lỗi chữ bị hỏng mã hoá (kiểu “ChÆ°Æ¡ng”) khi API trung gian trả về sai: app tự sửa lại, không sửa được thì gọi lại API (3 lần vẫn lỗi thì báo lỗi chương đó rồi dịch tiếp chương sau), và không chốt chương còn chữ lỗi (đoạn lỗi được dịch lại).

## 1.0.24 — 2026-10-16
- Sửa lỗi dịch bằng API key bỏ qua chương hoặc dừng phiên khi nhà cung cấp quá tải, hết hạn mức theo phút hay rớt mạng: app tự gọi lại đúng bước đang lỗi, chờ 5 → 10 → 20 → 40 → 60 giây rồi cứ 1 phút thử một lần tới khi API hoạt động lại; bấm **Dừng** để ngừng chờ. Lỗi ở bước soát không còn làm dịch lại cả chương.
- Sửa lỗi chương bị bỏ qua hoặc lỗi nằm sau chương dịch xong cuối cùng (thường gặp khi phiên dừng vì lỗi API) không hiện trong cảnh báo chương hổng ở trang Dịch; giờ có trong danh sách và trong nút **Dịch lại cả N**.

## 1.0.23 — 2026-10-15
- Bỏ chặn bắt đầu dịch khi tiến độ lệch với bản dịch đã có: trang Dịch chỉ hiện thông báo kèm nút **Đồng bộ…**; bấm Dịch khi chưa đồng bộ thì các chương lệch được dịch lại, ghi đè bản dịch đang có.
- Cải thiện chuyển truyện ở cột **Phiên này**: quay lại truyện đã xem thì trang Dịch mở lại đúng chương, bộ lọc và ô tìm trước đó.
- Sửa lỗi truyện cổ đại xưng "anh–em", "tôi–cậu", "tao–mày" trong lời thoại: anh chị em ruột gọi nhau "ca", "tỷ", tự xưng "muội", "đệ"; AI điền hồ sơ không còn ghi luật xưng hô kiểu hiện đại cho truyện cổ đại, và app không học cặp xưng hô kiểu hiện đại ở truyện cổ đại.

## 1.0.22 — 2026-10-15
- Thêm kiểm tra nội dung nhạy cảm về Việt Nam: app tự quét chương gốc và bản dịch khi mở truyện, quét chương mới hay chốt chương, rồi đánh dấu những chỗ nhắc tới Việt Nam cần xem lại (chỉ cảnh báo, không chặn dịch hay export).
- Thêm tab **Kiểm tra VN** trong trang Truyện để lọc và xem từng chỗ kèm ngữ cảnh, đánh dấu **Không sao** hoặc **Cần xử lý**, và bấm **AI xét** để AI sơ loại trước khi bạn tự xem.
- Thêm **Thay thế…** cho chỗ nhạy cảm VN theo từng chỗ, theo chương hoặc cả truyện; thay nhiều cụm trong một lượt với cụm thay gợi ý sẵn, và hoàn tác cả lượt ở trang **Tìm & thay**.
- Thêm huy hiệu **⚠ VN** ở màn chọn truyện cho truyện còn chỗ nhạy cảm về Việt Nam chưa xác minh.
- Thêm thẻ **Kiểm tra nội dung nhạy cảm về Việt Nam** trong **Cài đặt** để bật/tắt từng mục từ điển có sẵn, thêm mục riêng và sửa bảng cụm thay gợi ý theo bối cảnh cổ đại hoặc hiện đại.
- Thêm export EPUB ở trang **Export**: sách có bìa (tự tải từ link nguồn Fanqie, QQ đọc sách, Qidian, Qimao, SFACG, Tấn Giang hoặc bìa mặc định vẽ tên truyện), trang tiêu đề, trang mục lục bấm tới từng chương, tên tác giả chữ Hán được phiên sang Hán-Việt.
- Thêm mục **Có gì mới** trong **Cài đặt**; sau mỗi lần cập nhật app tự hiện những thay đổi của các bản mới, và hộp hỏi cập nhật cũng kèm danh sách thay đổi.
- Thêm **Đồng bộ tiến độ…** cho truyện đồng bộ qua Google Drive giữa nhiều máy: khi tiến độ lệch với bản dịch đã có, trang Dịch hiện thông báo và chặn bắt đầu dịch cho tới khi bạn đánh dấu các chương đó là đã dịch hoặc chọn **Dịch lại các chương này**.
- Sửa lỗi truyện cổ đại còn lọt "chúng tôi", "nhà tôi" trong lời thoại; bộ kiểm tra bản dịch giờ bắt "tôi" trong thoại để đưa vào soát lại.

## 1.0.21 — 2026-10-13
- Sửa lỗi cặp xưng hô không được ghi lại ở những chương không có tên riêng mới; app giờ nhắc khai cặp xưng hô ở mọi chương và nêu tên nhân vật có mặt chưa có cặp, nên bảng xưng hô học đầy đủ hơn.

## 1.0.20 — 2026-10-12
- Cải thiện prompt dịch: lời kể ngôi ba không còn dùng "cậu" hay "cậu ta", nam là "hắn", nữ là "nàng" hoặc "cô", trẻ nhỏ mặc định là "nó", mỗi nhân vật giữ một đại từ suốt chương.
- Cải thiện tab **Nhân vật** với gợi ý ghi đại từ lời kể "cậu" cho thiếu niên, bé trai trong truyện học đường khi muốn giữ cách gọi này.

## 1.0.19 — 2026-10-12
- Cải thiện truyện bối cảnh hỗn hợp: nhân vật tự xưng "ta" trong lời thoại ở mọi cảnh, hạn chế "tôi"; bộ kiểm tra bản dịch bắt "tôi" trong thoại để đưa vào soát.
- Cải thiện xưng hô gia đình: truyện cổ đại dùng cha, nương, phụ thân, mẫu thân; truyện hiện đại dùng cha, cha mẹ thay cho "bố"; truyện đã chốt cách gọi trong glossary thì giữ nguyên.
- Cải thiện cách dùng "tớ–cậu": chỉ dành cho học sinh, sinh viên, bạn nhỏ tuổi; người lớn ngang hàng xưng "tôi", bạn thân người lớn xưng "tao–mày".

## 1.0.18 — 2026-10-12
- Sửa lỗi kết quả **AI điền hồ sơ** của truyện trước bị áp vào truyện đang mở sau khi chuyển truyện.
- Sửa lỗi kết quả tìm kiếm và hộp thoại của truyện trước còn sót lại khi chuyển sang truyện khác.

## 1.0.17 — 2026-10-12
- Thêm trang **Tìm & thay** (Ctrl+Shift+F) để sửa một từ dịch sai trên toàn bộ bản dịch đã chốt: xem từng chỗ kèm câu gốc, bỏ tick chỗ không muốn thay và hoàn tác lần thay gần nhất.
- Thêm nút **Rà chương cũ** ở tab **Glossary** để tìm những đoạn đã dịch chưa theo cách dịch hiện tại, xem trước rồi thay.
- Thêm lựa chọn **Biến thân** và ô đại từ lời kể cho từng nhân vật ở tab **Nhân vật**, kèm lời nhắc khi nhân vật chưa có mốc đổi xưng hô.
- Cải thiện prompt dịch theo đợt thẩm định chất lượng: thán từ và tiếng cười, số và đơn vị, tiếng lóng và meme, dấu ngoặc kép cong, tiêu đề chương viết hoa kiểu câu, bỏ lời xin phiếu cuối chương.
- Cải thiện bộ kiểm tra bản dịch: bớt báo nhầm, thêm loại lỗi chỉ cảnh báo mà không bắt soát lại, tên lệch dấu so với glossary được tự sửa khi chốt chương.
- Cải thiện cách dịch chức danh hiện đại (chủ tịch huyện, trưởng phòng, giám đốc sở…) và nhận ra thêm nhiều chức danh để biết nhân vật nào có mặt trong chương.
- Cải thiện truyện bối cảnh hiện đại hoặc hỗn hợp: kiểu tên riêng tự chuyển sang Hỗn hợp khi dựng hồ sơ hoặc khi đổi bối cảnh.
- Sửa các lỗi dịch kiểu convert như "chiêu lãm", "người tộc", "không tiền khoáng hậu"; bộ kiểm tra bản dịch bắt và đưa vào soát.

## 1.0.16 — 2026-10-10
- Sửa lỗi Antigravity bản 1.3 báo không nhận ra model đã chọn; danh sách model hiện tên dễ đọc và nhắc chọn lại nếu model cũ không còn.

## 1.0.15 — 2026-10-06
- Thêm nút **Quét chương mới** ở màn chọn truyện để quét chương mới cho cả thư viện, và **Dịch tất cả truyện chưa xong** để bắt đầu dịch mọi truyện còn chương chờ.
- Thêm báo giờ quota Antigravity mở lại khi hết quota, kèm tuỳ chọn **Tự dịch tiếp khi quota agy reset** trong Cài đặt.
- Thêm mục **Tiêu đề chương** trong Hồ sơ truyện: tiêu đề lặp lại của truyện chia phần được dịch thống nhất, đuôi số theo một quy tắc, có thể sửa rồi áp dụng lại cho các chương đã dịch.
- Thêm số dòng ở trang đọc chương, tô sáng dòng còn sót chữ Hán và hiện số chữ của bản gốc và bản dịch.
- Thêm thẻ **Hội thoại agy** trong Cài đặt; app tự dọn các hội thoại Antigravity do app tạo sau mỗi lượt dịch (trước đây có thể chiếm vài GB), hội thoại bạn tự chat không bị đụng tới.
- Cải thiện thẻ truyện ở cột phải: hiện số chương bị bỏ qua hoặc lỗi, kể cả với truyện đang dịch nền.
- Sửa lỗi mất điện hoặc tắt máy đột ngột lúc đang ghi làm hỏng truyện; nếu file tiến độ bị hỏng, app tự dựng lại từ chương gốc và bản dịch đã có.

## 1.0.14 — 2026-10-01
- Thêm tab **Nhân vật** trong Hồ sơ truyện để lưu giới tính nhân vật và các mốc chương đổi xưng hô (ví dụ từ "tôi–cô" sang "anh–em"), có thể ghim cặp xưng hô và đặt mốc bằng tay.
- Thêm nút **Reset truyện…** để đưa truyện về như lúc vừa tạo rồi dịch lại; chương gốc và bản dịch cũ được giữ, hồ sơ cũ có bản sao lưu.
- Cải thiện prompt dịch dựa trên giới tính nhân vật để tránh gọi sai (nữ bị gọi "thầy"); bộ kiểm tra bản dịch bắt lỗi sai giới và cách gọi "đàn em/đàn chị" trong thoại.
- Cải thiện chi phí dịch bằng API key nhờ sắp xếp lại prompt dịch để phần giống nhau giữa các chương được nhà cung cấp lưu đệm.
- Sửa vị trí thông báo: hiện ở giữa cạnh dưới, không còn che các nút ở góc trên phải.

## 1.0.13 — 2026-09-30
- Sửa lỗi chữ Hán còn sót trong bản dịch vẫn được chốt: đoạn còn chữ Hán giờ được dịch lại, hết vòng soát vẫn còn thì chương báo lỗi.
- Sửa lỗi tên riêng lệch dấu so với glossary (ví dụ "Đoạn Phong" thay vì "Đoàn Phong") lọt qua; bộ kiểm tra bản dịch giờ bắt để soát lại, và glossary tự động không học âm đọc trái với âm đã chốt.

## 1.0.12 — 2026-09-25
- Cải thiện prompt dịch truyện hiện đại: 老大, 大哥, 大佬 được gọi theo giới tính người được gọi, nhân vật nữ không bị dịch thành "đại ca".

## 1.0.11 — 2026-09-24
- Cải thiện prompt dịch Hán-Việt với bảng họ có cách đọc riêng (ví dụ 段 là Đoàn), để cụm họ kèm chức danh được phiên đúng.
- Sửa lỗi chương đã dịch xong vẫn bị bỏ qua khi dịch bằng API key vì cờ lọc nội dung ở cuối câu trả lời; bước soát bị chặn giờ giữ lại bản dịch.

## 1.0.10 — 2026-09-19
- Sửa lỗi khi dịch bằng API key kiểu OpenAI: model từ chối hoặc bị lọc nội dung giờ được nhận ra ngay và chương được bỏ qua kèm lý do, thay vì báo sai định dạng và gọi lại vô ích.

## 1.0.9 — 2026-09-19
- Sửa lỗi các truyện trong cột **Phiên này** đổi chỗ mỗi lần chuyển truyện; giờ giữ nguyên thứ tự mở lần đầu.

## 1.0.8 — 2026-09-19
- Sửa lỗi cập nhật trên máy chưa từng cài đặt đầy đủ (bản portable, exe rời): bộ cài giờ tạo thêm shortcut ngoài Desktop.

## 1.0.7 — 2026-09-18
- Cải thiện bộ cài: chỉ phát hành dạng `.exe`, bỏ bộ cài MSI.
- Sửa lỗi sau khi cập nhật không tìm thấy app trong Start Menu và Windows Search; bộ cài tự tạo lại shortcut nếu thiếu.
- Sửa lỗi truyện tạo bằng app bản cũ không nhận được hướng dẫn dịch mới cho Antigravity; giờ được cập nhật khi mở truyện, trừ khi bạn đã sửa tay.

## 1.0.6 — 2026-09-18
- Cải thiện prompt dịch truyện cổ đại: nhân vật lớn tuổi, bề trên vẫn là "hắn" hoặc "nàng" thay vì "ông ta", "bà ta"; bộ kiểm tra bản dịch bắt các cách gọi này.
- Cải thiện dịch bằng Antigravity: khi bộ lọc nội dung chặn, chương được dịch lại tối đa 3 lượt trước khi bị bỏ qua.
- Cải thiện hướng dẫn dịch trong thư mục truyện: tự cập nhật theo bản mới của app khi mở truyện, trừ khi bạn đã sửa tay.

## 1.0.5 — 2026-09-17
- Thêm mục **Giọng văn** trong Hồ sơ truyện với 7 lựa chọn (trung tính, ngôn tình, hài hước, sảng văn, cổ phong, sắc, thanh xuân); **AI điền hồ sơ** cũng đề xuất giọng văn.
- Thêm nút **Export Names.txt…** ở tab **Glossary** để xuất glossary ra Names.txt hoặc Names2.txt dùng cho bản convert.
- Thêm nút **Dịch lại cả N** ở dòng cảnh báo chương hổng để đưa mọi chương bị bỏ qua hoặc lỗi về hàng đợi.
- Cải thiện prompt dịch giữ tên riêng nhất quán: một chữ Hán một âm Hán-Việt, viết hoa tước vị và địa danh, tiêu đề dạng `Chương N: Tiêu đề`; bộ kiểm tra bản dịch bắt lỗi kiểu "đắc được", "thu hoạch được".
- Cải thiện thanh cuộn to hơn, dễ bấm; bấm chip chương hổng sẽ cuộn danh sách tới đúng chương đó.

## 1.0.4 — 2026-09-12
- Thêm số token vào, ra và suy nghĩ của từng lượt và tổng mỗi chương vào log (khi nhà cung cấp có báo).
- Cải thiện dịch bằng API key: glossary được trích ngay trong lượt dịch, bớt một lượt gọi model cho mỗi chương.

## 1.0.3 — 2026-09-12
- Thêm xoá chương ngay trong app, từng chương hoặc theo khoảng; bản dịch đã có được giữ lại.
- Thêm chọn khoảng bằng số thứ tự chương ở trang **Export**, kèm danh sách chương có nút Từ/Đến.
- Thêm bảng **Mức nghĩ theo bước** (dịch, soát, trích glossary, AI điền) trong Cài đặt động cơ dịch; số truyện dịch song song tối đa tăng lên 20.
- Thêm thanh công cụ định dạng (tiêu đề, danh sách, bảng…) cho ô sửa prompt; gõ prompt và cuộn trong hộp thoại không còn giật.
- Cải thiện vòng soát: model giữ nguyên bản dịch thì chốt ngay, đỡ tốn lượt gọi; bỏ vài luật kiểm tra bắt nhầm từ tiếng Việt hợp lệ.
- Sửa lỗi xoá file chương gốc rồi mở app thì báo lỗi; **Quét lại** giờ gỡ các chương đã mất file gốc.

## 1.0.2 — 2026-09-11
- Thêm cảnh báo trên thanh công cụ trang Dịch khi còn chương bị bỏ qua hoặc lỗi nằm trước chương đã dịch cuối cùng; bấm vào chip để mở chương đó.

## 1.0.1 — 2026-09-11
- Cải thiện prompt dịch để model bớt từ chối oan các tình tiết nhạy cảm trong truyện hư cấu đã xuất bản.
- Sửa lỗi lượt dịch bằng Antigravity bị cắt giữa chừng sau 5 phút.

## 1.0.0 — 2026-09-11
- Thêm dịch truyện chữ tiếng Trung bằng hai động cơ: Antigravity hoặc API key (Gemini và các dịch vụ tương thích OpenAI).
- Thêm thư viện truyện: tạo truyện mới, kéo thả file chương vào, quét lại chương, mở nhanh truyện gần đây.
- Thêm Hồ sơ truyện gồm thông tin, thể loại (bối cảnh, kiểu tên riêng), glossary, văn phong và luật kiểm tra, có **AI điền hồ sơ** từ vài chương đầu.
- Thêm bộ kiểm tra bản dịch tự bắt thiếu đoạn, sót chữ Hán, từ cấm rồi cho model soát lại trước khi chốt chương.
- Thêm trang Dịch với tiến độ, danh sách chương, khung đọc bản dịch và bản gốc, sửa tay bản dịch, dịch lại toàn bộ hoặc theo khoảng chương.
- Thêm dịch nhiều truyện song song và cột chuyển nhanh giữa các truyện (Ctrl+K).
- Thêm export bản dịch ra file TXT theo khoảng chương, có báo chương còn hổng.
- Thêm 3 bộ màu sáng/tối, prompt và luật mặc định sửa được, bản portable và tự cập nhật qua GitHub Releases.
