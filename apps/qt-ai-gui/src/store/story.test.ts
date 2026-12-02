import { beforeEach, describe, expect, it, vi } from "vitest";

import { DEFAULT_STEP_EFFORTS, storySnapshotSchema } from "@/lib/schema";
import type { StorySnapshot } from "@/lib/types";
import {
  isRunning,
  runningRoots,
  selectCurrentLogs,
  selectCurrentProgress,
  selectCurrentSession,
  sessionOf,
  useStoryStore,
} from "@/store/story";

vi.mock("@/lib/api", () => ({ progressDrift: vi.fn() }));

const A = "D:\\lib\\a";
const B = "D:\\lib\\b";

function snapshotFor(root: string, sessionRunning = false): StorySnapshot {
  return storySnapshotSchema.parse({
    root,
    chapters: [],
    counts: { total: 0, queued: 0, translating: 0, done: 0, error: 0, skipped: 0, withWarnings: 0 },
    settings: { minLengthRatio: 0.75, maxReviewRounds: 3, chaptersPerSession: 10 },
    story: {
      name: "",
      sourceUrl: "",
      protagonist: "",
      summary: "",
      genre: { setting: "ancient" as const, names: "han" as const },
      glossary: { names: {}, places: {}, items: {}, creatures: {}, skills: {}, common: {}, signature_phrases: {} },
      style: { voice: "", toneRules: [], signaturePhrases: {}, avoid: [] },
      customPrompt: "",
      checkRules: [],
      autoGlossaryLog: [],
      autoGlossary: "inherit" as const,
    },
    sessionRunning,
  });
}

beforeEach(() => {
  useStoryStore.setState({
    sessions: {},
    progress: {},
    logs: {},
    roots: {},
    names: {},
    opened: [],
    views: {},
    root: undefined,
    snapshot: undefined,
    selectedId: undefined,
    statusFilter: "all",
    searchQuery: "",
  });
});

