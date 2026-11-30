import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { SIDEBAR_PAGE, StorySidebar } from "@/components/story-sidebar";
import { TooltipProvider } from "@/components/ui/tooltip";
import { openStory } from "@/lib/api";
import { dockEntries, initials, issuesLabel } from "@/lib/dock";
import { storySnapshotSchema } from "@/lib/schema";
import { useStoryStore } from "@/store/story";
import { stubIntersectionObserver } from "@/test/intersection";

vi.mock("@/lib/api", () => ({
  libraryList: vi.fn(() => Promise.resolve([])),
  openStory: vi.fn(),
  recentSummaries: vi.fn(() => Promise.resolve([])),
}));

const A = "D:\\lib\\alpha-beta";
const B = "D:\\lib\\bravo";
const C = "D:\\lib\\charlie";
const D = "D:\\lib\\delta";

function snapshot(root: string, name: string, sessionRunning = false) {
  return storySnapshotSchema.parse({
    root,
    chapters: [],
    counts: { total: 0, queued: 0, translating: 0, done: 0, error: 0, skipped: 0, withWarnings: 0 },
    settings: { minLengthRatio: 0.75, maxReviewRounds: 3, chaptersPerSession: 10 },
    story: {
      name,
      sourceUrl: "",
      protagonist: "",
      summary: "",
      genre: { setting: "ancient", names: "han" },
      glossary: { names: {}, places: {}, items: {}, creatures: {}, skills: {}, common: {}, signature_phrases: {} },
      style: { voice: "", toneRules: [], signaturePhrases: {}, avoid: [] },
      customPrompt: "",
      checkRules: [],
      autoGlossaryLog: [],
      autoGlossary: "inherit",
    },
    sessionRunning,
  });
}

function ui() {
  return render(
    <TooltipProvider>
      <StorySidebar />
    </TooltipProvider>,
  );
}

