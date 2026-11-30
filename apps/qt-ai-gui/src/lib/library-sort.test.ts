import { describe, expect, it } from "vitest";

import { librarySortOf, remainingChapters, sortLibrary } from "@/lib/library-sort";
import type { RecentSummary } from "@/lib/types";

const row = (root: string, name: string | null, done: number | null, total: number | null): RecentSummary => ({ root, name, done, total });

// Thứ tự đến = "Mới cập nhật".
const rows = [
  row("D:\\lib\\xong-a", "Truyện Xong A", 505, 505),
  row("D:\\lib\\con-nhieu", "Vô Hạn", 2, 503),
  row("D:\\lib\\chua-init", null, null, null),
  row("D:\\lib\\con-it", "Ác Nữ", 117, 120),
  row("D:\\lib\\con-vua", "Đấu Phá", 190, 310),
  row("D:\\lib\\xong-b", "bá đạo", 98, 98),
];
const names = (list: RecentSummary[]) => list.map((item) => item.root.split("\\").pop());

describe("library-sort", () => {
  it("chưa dịch = tổng − đã dịch; chưa khởi tạo là null", () => {
    expect(remainingChapters({ done: 2, total: 503 })).toBe(501);
    expect(remainingChapters({ done: null, total: 10 })).toBe(10);
    expect(remainingChapters({ done: null, total: null })).toBeNull();
  });

  it("còn nhiều / ít chương: chỉ xếp truyện còn dở, truyện xong theo sau giữ thứ tự cập nhật, chưa khởi tạo cuối", () => {
    expect(names(sortLibrary(rows, "remainingDesc"))).toEqual(["con-nhieu", "con-vua", "con-it", "xong-a", "xong-b", "chua-init"]);
    expect(names(sortLibrary(rows, "remainingAsc"))).toEqual(["con-it", "con-vua", "con-nhieu", "xong-a", "xong-b", "chua-init"]);
  });

  it("tên A → Z theo tiếng Việt, không phân hoa thường; Mới cập nhật giữ nguyên thứ tự đến", () => {
    expect(names(sortLibrary(rows, "name"))).toEqual(["con-it", "xong-b", "con-vua", "xong-a", "con-nhieu", "chua-init"]);
    expect(sortLibrary(rows, "updated")).toBe(rows);
  });

  it("đọc lựa chọn trong AppConfig; thiếu hay giá trị lạ thì về Mới cập nhật", () => {
    expect(librarySortOf("remainingDesc")).toBe("remainingDesc");
    expect(librarySortOf(undefined)).toBe("updated");
    expect(librarySortOf("lung-tung")).toBe("updated");
  });
});