describe("applySessionEvent theo truyện", () => {
  it("started/progress/stopped của hai truyện không lẫn nhau; khoá đường dẫn bỏ hoa thường", () => {
    const store = useStoryStore.getState();
    store.applySessionEvent(A, { type: "started", session_no: 2 });
    store.applySessionEvent("d:/lib/b/", { type: "started", session_no: 1 });
    store.applySessionEvent(A, {
      type: "progress",
      done: 3,
      queued: 1,
      translating: 1,
      error: 0,
      skipped: 0,
      warnings_count: 1,
      current: "0005",
    });
    store.applySessionEvent(B, { type: "stopped", kind: "agy_failed", code: 3 });
    const state = useStoryStore.getState();
    expect(sessionOf(state, A)).toEqual({ status: "running", sessionNo: 2 });
    expect(sessionOf(state, "D:\\LIB\\B")).toMatchObject({
      status: "stopped",
      reason: { kind: "agy_failed", code: 3 },
    });
    expect(state.progress["d:\\lib\\a"]?.current).toBe("0005");
    expect(state.progress["d:\\lib\\b"]).toBeUndefined();
    expect(isRunning(state, A) && !isRunning(state, B)).toBe(true);
    expect(runningRoots(state)).toEqual([A]);
  });

  it("started kèm đường gọi qt-ai (MCP/terminal); chờ quota hay chờ thử lại vẫn giữ", () => {
    const store = useStoryStore.getState();
    store.applySessionEvent(A, { type: "started", session_no: 1, link: "mcp" });
    expect(sessionOf(useStoryStore.getState(), A)).toEqual({ status: "running", sessionNo: 1, link: "mcp" });
    store.applySessionEvent(A, { type: "quota_wait", until: 1_791_229_542_000 });
    expect(sessionOf(useStoryStore.getState(), A)).toMatchObject({ link: "mcp", waitUntil: 1_791_229_542_000 });
    store.applySessionEvent(A, { type: "retry_wait", until: 1, attempt: 1, max: 6, reason: { kind: "no_progress" } });
    expect(sessionOf(useStoryStore.getState(), A)).toMatchObject({ link: "mcp", retry: { attempt: 1 } });
    store.applySessionEvent(A, { type: "started", session_no: 2, link: "shell" });
    expect(sessionOf(useStoryStore.getState(), A)).toEqual({ status: "running", sessionNo: 2, link: "shell" });
  });

  it("quota_wait: phiên vẫn running kèm giờ chờ, giữ số phiên; started lượt kế xoá giờ chờ", () => {
    const store = useStoryStore.getState();
    store.applySessionEvent(A, { type: "started", session_no: 3 });
    store.applySessionEvent(A, { type: "quota_wait", until: 1_791_229_542_000 });
    expect(sessionOf(useStoryStore.getState(), A)).toEqual({ status: "running", sessionNo: 3, waitUntil: 1_791_229_542_000 });
    expect(isRunning(useStoryStore.getState(), A)).toBe(true);
    store.applySessionEvent(A, { type: "started", session_no: 3 });
    expect(sessionOf(useStoryStore.getState(), A)).toEqual({ status: "running", sessionNo: 3 });
    // Hết quota mà không bật tự chạy lại: dừng với lý do riêng.
    store.applySessionEvent(A, { type: "stopped", kind: "quota_exhausted", reset_at: 1_791_229_482_000 });
    expect(sessionOf(useStoryStore.getState(), A)).toMatchObject({
      status: "stopped",
      reason: { kind: "quota_exhausted", reset_at: 1_791_229_482_000 },
    });
  });

  it("retry_wait: lỗi tạm lúc treo qua đêm — vẫn running, kèm giờ thử lại và lần thử; started lượt kế xoá", () => {
    const store = useStoryStore.getState();
    store.applySessionEvent(A, { type: "started", session_no: 4 });
    store.applySessionEvent(A, {
      type: "retry_wait",
      until: 1_791_229_542_000,
      attempt: 2,
      max: 6,
      reason: { kind: "agy_failed", code: 1 },
    });
    expect(sessionOf(useStoryStore.getState(), A)).toEqual({
      status: "running",
      sessionNo: 4,
      waitUntil: 1_791_229_542_000,
      retry: { attempt: 2, max: 6, reason: { kind: "agy_failed", code: 1 } },
    });
    store.applySessionEvent(A, { type: "started", session_no: 4 });
    expect(sessionOf(useStoryStore.getState(), A)).toEqual({ status: "running", sessionNo: 4 });
  });

  it("agy_log nối vào ring buffer 2000 dòng riêng từng truyện; clearLogs chỉ xoá truyện đó", () => {
    for (let i = 0; i < 2100; i += 1) {
      useStoryStore.getState().applySessionEvent(A, { type: "agy_log", line: `l${i}`, stream: "stdout" });
    }
    useStoryStore.getState().applySessionEvent(B, { type: "agy_log", line: "b0", stream: "stderr" });
    const logsA = useStoryStore.getState().logs["d:\\lib\\a"] ?? [];
    expect(logsA).toHaveLength(2000);
    expect(logsA[0]?.line).toBe("l100");
    expect(logsA[1999]?.seq).toBeGreaterThan(logsA[0]?.seq ?? Number.MAX_SAFE_INTEGER);
    expect(useStoryStore.getState().logs["d:\\lib\\b"]).toHaveLength(1);
    useStoryStore.getState().clearLogs(A);
    expect(useStoryStore.getState().logs["d:\\lib\\a"]).toHaveLength(0);
    expect(useStoryStore.getState().logs["d:\\lib\\b"]).toHaveLength(1);
  });

  it("selector hiện tại đọc theo truyện đang mở, trả tham chiếu ổn định khi rỗng", () => {
    useStoryStore.getState().applySessionEvent(A, { type: "started", session_no: 1 });
    useStoryStore.getState().openStory(snapshotFor(B));
    const s1 = useStoryStore.getState();
    expect(selectCurrentSession(s1)).toEqual({ status: "idle" });
    expect(selectCurrentProgress(s1)).toBeUndefined();
    expect(selectCurrentLogs(s1)).toBe(selectCurrentLogs(useStoryStore.getState()));
    // Rust xác nhận đang chạy → giữ nguyên sessionNo đã nhận từ event, không reset về 0.
    useStoryStore.getState().openStory(snapshotFor(A, true));
    expect(selectCurrentSession(useStoryStore.getState())).toEqual({ status: "running", sessionNo: 1 });
  });
});

