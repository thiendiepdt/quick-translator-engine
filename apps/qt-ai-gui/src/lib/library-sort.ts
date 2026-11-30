import type { RecentSummary } from "@/lib/types";

/** Thứ tự danh sách thư viện ở màn chọn truyện. */
export type LibrarySort = "updated" | "name" | "remainingDesc" | "remainingAsc";

export const LIBRARY_SORTS: { value: LibrarySort; label: string }[] = [
  { value: "updated", label: "Mới cập nhật" },
  { value: "name", label: "Tên A → Z" },
  { value: "remainingDesc", label: "Còn nhiều chương chưa dịch" },
  { value: "remainingAsc", label: "Còn ít chương chưa dịch" },
];

const COLLATOR = new Intl.Collator("vi", { numeric: true, sensitivity: "base" });

/** Giá trị `librarySort` trong AppConfig (Rust chỉ lưu chuỗi); thiếu hay lạ thì như cũ — Mới cập nhật. */
export function librarySortOf(value: unknown): LibrarySort {
  return LIBRARY_SORTS.find((sort) => sort.value === value)?.value ?? "updated";
}

/** Chương chưa dịch = tổng − đã dịch, đúng số trên thẻ (gồm cả chương lỗi / bỏ qua). `null` = chưa khởi tạo. */
export function remainingChapters(item: Pick<RecentSummary, "done" | "total">): number | null {
  return item.total === null ? null : Math.max(0, item.total - (item.done ?? 0));
}

const labelOf = (item: RecentSummary) => item.name?.trim() || item.root.replace(/[\\/]+$/, "").split(/[\\/]/).pop() || item.root;

/**
 * Xếp danh sách (bản sao). `rows` đến theo thứ tự "Mới cập nhật" (Rust: state.json sửa gần nhất lên đầu); các chế
 * độ khác bằng nhau thì giữ thứ tự đó. Truyện chưa khởi tạo luôn ở cuối. Hai chế độ "chưa dịch" chỉ xếp hạng truyện
 * còn dở; truyện đã dịch xong (còn 0) xuống sau — xếp tăng thẳng thì truyện xong chiếm hết đầu danh sách.
 */
export function sortLibrary(rows: RecentSummary[], sort: LibrarySort): RecentSummary[] {
  if (sort === "updated") return rows;
  const rank = (item: RecentSummary) => {
    const left = remainingChapters(item);
    return left === null ? 2 : left === 0 && sort !== "name" ? 1 : 0;
  };
  return [...rows].sort((a, b) => {
    const byRank = rank(a) - rank(b);
    if (byRank !== 0) return byRank;
    if (sort === "name") return COLLATOR.compare(labelOf(a), labelOf(b));
    const diff = (remainingChapters(a) ?? 0) - (remainingChapters(b) ?? 0);
    return sort === "remainingDesc" ? -diff : diff;
  });
}