describe("StorySidebar", () => {
  beforeEach(() => {
    vi.mocked(openStory).mockReset();
    useStoryStore.setState({
      screen: "workbench",
      page: "story",
      root: A,
      snapshot: snapshot(A, "Alpha Beta"),
      // Mở theo thứ tự D → C → B → A (A mới nhất); B đang dịch, D đang dịch nhưng đã đóng.
      opened: [A, B, C, D],
      sessions: {
        "d:\\lib\\bravo": { status: "running", sessionNo: 1 },
        "d:\\lib\\delta": { status: "running", sessionNo: 2 },
        "d:\\lib\\charlie": { status: "idle" },
      },
      roots: { "d:\\lib\\bravo": B, "d:\\lib\\delta": D, "d:\\lib\\charlie": C },
      names: { "d:\\lib\\alpha-beta": "Alpha Beta", "d:\\lib\\bravo": "Bravo", "d:\\lib\\charlie": "Charlie", "d:\\lib\\delta": "Delta" },
      progress: {
        "d:\\lib\\bravo": { done: 5, queued: 5, translating: 0, error: 0, skipped: 0, warnings_count: 0, current: "0006" },
      },
      logs: {},
      issues: {},
    });
  });

  it("initials: hai từ đầu, một từ lấy 2 chữ, không tên thì lấy folder", () => {
    expect(initials("Alpha Beta", A)).toBe("AB");
    expect(initials("Bravo", B)).toBe("BR");
    expect(initials("", "D:\\lib\\ta-tuyet\\")).toBe("TT");
  });

  it("dockEntries: đang dịch trước (theo tên), rồi các truyện đã mở theo thứ tự mở lần đầu", () => {
    const entries = dockEntries(useStoryStore.getState());
    expect(entries.map((e) => e.root)).toEqual([B, D, A, C]);
    expect(entries[0]).toMatchObject({ running: true, percent: 50, currentChapter: "0006", current: false });
    expect(entries[2]).toMatchObject({ current: true, running: false, name: "Alpha Beta" });
  });

  it("truyện không dịch có nút gỡ khỏi danh sách (kể cả truyện đang mở); đang dịch thì không; gỡ không mở truyện", async () => {
    const user = userEvent.setup();
    ui();
    expect(screen.queryByRole("button", { name: "Gỡ Bravo khỏi danh sách" })).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Gỡ Delta khỏi danh sách" })).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Gỡ Alpha Beta khỏi danh sách" })).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Gỡ Charlie khỏi danh sách" }));
    expect(openStory).not.toHaveBeenCalled();
    expect(useStoryStore.getState().opened).toEqual([A, B, D]);
    expect(screen.getAllByRole("listitem")).toHaveLength(3);
    expect(screen.queryByRole("listitem", { name: /^Charlie/ })).not.toBeInTheDocument();
    expect(useStoryStore.getState().root).toBe(A);
  });

  it("bấm ô truyện khác → open_story rồi switchStory giữ trang; bấm truyện đang mở thì không gọi", async () => {
    vi.mocked(openStory).mockResolvedValue(snapshot(B, "Bravo", true));
    const user = userEvent.setup();
    ui();
    const items = screen.getAllByRole("listitem");
    expect(items).toHaveLength(4);
    expect(items[0]).toHaveAccessibleName("Bravo — Đang dịch · 0006 · 50%");
    expect(items[2]).toHaveAttribute("aria-current", "true");
    const [runningItem, , currentItem] = items;
    if (!runningItem || !currentItem) throw new Error("thiếu ô sidebar");

    await user.click(currentItem);
    expect(openStory).not.toHaveBeenCalled();

    await user.click(runningItem);
    await waitFor(() => expect(openStory).toHaveBeenCalledWith(B));
    await waitFor(() => expect(useStoryStore.getState().root).toBe(B));
    expect(useStoryStore.getState().page).toBe("story"); // giữ trang, không về Dịch
    expect(screen.getAllByRole("listitem")[0]).toHaveAttribute("aria-current", "true");
  });

  it("truyện có chương bỏ qua/lỗi hiện dòng nhắc trên thẻ, kể cả truyện đang không mở; hết thì dòng nhắc mất", () => {
    expect(issuesLabel({ skipped: 3, error: 1 })).toBe("3 bỏ qua · 1 lỗi");
    expect(issuesLabel({ skipped: 0, error: 0 })).toBe("");
    const store = useStoryStore.getState();
    // Phiên của Bravo (đang dịch, không mở) báo tiến độ có chương bỏ qua.
    store.applySessionEvent(B, {
      type: "progress",
      done: 5,
      queued: 3,
      translating: 0,
      error: 0,
      skipped: 2,
      warnings_count: 0,
      current: "0008",
    });
    // Truyện đang mở nạp lại snapshot có chương lỗi.
    const current = snapshot(A, "Alpha Beta");
    store.setSnapshot({ ...current, counts: { ...current.counts, total: 4, skipped: 1, error: 3 } });
    ui();
    const items = screen.getAllByRole("listitem");
    expect(items[0]).toHaveAccessibleName("Bravo — Đang dịch · 0008 · 50% — Cần xem: 2 bỏ qua");
    expect(items[0]).toHaveTextContent("2 bỏ qua");
    expect(items[2]).toHaveAccessibleName("Alpha Beta — Đang mở — Cần xem: 1 bỏ qua · 3 lỗi");
    expect(items[1]).toHaveAccessibleName("Delta — Đang dịch"); // không có gì cần xem thì không thêm chữ
    expect(screen.getAllByText(/bỏ qua/)).toHaveLength(2);

    // Người dùng dịch lại hết chương bỏ qua → dòng nhắc biến mất.
    store.applySessionEvent(B, {
      type: "progress",
      done: 7,
      queued: 3,
      translating: 0,
      error: 0,
      skipped: 0,
      warnings_count: 0,
      current: null,
    });
    expect(dockEntries(useStoryStore.getState()).find((e) => e.root === B)).toMatchObject({ skipped: 0, error: 0 });
  });

  it("phiên agy gắn nhãn MCP hay Shell trên thẻ, tooltip ghi rõ đường gọi qt-ai", () => {
    useStoryStore.getState().applySessionEvent(B, { type: "started", session_no: 1, link: "mcp" });
    ui();
    const items = screen.getAllByRole("listitem");
    expect(items[0]).toHaveAccessibleName("Bravo — Đang dịch · 0006 · 50% · qua MCP");
    expect(items[0]).toHaveTextContent("MCP");
    expect(items[1]).toHaveAccessibleName("Delta — Đang dịch");
    expect(items[1]).not.toHaveTextContent(/MCP|Shell/);
    act(() => useStoryStore.getState().applySessionEvent(B, { type: "started", session_no: 2, link: "shell" }));
    expect(screen.getAllByRole("listitem")[0]).toHaveAccessibleName("Bravo — Đang dịch · 0006 · 50% · qua terminal");
    expect(screen.getAllByRole("listitem")[0]).toHaveTextContent("Shell");
  });

  it("truyện đang chờ quota agy: thẻ ghi giờ tự dịch tiếp thay cho phần trăm", () => {
    const until = new Date();
    until.setHours(23, 58, 0, 0);
    useStoryStore.getState().applySessionEvent(B, { type: "quota_wait", until: until.getTime() });
    ui();
    const items = screen.getAllByRole("listitem");
    expect(items[0]).toHaveAccessibleName("Bravo — Chờ quota agy · tự dịch tiếp lúc 23:58");
    expect(items[0]).toHaveTextContent("chờ 23:58");
    expect(items[1]).toHaveAccessibleName("Delta — Đang dịch");
    expect(dockEntries(useStoryStore.getState())[0]).toMatchObject({ running: true, waitUntil: until.getTime() });
  });

  it("lỗi tạm qua đêm: thẻ ghi giờ thử lại; dừng bất thường thì thẻ ghi lý do bền", () => {
    const at = new Date();
    at.setHours(3, 12, 0, 0);
    const store = useStoryStore.getState();
    store.applySessionEvent(B, {
      type: "retry_wait",
      until: at.getTime(),
      attempt: 1,
      max: 6,
      reason: { kind: "no_progress" },
    });
    const { unmount } = ui();
    expect(screen.getAllByRole("listitem")[0]).toHaveAccessibleName(
      "Bravo — Lỗi tạm (không chốt được chương) · thử lại lúc 03:12 (lần 1/6)",
    );
    expect(screen.getAllByRole("listitem")[0]).toHaveTextContent("thử lại 03:12");
    unmount();
    store.applySessionEvent(B, { type: "stopped", kind: "agy_failed", code: 1 });
    ui();
    const card = screen.getAllByRole("listitem").find((item) => item.textContent?.includes("Bravo"));
    expect(card).toHaveTextContent(/Dừng \d\d:\d\d: agy lỗi \(mã 1\)/);
  });

  it("danh sách dài: hiện 12 ô rồi nút +N nạp thêm", async () => {
    const many = Array.from({ length: 30 }, (_, i) => `D:\\lib\\t${String(i).padStart(2, "0")}`);
    useStoryStore.setState({ opened: many, sessions: {}, roots: {}, names: {}, progress: {}, root: many[0] });
    const user = userEvent.setup();
    ui();
    expect(screen.getAllByRole("listitem")).toHaveLength(SIDEBAR_PAGE);
    await user.click(screen.getByRole("button", { name: `Xem thêm ${30 - SIDEBAR_PAGE} truyện` }));
    expect(screen.getAllByRole("listitem")).toHaveLength(SIDEBAR_PAGE * 2);
    await user.click(screen.getByRole("button", { name: /Xem thêm/ }));
    expect(screen.getAllByRole("listitem")).toHaveLength(30);
    expect(screen.queryByRole("button", { name: /Xem thêm/ })).not.toBeInTheDocument();
  });

  it("danh sách dài: cuộn gần cuối cột thì tự nạp đợt tiếp", () => {
    const io = stubIntersectionObserver();
    try {
      const many = Array.from({ length: 30 }, (_, i) => `D:\\lib\\t${String(i).padStart(2, "0")}`);
      useStoryStore.setState({ opened: many, sessions: {}, roots: {}, names: {}, progress: {}, root: many[0] });
      ui();
      expect(screen.getAllByRole("listitem")).toHaveLength(SIDEBAR_PAGE);
      io.reach();
      expect(screen.getAllByRole("listitem")).toHaveLength(SIDEBAR_PAGE * 2);
      io.reach();
      expect(screen.getAllByRole("listitem")).toHaveLength(30);
      expect(io.live()).toHaveLength(0);
    } finally {
      io.restore();
    }
  });

  it("Ctrl+K mở dialog chuyển truyện", async () => {
    const user = userEvent.setup();
    ui();
    await user.keyboard("{Control>}k{/Control}");
    expect(await screen.findByRole("dialog", { name: "Chuyển truyện" })).toBeInTheDocument();
  });
});
