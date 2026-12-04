import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { GlossaryPendingPanel } from "@/components/glossary-pending-panel";
import { glossaryBackfill, glossaryPendingList, glossaryPendingResolve, glossaryScan } from "@/lib/api";

vi.mock("@/lib/api", () => ({
  glossaryPendingList: vi.fn(),
  glossaryPendingResolve: vi.fn(),
  glossaryScan: vi.fn(),
  glossaryBackfill: vi.fn(),
}));

const twin = {
  source: "萧姹",
  target: "Tiêu Xá",
  category: "names",
  chapter: "0276",
  similarSource: "萧诧",
  similarTarget: "Tiêu Sá",
  similarCategory: "names",
  kind: "homophone" as const,
  sourceCount: 7,
  similarCount: 955,
};

describe("GlossaryPendingPanel", () => {
  beforeEach(() => {
    vi.mocked(glossaryPendingList).mockReset();
    vi.mocked(glossaryPendingResolve).mockReset();
    vi.mocked(glossaryScan).mockResolvedValue({ total: 0, chapters: 0, skipped: 0, hits: [] });
  });

  it("không có câu hỏi thì không hiện gì", async () => {
    vi.mocked(glossaryPendingList).mockResolvedValue([]);
    const { container } = render(<GlossaryPendingPanel root={"D:\\t"}running={false} dirty={false} onStoryChanged={vi.fn()} />);
    await waitFor(() => expect(glossaryPendingList).toHaveBeenCalled());
    expect(container).toBeEmptyDOMElement();
  });

  it("dùng tên cũ: gọi resolve, nạp lại hồ sơ và mở Rà chương cũ điền sẵn tên cần thay", async () => {
    const user = userEvent.setup();
    const onStoryChanged = vi.fn();
    vi.mocked(glossaryPendingList).mockResolvedValueOnce([twin]).mockResolvedValue([]);
    vi.mocked(glossaryPendingResolve).mockResolvedValue({ key: "萧姹", from: "Tiêu Xá", to: "Tiêu Sá" });
    render(<GlossaryPendingPanel root={"D:\\t"}running={false} dirty={false} onStoryChanged={onStoryChanged} />);
    expect(await screen.findByText(/raw 955 lần/)).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Cùng một — dùng “Tiêu Sá”" }));
    expect(glossaryPendingResolve).toHaveBeenCalledWith("D:\\t", "萧姹", "keepOld");
    expect(onStoryChanged).toHaveBeenCalled();
    expect(await screen.findByRole("dialog")).toBeInTheDocument();
    expect(screen.getByDisplayValue("Tiêu Xá")).toBeInTheDocument();
  });

  const oldUsage = {
    source: "第二次未来模拟",
    target: "Lần Mô Phỏng Tương Lai Thứ Hai",
    category: "common",
    chapter: "0330",
    similarSource: "第二次未来模拟",
    similarTarget: "",
    similarCategory: "common",
    kind: "oldUsage" as const,
    sourceCount: 12,
    similarCount: 10,
  };
  const lacking = {
    total: 10,
    chapters: 6,
    skipped: 0,
    hits: [{ chapter: "0329", paragraph: 2, text: "Trần Phàm mở 【Mô Phỏng Tương Lai Lần Thứ Hai】." }],
  };

  it("Rà chương cũ không bỏ câu hỏi: lỡ đóng hộp thoại vẫn mở lại được; thay xong hết thì câu hỏi tự mất", async () => {
    const user = userEvent.setup();
    vi.mocked(glossaryPendingList).mockResolvedValueOnce([oldUsage]).mockResolvedValueOnce([oldUsage]).mockResolvedValue([]);
    vi.mocked(glossaryScan).mockResolvedValueOnce(lacking).mockResolvedValueOnce(lacking);
    vi.mocked(glossaryPendingResolve).mockResolvedValue(null);
    render(<GlossaryPendingPanel root={"D:\\t"} running={false} dirty={false} onStoryChanged={vi.fn()} />);

    await user.click(await screen.findByRole("button", { name: "Rà chương cũ" }));
    expect(await screen.findByRole("dialog")).toBeInTheDocument();
    await user.keyboard("{Escape}");
    await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument());
    expect(glossaryPendingResolve).not.toHaveBeenCalled();

    await user.click(screen.getByRole("button", { name: "Rà chương cũ" }));
    expect(await screen.findByText(/^10 đoạn ở 6 chương/)).toBeInTheDocument();
    expect(glossaryPendingResolve).not.toHaveBeenCalled();
    vi.mocked(glossaryBackfill).mockResolvedValue({ chapters: 6, paragraphs: 10, occurrences: 10, skipped: 0 });
    await user.type(screen.getByLabelText("Cụm sai"), "Mô Phỏng Tương Lai Lần Thứ Hai");
    await user.click(screen.getByRole("button", { name: /Xem trước/ }));
    await user.click(await screen.findByRole("button", { name: /Thay trong chương cũ/ }));
    await waitFor(() => expect(glossaryPendingResolve).toHaveBeenCalledWith("D:\\t", "第二次未来模拟", "dismiss"));
  });

  it("câu Rà chương cũ sinh ra sau khi gộp ghi cách dịch cũ và điền sẵn vào ô Cụm sai", async () => {
    const user = userEvent.setup();
    vi.mocked(glossaryPendingList).mockResolvedValue([{ ...oldUsage, source: "萧姹", target: "Tiêu Sá", similarTarget: "Tiêu Xá" }]);
    vi.mocked(glossaryScan).mockResolvedValue(lacking);
    render(<GlossaryPendingPanel root={"D:\\t"} running={false} dirty={false} onStoryChanged={vi.fn()} />);
    expect(await screen.findByText(/cách dịch cũ “Tiêu Xá”/)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Giữ cách cũ/ })).not.toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Rà chương cũ" }));
    expect(await screen.findByLabelText("Cụm sai")).toHaveValue("Tiêu Xá");
  });

  it("cách cũ app đoán: chọn giữ cách cũ thì glossary đổi theo và mở Rà thay cách mới bằng cách cũ", async () => {
    const user = userEvent.setup();
    const onStoryChanged = vi.fn();
    const guessed = { ...oldUsage, source: "渔户", target: "ngư hộ", similarTarget: "dân chài", guessed: true };
    vi.mocked(glossaryPendingList).mockResolvedValueOnce([guessed]).mockResolvedValue([]);
    vi.mocked(glossaryPendingResolve).mockResolvedValue({ key: "渔户", from: "ngư hộ", to: "dân chài" });
    vi.mocked(glossaryScan).mockResolvedValue(lacking);
    render(<GlossaryPendingPanel root={"D:\\t"} running={false} dirty={false} onStoryChanged={onStoryChanged} />);
    expect(await screen.findByText(/cách dịch cũ “dân chài”/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Dùng cách mới “ngư hộ” — rà chương cũ" })).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Giữ cách cũ “dân chài”" }));
    expect(glossaryPendingResolve).toHaveBeenCalledWith("D:\\t", "渔户", "keepOld");
    expect(onStoryChanged).toHaveBeenCalled();
    expect(await screen.findByLabelText("Cụm sai")).toHaveValue("ngư hộ");
  });

  it("form chưa lưu thì khoá nút; tên có · chỉ có nút Đã xem", async () => {
    vi.mocked(glossaryPendingList).mockResolvedValue([{ ...twin, kind: "dotSegment" }]);
    render(<GlossaryPendingPanel root={"D:\\t"}running={false} dirty onStoryChanged={vi.fn()} />);
    const seen = await screen.findByRole("button", { name: /Đã xem/ });
    expect(seen).toBeDisabled();
    expect(screen.queryByRole("button", { name: /Cùng một/ })).not.toBeInTheDocument();
    expect(screen.getByText(/Lưu thay đổi trên form trước/)).toBeInTheDocument();
  });
});
