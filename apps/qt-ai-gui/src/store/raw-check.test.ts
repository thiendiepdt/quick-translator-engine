import { beforeEach, describe, expect, it, vi } from "vitest";

import { rawInfo, rawToc, type RawInfo, type RawToc } from "@/lib/api";
import { invalidateRawChecks, loadRawToc, rawConfigured, rawProblem, rememberRawToc, resetRawChecks, useRawNew } from "@/store/raw-check";

vi.mock("@/lib/api", () => ({ rawInfo: vi.fn(), rawToc: vi.fn() }));

const info = {
  rawUrl: "https://a.test/book/1",
  extension: { id: "x", name: "Demo" },
  candidates: [{ id: "x", name: "Demo" }],
  installed: 1,
  extConfig: { auth: { required: true, scheme: "apiKey" } },
} as unknown as RawInfo;

const toc = {
  rows: [
    { index: 1, id: "1", title: "a", locked: false, file: "a", status: "have" },
    { index: 2, id: "2", title: "b", locked: false, file: null, status: "missing" },
    { index: 3, id: "3", title: "c", locked: true, file: null, status: "locked" },
  ],
  lastIndex: 1,
} as unknown as RawToc;

describe("raw-check", () => {
  beforeEach(() => {
    resetRawChecks();
    vi.mocked(rawInfo).mockReset().mockResolvedValue(info);
    vi.mocked(rawToc).mockReset().mockResolvedValue(toc);
  });

  it("đủ cài đặt mới tải; mở truyện và vào trang dùng chung một lần tải", async () => {
    const [a, b] = await Promise.all([loadRawToc("D:\\s"), loadRawToc("D:\\s")]);
    expect(a).toBe(b);
    expect(rawToc).toHaveBeenCalledTimes(1);
    expect(useRawNew.getState().counts["D:\\s"]).toBe(1);
    await loadRawToc("D:\\s", { force: true });
    expect(rawToc).toHaveBeenCalledTimes(2);
    rememberRawToc("D:\\s", { ...toc, rows: toc.rows.map((r) => ({ ...r, status: "have" as const })) });
    expect(useRawNew.getState().counts["D:\\s"]).toBe(0);
  });

  it("lượt nền không mở cửa sổ: cần đăng nhập thì chấm cảnh báo; trang Tải raw dùng lại lượt đó mà hỏng vì cần đăng nhập thì tải lại được mở cửa sổ", async () => {
    const needs = Object.assign(new Error("Tài khoản QQ阅读 cần đăng nhập lại — mở trang Tải raw để đăng nhập"), { kind: "needs_login" });
    vi.mocked(rawToc).mockRejectedValueOnce(needs);
    await expect(loadRawToc("D:\\s", { background: true })).rejects.toBe(needs);
    expect(rawToc).toHaveBeenLastCalledWith("D:\\s", undefined, true);
    expect(useRawNew.getState().problems["D:\\s"]).toBe("Tài khoản QQ阅读 cần đăng nhập lại — mở trang Tải raw để đăng nhập");
    expect(useRawNew.getState().counts["D:\\s"]).toBeNull();

    // Lượt nền còn đang chạy lúc vào trang Tải raw.
    let fail: (error: Error) => void = () => undefined;
    vi.mocked(rawToc).mockReset().mockReturnValueOnce(new Promise<RawToc>((_resolve, reject) => (fail = reject))).mockResolvedValue(toc);
    const background = loadRawToc("D:\\v", { background: true });
    const page = loadRawToc("D:\\v");
    await vi.waitFor(() => expect(rawToc).toHaveBeenCalledTimes(1));
    fail(needs);
    await expect(background).rejects.toBe(needs);
    expect(await page).toBe(toc);
    expect(rawToc).toHaveBeenCalledTimes(2);
    expect(rawToc).toHaveBeenLastCalledWith("D:\\v", undefined, false);
    expect(useRawNew.getState().problems["D:\\v"]).toBeNull();
  });

  it("chưa đủ cài đặt thì không gọi extension", async () => {
    vi.mocked(rawInfo).mockResolvedValue({ ...info, extConfig: { auth: { required: true, scheme: null } } } as unknown as RawInfo);
    expect(await loadRawToc("D:\\t")).toBeNull();
    expect(rawToc).not.toHaveBeenCalled();
    expect(useRawNew.getState().counts["D:\\t"]).toBeNull();
    expect(rawConfigured({ ...info, extension: null })).toBe(false);
    expect(useRawNew.getState().problems["D:\\t"]).toBe("Demo chưa nhập API key / đăng nhập");
  });

  it("lý do chưa tải raw được: link, extension, chọn extension, auth", () => {
    const with_ = (patch: Partial<RawInfo>) => rawProblem({ ...info, ...patch });
    expect(with_({ rawUrl: "  " })).toBe("chưa có link tải raw");
    expect(with_({ rawUrl: "https://www.book.qq.com/x", candidates: [], extension: null, installed: 0 })).toBe("chưa cài extension tải raw nào");
    expect(with_({ rawUrl: "https://www.book.qq.com/x", candidates: [], extension: null, installed: 3 })).toBe("chưa có extension tải raw cho book.qq.com");
    expect(with_({ candidates: [info.extension!, info.extension!], extension: null })).toBe("có 2 extension khớp link, chưa chọn cái nào");
    expect(with_({ extConfig: null })).toBeNull();
    const account = { title: "Tài khoản QQ阅读", required: true, help: null };
    const session = (over: object) => ({ loggedIn: false, expiresAt: null, hasData: false, account: null, guest: false, loggedAt: null, ...over });
    const withAccount = (over: object) => with_({ extConfig: { ...info.extConfig!, auth: null, account, session: session(over) } });
    expect(withAccount({})).toBe("chưa đăng nhập Tài khoản QQ阅读");
    expect(withAccount({ loggedIn: true, guest: true })).toBe("chưa đăng nhập Tài khoản QQ阅读");
    expect(withAccount({ loggedIn: true })).toBeNull();
  });

  it("đổi extension / kho / auth thì bỏ kết quả đã nhớ, tải lại", async () => {
    await loadRawToc("D:\\u");
    invalidateRawChecks();
    expect(useRawNew.getState().epoch).toBe(1);
    await loadRawToc("D:\\u");
    expect(rawToc).toHaveBeenCalledTimes(2);
  });
});
