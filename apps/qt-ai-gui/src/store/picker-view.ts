import type { RecentSummary } from "@/lib/types";

/**
 * Màn chọn truyện bị gỡ khi mở một truyện. Giữ lại ô tìm, bộ lọc, số dòng thư viện đã nạp, vị trí cuộn và danh sách
 * thư viện lần trước để quay lại thì đứng đúng chỗ cũ (danh sách vẽ ngay từ bản nhớ, bản mới quét về thì thay).
 */
export interface PickerView {
  libraryRoot: string;
  library: RecentSummary[];
  query: string;
  onlyIssues: boolean;
  onlyInApp: boolean;
  limit: number;
  scrollTop: number;
}

let saved: PickerView | null = null;

/** Trạng thái đã lưu của thư viện `libraryRoot` (đổi thư viện thì bỏ). */
export function savedPickerView(libraryRoot: string | null | undefined): PickerView | null {
  return saved && libraryRoot && saved.libraryRoot === libraryRoot ? saved : null;
}

export function savePickerView(view: PickerView): void {
  saved = view;
}

/** Cho test. */
export function resetPickerView(): void {
  saved = null;
}