describe("openStory/closeStory", () => {
  it("đổi màn hình, reset chọn, giữ phiên của truyện khác; sessionRunning từ Rust đồng bộ trạng thái", () => {
    useStoryStore.getState().applySessionEvent(B, { type: "started", session_no: 4 });
    useStoryStore.getState().openStory(snapshotFor(A, true));
    let state = useStoryStore.getState();
    expect(state.screen).toBe("workbench");
    expect(state.root).toBe(A);
    expect(sessionOf(state, A)).toEqual({ status: "running", sessionNo: 0 }); // Rust bảo đang chạy → running
    expect(sessionOf(state, B)).toEqual({ status: "running", sessionNo: 4 }); // truyện khác không bị đụng

    useStoryStore.getState().closeStory();
    state = useStoryStore.getState();
    expect(state.screen).toBe("picker");
    expect(state.snapshot).toBeUndefined();
    expect(runningRoots(state).sort()).toEqual([A, B]); // đóng truyện không xoá phiên

    // Rust bảo không chạy nữa (phiên kết thúc lúc app không nghe) → về idle.
    useStoryStore.getState().openStory(snapshotFor(A, false));
    expect(sessionOf(useStoryStore.getState(), A)).toEqual({ status: "idle" });
  });

  it("switchStory giữ trang đang xem và ghi tên truyện vào names", () => {
    useStoryStore.getState().openStory({ ...snapshotFor(A), story: { ...snapshotFor(A).story, name: "Alpha" } });
    useStoryStore.getState().setPage("story");
    useStoryStore.getState().switchStory({ ...snapshotFor(B), story: { ...snapshotFor(B).story, name: "Bravo" } });
    const state = useStoryStore.getState();
    expect(state.root).toBe(B);
    expect(state.page).toBe("story");
    expect(state.names).toEqual({ "d:\\lib\\a": "Alpha", "d:\\lib\\b": "Bravo" });
    expect(state.opened).toEqual([A, B]); // thứ tự mở lần đầu
    useStoryStore.getState().switchStory(snapshotFor("d:/lib/a/"));
    expect(useStoryStore.getState().opened).toEqual([A, B]); // quay lại truyện cũ (khác chữ): không đổi chỗ, không nhân đôi
  });

  it("đổi truyện qua lại thì về đúng chương, bộ lọc, ô tìm đã xem của từng truyện", () => {
    const withChapters = (root: string, ids: string[]) => ({
      ...snapshotFor(root),
      chapters: ids.map((id) => ({ id, status: "done" as const, reviewRound: 0, reason: null, warnings: [] })),
    });
    const store = useStoryStore.getState;
    store().openStory(withChapters(A, ["a-1", "a-2", "a-579"]));
    store().select("a-579");
    store().setStatusFilter("done");
    store().switchStory(withChapters(B, ["b-1", "b-2"]));
    expect(store().selectedId).toBeUndefined(); // truyện mới mở lần đầu: chưa chọn gì
    expect(store().statusFilter).toBe("all");
    store().select("b-2");
    store().setSearchQuery("b");

    store().switchStory(withChapters(A, ["a-1", "a-2", "a-579"]));
    expect(store().selectedId).toBe("a-579");
    expect(store().statusFilter).toBe("done");
    expect(store().searchQuery).toBe("");
    store().switchStory(withChapters(B, ["b-1", "b-2"]));
    expect(store().selectedId).toBe("b-2");
    expect(store().searchQuery).toBe("b");

    // Đóng rồi mở lại từ màn chọn truyện cũng về chỗ cũ; chương đã bị xoá thì bỏ chọn.
    store().closeStory();
    store().openStory(withChapters(B, ["b-1"]));
    expect(store().selectedId).toBeUndefined();
    expect(store().searchQuery).toBe("b");
    // Bộ lọc không còn chương nào (hết chương lỗi) thì về Tất cả.
    store().setStatusFilter("error");
    store().switchStory(withChapters(A, ["a-1"]));
    store().switchStory(withChapters(B, ["b-1"]));
    expect(store().statusFilter).toBe("all");
  });

  it("page mặc định translate, openStory reset về translate, setPage đổi", () => {
    useStoryStore.getState().setPage("settings");
    expect(useStoryStore.getState().page).toBe("settings");
    useStoryStore.getState().setSearchQuery("00");
    useStoryStore.getState().openStory(snapshotFor("D:\\t"));
    expect(useStoryStore.getState().page).toBe("translate");
    expect(useStoryStore.getState().searchQuery).toBe("");
  });

  it("openStory đẩy root lên đầu config.recent như touch_recent bên Rust (khử trùng, tối đa 10)", () => {
    const snapshot = snapshotFor("D:\\moi");
    const config = {
      engine: "agy" as const,
      api: {
        provider: "gemini" as const,
        gemini: { apiKey: "", model: "", baseUrl: "", effort: DEFAULT_STEP_EFFORTS },
        openai: { apiKey: "", model: "", baseUrl: "", effort: DEFAULT_STEP_EFFORTS },
      },
      agyPath: null,
      model: null,
      maxSessions: 50,
      maxParallel: 2,
      recent: ["D:\\a", "D:\\moi", ...Array.from({ length: 9 }, (_, i) => `D:\\cu${i}`)],
      libraryRoot: null,
      palette: "editorial",
      themeMode: "system",
      readingWidth: "normal",
      lineNumbers: false,
      librarySort: "updated",
      resumeOnQuota: false,
      useMcp: true,
      autoUpdateExtensions: true,
      closeToTray: false,
    };
    useStoryStore.getState().setConfig(config);
    useStoryStore.getState().openStory(snapshot);
    const recent = useStoryStore.getState().config?.recent ?? [];
    expect(recent[0]).toBe("D:\\moi");
    expect(recent.filter((r) => r === "D:\\moi")).toHaveLength(1);
    expect(recent).toHaveLength(10);
    expect(recent[1]).toBe("D:\\a");
    // Chưa nạp config (probe chưa xong) thì không được tự bịa config.
    useStoryStore.setState({ config: undefined });
    useStoryStore.getState().openStory(snapshot);
    expect(useStoryStore.getState().config).toBeUndefined();
  });
});

