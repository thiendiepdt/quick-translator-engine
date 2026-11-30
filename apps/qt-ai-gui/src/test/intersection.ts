import { act } from "@testing-library/react";
import { vi } from "vitest";

/**
 * IntersectionObserver giả cho test danh sách tự nạp thêm (jsdom không có). `reach()` báo mọi observer còn sống là
 * phần tử đã vào vùng — như người dùng cuộn tới gần cuối. Gọi `restore()` (hoặc `vi.unstubAllGlobals`) sau test.
 */
export function stubIntersectionObserver() {
  const observers: { callback: IntersectionObserverCallback; disconnected: boolean }[] = [];
  vi.stubGlobal(
    "IntersectionObserver",
    class {
      entry: { callback: IntersectionObserverCallback; disconnected: boolean };
      constructor(callback: IntersectionObserverCallback) {
        this.entry = { callback, disconnected: false };
        observers.push(this.entry);
      }
      observe() {}
      disconnect() {
        this.entry.disconnected = true;
      }
    },
  );
  const live = () => observers.filter((observer) => !observer.disconnected);
  return {
    live,
    reach: () =>
      act(() => {
        live().forEach((observer) => observer.callback([{ isIntersecting: true } as IntersectionObserverEntry], {} as IntersectionObserver));
      }),
    restore: () => vi.unstubAllGlobals(),
  };
}
