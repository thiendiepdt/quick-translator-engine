import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { CastPanel } from "@/components/cast-panel";
import { castCleanAddressing, castLoad, castSave, castScan } from "@/lib/api";
import { castSchema } from "@/lib/schema";

vi.mock("@/lib/api", () => ({
  castLoad: vi.fn(),
  castSave: vi.fn(),
  castScan: vi.fn(),
  castCleanAddressing: vi.fn(),
}));

const names = { 贺静昭: "Hạ Tĩnh Chiêu", 莫衡: "Mạc Hành", 叶清禾: "Diệp Thanh Hòa" };
const addressing = { "宋时安→贺静昭": "tôi–thầy Hạ", "莫衡→贺静昭": "tôi–cô" };
const cast = castSchema.parse({
  characters: {
    贺静昭: { gender: "female", source: "auto", chapter: "0132", disputed: ["0140"] },
    莫衡: { gender: "male" },
  },
  addressing: {
    "莫衡→贺静昭": { pinned: false, changes: [{ from: "0150", target: "anh–em", note: "thành người yêu" }] },
  },
});

function renderPanel(onStoryChanged = vi.fn()) {
  render(
    <CastPanel root={"D:\\t"} names={names} addressing={addressing} chapterIds={["0001", "0150", "0200"]} running={false} onStoryChanged={onStoryChanged} />,
  );
  return onStoryChanged;
}