describe("baseVersion", () => {
  it("bumpBaseVersion tăng để hook defaults nạp lại", () => {
    const before = useStoryStore.getState().baseVersion;
    useStoryStore.getState().bumpBaseVersion();
    expect(useStoryStore.getState().baseVersion).toBe(before + 1);
  });
});

describe("setSnapshot · độ lệch tiến độ", () => {
  it("snapshot thường (không kèm độ lệch) giữ độ lệch đã biết của cùng truyện; snapshot kèm độ lệch thì thay", () => {
    const store = useStoryStore.getState();
    store.openStory({ ...snapshotFor(A), progressDrift: { untracked: 549, missing: 0 } });
    useStoryStore.getState().setSnapshot(snapshotFor(A));
    expect(useStoryStore.getState().snapshot?.progressDrift).toEqual({ untracked: 549, missing: 0 });
    useStoryStore.getState().setSnapshot({ ...snapshotFor(A), progressDrift: null });
    expect(useStoryStore.getState().snapshot?.progressDrift).toEqual({ untracked: 549, missing: 0 });
    useStoryStore.getState().setSnapshot({ ...snapshotFor(A), progressDrift: { untracked: 0, missing: 1 } });
    expect(useStoryStore.getState().snapshot?.progressDrift).toEqual({ untracked: 0, missing: 1 });
    // Truyện khác không kế thừa.
    useStoryStore.getState().setSnapshot({ ...snapshotFor(A), progressDrift: { untracked: 5, missing: 0 } });
    useStoryStore.getState().setSnapshot(snapshotFor(B));
    expect(useStoryStore.getState().snapshot?.progressDrift ?? null).toBeNull();
  });
});

describe("refreshProgressDrift", () => {
  it("đang biết có chương lệch thì hỏi lại và cập nhật (untracked 0 → banner tắt); truyện khác hoặc không lệch thì không hỏi", async () => {
    const { progressDrift } = await import("@/lib/api");
    vi.mocked(progressDrift).mockReset().mockResolvedValue({ untracked: [], missing: ["0009"] });
    useStoryStore.getState().openStory({ ...snapshotFor(A), progressDrift: { untracked: 549, missing: 0 } });
    await useStoryStore.getState().refreshProgressDrift(B);
    expect(progressDrift).not.toHaveBeenCalled();
    await useStoryStore.getState().refreshProgressDrift(A);
    expect(progressDrift).toHaveBeenCalledWith(A);
    expect(useStoryStore.getState().snapshot?.progressDrift).toEqual({ untracked: 0, missing: 1 });
    // Không còn gì để nhắc thì khỏi đọc lại out/.
    await useStoryStore.getState().refreshProgressDrift(A);
    expect(progressDrift).toHaveBeenCalledTimes(1);
  });

  it("lỗi thì giữ con số cũ", async () => {
    const { progressDrift } = await import("@/lib/api");
    vi.mocked(progressDrift).mockReset().mockRejectedValue(new Error("hỏng"));
    useStoryStore.getState().openStory({ ...snapshotFor(A), progressDrift: { untracked: 3, missing: 0 } });
    await useStoryStore.getState().refreshProgressDrift(A);
    expect(useStoryStore.getState().snapshot?.progressDrift).toEqual({ untracked: 3, missing: 0 });
  });
});

describe("openConverter/closeConverter", () => {
  it("mở công cụ chuyển từ truyện thì quay lại truyện; truyện đã đóng thì về màn chọn truyện", () => {
    useStoryStore.getState().openStory(snapshotFor(A, false));
    useStoryStore.getState().openConverter();
    expect(useStoryStore.getState()).toMatchObject({ screen: "converter", toolFrom: "workbench", root: A });
    useStoryStore.getState().openConverter();
    expect(useStoryStore.getState().toolFrom).toBe("workbench"); // bấm lại không ghi đè màn quay về
    useStoryStore.getState().closeConverter();
    expect(useStoryStore.getState().screen).toBe("workbench");

    useStoryStore.getState().closeStory();
    useStoryStore.getState().openConverter();
    expect(useStoryStore.getState().toolFrom).toBe("picker");
    useStoryStore.getState().closeConverter();
    expect(useStoryStore.getState().screen).toBe("picker");
  });
});
