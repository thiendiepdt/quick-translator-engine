import { useEffect, useEffectEvent, useRef, type RefObject } from "react";

interface Options {
  /** Còn dòng chưa vẽ. */
  hasMore: boolean;
  /** Số dòng đang vẽ: đổi sau mỗi khúc thì dựng lại observer. */
  count: number;
  onMore: () => void;
  /** Khung cuộn chứa danh sách; `null` = cửa sổ. */
  root: RefObject<Element | null>;
  /** Danh sách đang hiện (hộp thoại đang mở): phần tử chỉ có trong DOM khi hiện. */
  active?: boolean;
}

/**
 * Danh sách dài vẽ theo khúc: gắn ref trả về vào phần tử cuối danh sách (chỗ nút "Xem thêm"). Cuộn tới khi còn
 * khoảng 1,5 khung cuộn là tới nó thì gọi `onMore`. Observer dựng lại sau mỗi khúc: khúc vừa nạp chưa đẩy phần tử
 * ra khỏi vùng đó thì lần observe mới báo ngay, nạp tiếp tới khi đầy khung. Không có IntersectionObserver (jsdom)
 * thì thôi — nút "Xem thêm" vẫn bấm được.
 */
export function useAutoLoadMore<T extends Element>({ hasMore, count, onMore, root, active = true }: Options) {
  const target = useRef<T>(null);
  const more = useEffectEvent(onMore);
  useEffect(() => {
    const element = target.current;
    if (!active || !hasMore || !element || typeof IntersectionObserver === "undefined") return;
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) more();
      },
      { root: root.current, rootMargin: "0px 0px 150% 0px" },
    );
    observer.observe(element);
    return () => observer.disconnect();
  }, [active, hasMore, count, root]);
  return target;
}