describe("CastPanel", () => {
  beforeEach(() => {
    vi.mocked(castLoad).mockReset().mockResolvedValue(cast);
    vi.mocked(castSave).mockReset().mockImplementation((_root, next) => Promise.resolve(next));
    vi.mocked(castScan).mockReset();
    vi.mocked(castCleanAddressing).mockReset();
  });

  it("hiện giới từng nhân vật, cảnh báo tranh chấp, đổi giới rồi Lưu ghi source user", async () => {
    const user = userEvent.setup();
    renderPanel();
    const row = (await screen.findByText("贺静昭")).closest("li")!;
    expect(within(row).getByLabelText("Giới tính 贺静昭")).toHaveValue("female");
    expect(within(row).getByTitle(/Chương 0140 khai giới ngược/)).toBeInTheDocument();
    const unknown = screen.getByText("叶清禾").closest("li")!;
    expect(within(unknown).getByLabelText("Giới tính 叶清禾")).toHaveValue("");

    expect(screen.getByRole("button", { name: "Lưu bảng nhân vật" })).toBeDisabled();
    await user.selectOptions(within(unknown).getByLabelText("Giới tính 叶清禾"), "female");
    await user.click(screen.getByRole("button", { name: "Lưu bảng nhân vật" }));
    const saved = vi.mocked(castSave).mock.calls[0][1];
    expect(saved.characters["叶清禾"]).toMatchObject({ gender: "female", source: "user" });
    expect(saved.characters["贺静昭"]).toMatchObject({ gender: "female", source: "auto" });
  });

  it("chọn Biến thân và ghi đại từ lời kể riêng; xoá giới vẫn giữ đại từ đã ghi", async () => {
    const user = userEvent.setup();
    renderPanel();
    const row = (await screen.findByText("莫衡")).closest("li")!;
    await user.selectOptions(within(row).getByLabelText("Giới tính 莫衡"), "swap");
    const unknown = screen.getByText("叶清禾").closest("li")!;
    await user.type(within(unknown).getByLabelText("Đại từ lời kể 叶清禾"), "Ngài");
    await user.selectOptions(within(unknown).getByLabelText("Giới tính 叶清禾"), "");
    await user.click(screen.getByRole("button", { name: "Lưu bảng nhân vật" }));
    const saved = vi.mocked(castSave).mock.calls[0][1];
    expect(saved.characters["莫衡"]).toMatchObject({ gender: "swap", source: "user" });
    expect(saved.characters["叶清禾"]).toEqual({ narration: "Ngài", source: "user" });
  });

  it("bí danh nhập cách nhau bởi dấu phẩy / 、, giữ mục khi bỏ giới", async () => {
    const user = userEvent.setup();
    renderPanel();
    const row = (await screen.findByText("叶清禾")).closest("li")!;
    await user.type(within(row).getByLabelText("Bí danh 叶清禾"), "叶青禾、 小禾,");
    await user.tab();
    await user.selectOptions(within(row).getByLabelText("Giới tính 叶清禾"), "");
    await user.click(screen.getByRole("button", { name: "Lưu bảng nhân vật" }));
    const saved = vi.mocked(castSave).mock.calls[0][1];
    expect(saved.characters["叶清禾"]).toEqual({ aliases: ["叶青禾", "小禾"], source: "user" });
  });

  it("liệt kê mốc đổi xưng hô, hoàn tác mốc và ghim cặp", async () => {
    const user = userEvent.setup();
    renderPanel();
    const list = await screen.findByRole("list", { name: "Mốc đổi xưng hô" });
    const item = within(list).getByText("莫衡→贺静昭").closest("li")!;
    expect(within(item).getByText(/từ chương 0150/)).toBeInTheDocument();
    expect(within(item).getByText("anh–em")).toBeInTheDocument();
    expect(within(item).getByText(/thành người yêu/)).toBeInTheDocument();
    await user.click(within(item).getByRole("button", { name: "Ghim cặp 莫衡→贺静昭" }));
    await user.click(within(item).getByRole("button", { name: "Hoàn tác mốc 0150" }));
    await user.click(screen.getByRole("button", { name: "Lưu bảng nhân vật" }));
    const saved = vi.mocked(castSave).mock.calls[0][1];
    expect(saved.addressing["莫衡→贺静昭"]).toEqual({ pinned: true, changes: [] });
  });

  it("đặt mốc tay: cặp + chương + xưng hô mới → thêm mốc source user và ghim", async () => {
    const user = userEvent.setup();
    renderPanel();
    await screen.findByText("贺静昭");
    await user.selectOptions(screen.getByLabelText("Cặp xưng hô"), "宋时安→贺静昭");
    await user.selectOptions(screen.getByLabelText("Từ chương"), "0200");
    await user.type(screen.getByLabelText("Xưng hô mới"), "em–chị");
    await user.click(screen.getByRole("button", { name: "Thêm mốc" }));
    await user.click(screen.getByRole("button", { name: "Lưu bảng nhân vật" }));
    const saved = vi.mocked(castSave).mock.calls[0][1];
    expect(saved.addressing["宋时安→贺静昭"]).toEqual({
      pinned: true,
      changes: [{ from: "0200", target: "em–chị", source: "user" }],
    });
  });

  it("ô chọn cặp ghi tên Việt trước chữ Hán, xếp theo tên Việt; tiêu đề mốc có tên Việt", async () => {
    const many = { "莫衡→贺静昭": "tôi–cô", "皇后→师尊": "bổn cung–sư tôn", "宋时安→贺静昭": "tôi–thầy Hạ", "贺静昭→莫衡": "cô–anh" };
    render(<CastPanel root={"D:\\t"} names={names} addressing={many} chapterIds={["0001"]} running={false} onStoryChanged={vi.fn()} />);
    const select = await screen.findByLabelText("Cặp xưng hô");
    const labels = within(select)
      .getAllByRole("option")
      .slice(1)
      .map((option) => option.textContent);
    expect(labels.slice(0, 2)).toEqual(["Hạ Tĩnh Chiêu → Mạc Hành · 贺静昭→莫衡", "Mạc Hành → Hạ Tĩnh Chiêu · 莫衡→贺静昭"]);
    // Vế không có trong names giữ chữ Hán; cặp không vế nào tra được thì chỉ còn khoá.
    expect(labels.slice(2).sort()).toEqual(["宋时安 → Hạ Tĩnh Chiêu · 宋时安→贺静昭", "皇后→师尊"].sort());
    const item = within(screen.getByRole("list", { name: "Mốc đổi xưng hô" })).getByText("莫衡→贺静昭").closest("li")!;
    expect(within(item).getByText("Mạc Hành → Hạ Tĩnh Chiêu")).toBeInTheDocument();
  });

  it("id chương dài (tên file raw) không làm khung mốc tràn ngang: cột co được, dòng mốc cắt chữ kèm tooltip", async () => {
    const longId = "0497 - 第496章 混战（为盟主过客流往加更~） - Chương 496_ hỗn chiến (làm chứng chủ quá lưu lượng khách)";
    vi.mocked(castLoad).mockResolvedValue(
      castSchema.parse({ characters: {}, addressing: { "莫衡→贺静昭": { pinned: false, changes: [{ from: longId, target: "ta–ngươi" }] } } }),
    );
    const user = userEvent.setup();
    render(<CastPanel root={"D:\\t"} names={names} addressing={addressing} chapterIds={["0001", longId]} running={false} onStoryChanged={vi.fn()} />);
    const list = await screen.findByRole("list", { name: "Mốc đổi xưng hô" });
    // jsdom không tính layout — khoá các class giữ khung trong bề ngang.
    expect(list.closest("fieldset")).toHaveClass("min-w-0");
    const fromLabel = within(list).getByTitle(`từ chương ${longId}`);
    expect(fromLabel).toHaveClass("min-w-0", "truncate");
    const chapterSelect = screen.getByLabelText("Từ chương");
    expect(chapterSelect).toHaveClass("w-full", "min-w-0");
    expect(chapterSelect.closest("div")).toHaveClass("grid-cols-[minmax(0,1fr)_minmax(0,2fr)_minmax(0,1fr)_auto]");
    await user.selectOptions(chapterSelect, longId);
    expect(chapterSelect).toHaveAttribute("title", longId);
  });

  it("quét giới tính nạp bảng mới và báo số điền được; dọn cặp trái giới báo story đổi", async () => {
    const user = userEvent.setup();
    const scanned = castSchema.parse({ ...cast, characters: { ...cast.characters, 叶清禾: { gender: "female" } } });
    vi.mocked(castScan).mockResolvedValue({ asked: 1, filled: 1, failedBatches: 0, cast: scanned });
    vi.mocked(castCleanAddressing).mockResolvedValue(["宋时安→贺静昭"]);
    const onStoryChanged = renderPanel();
    await screen.findByText("贺静昭");
    await user.click(screen.getByRole("button", { name: /Quét giới tính/ }));
    expect(await screen.findByText(/Đã điền 1 \/ 1 tên/)).toBeInTheDocument();
    expect(within(screen.getByText("叶清禾").closest("li")!).getByLabelText("Giới tính 叶清禾")).toHaveValue("female");

    await user.click(screen.getByRole("button", { name: "Dọn cặp trái giới" }));
    expect(await screen.findByText(/Đã xoá 1 cặp trái giới/)).toBeInTheDocument();
    expect(castCleanAddressing).toHaveBeenCalledWith("D:\\t");
    expect(onStoryChanged).toHaveBeenCalled();
  });

  it("truyện từ 30 chương có cặp mà chưa có mốc đổi nào thì nhắc thêm mốc; truyện mới hoặc đã có mốc thì không", async () => {
    vi.mocked(castLoad).mockResolvedValue(castSchema.parse({ characters: {}, addressing: {} }));
    const many = Array.from({ length: 30 }, (_, i) => String(i + 1).padStart(4, "0"));
    const { unmount } = render(
      <CastPanel root={"D:\\t"} names={names} addressing={addressing} chapterIds={many} running={false} onStoryChanged={vi.fn()} />,
    );
    const notice = await screen.findByRole("status", { name: "Xưng hô chưa có mốc đổi" });
    expect(notice).toHaveTextContent("2 cặp đang giữ nguyên từ lúc hai người mới gặp");
    expect(screen.queryByText("Chưa có mốc nào.")).not.toBeInTheDocument();
    unmount();

    render(
      <CastPanel root={"D:\\t"} names={names} addressing={addressing} chapterIds={many.slice(0, 29)} running={false} onStoryChanged={vi.fn()} />,
    );
    expect(await screen.findByText("Chưa có mốc nào.")).toBeInTheDocument();
    expect(screen.queryByRole("status", { name: "Xưng hô chưa có mốc đổi" })).not.toBeInTheDocument();
  });

  it("đã có mốc đổi xưng hô thì không nhắc dù truyện dài", async () => {
    const many = Array.from({ length: 40 }, (_, i) => String(i + 1).padStart(4, "0"));
    render(
      <CastPanel root={"D:\\t"} names={names} addressing={addressing} chapterIds={many} running={false} onStoryChanged={vi.fn()} />,
    );
    expect(await screen.findByRole("list", { name: "Mốc đổi xưng hô" })).toBeInTheDocument();
    expect(screen.queryByRole("status", { name: "Xưng hô chưa có mốc đổi" })).not.toBeInTheDocument();
  });
});
