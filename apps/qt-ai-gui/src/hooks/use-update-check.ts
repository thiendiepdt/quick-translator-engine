import { useEffect } from "react";

/** Phần của Update (plugin-updater) mà luồng cập nhật cần — thu hẹp để test giả được. */
export interface UpdateHandle {
  version: string;
  /** Bản đang chạy. */
  currentVersion: string;
  /**
   * Release notes (thân GitHub release = bullet của bản đó trong CHANGELOG.md), qua `notes` trong latest.json. Có bản
   * bắt buộc thì kèm dòng ẩn `<!-- min-version: x.y.z -->` (+ `<!-- min-reason: … -->`), xem scripts/changelog.mjs.
   */
  body?: string;
  downloadAndInstall: () => Promise<void>;
}

type DialogKind = "info" | "warning" | "error";

export interface UpdateCheckDeps {
  check: () => Promise<UpdateHandle | null>;
  ask: (text: string, options: { title: string; kind: DialogKind; okLabel?: string; cancelLabel?: string }) => Promise<boolean>;
  message: (text: string, options: { title: string; kind?: DialogKind; okLabel?: string }) => Promise<unknown>;
  relaunch: () => Promise<void>;
  exit: (code: number) => Promise<void>;
  warn: (...args: unknown[]) => void;
}

export type UpdateCheckResult = "none" | "declined" | "installed" | "failed" | "exited";

export const UPDATE_TITLE = "Cập nhật VNCVT AI Translator";

const MAX_NOTES = 12;
const MAX_NOTE_CHARS = 160;
/** Hộp thoại native không cuộn: giữ cả phần ghi chú trong khoảng này để nút bấm không bị đẩy ra ngoài màn hình. */
const MAX_NOTES_CHARS = 1200;

function clip(note: string): string {
  return note.length > MAX_NOTE_CHARS ? `${note.slice(0, MAX_NOTE_CHARS - 1).trimEnd()}…` : note;
}

/**
 * Câu hỏi cập nhật cho hộp thoại native (chỉ chữ thuần): bullet "- " của release notes thành "• ", bỏ ** và `,
 * mỗi dòng tối đa ~160 ký tự, tối đa 12 dòng và ~1200 ký tự; bị cắt thì thêm dòng "…".
 * Không có bullet nào (bản cũ không ghi chú) thì giữ câu hỏi ngắn.
 */
/** Danh sách "Có gì mới" từ bullet của release notes, gọn cho hộp thoại native; không có bullet thì null. */
function notesBlock(body?: string): string | null {
  const notes = (body ?? "")
    .split(/\r?\n/)
    .map((line) => /^\s*[-*] (.+)$/.exec(line)?.[1] ?? "")
    .map((note) => note.replace(/\*\*|`/g, "").trim())
    .filter(Boolean);
  if (notes.length === 0) return null;
  const shown: string[] = [];
  let used = 0;
  for (const note of notes.slice(0, MAX_NOTES)) {
    const line = `• ${clip(note)}`;
    const cost = line.length + (shown.length > 0 ? 1 : 0);
    if (used + cost > MAX_NOTES_CHARS - 2) break; // chừa chỗ cho "\n…"
    shown.push(line);
    used += cost;
  }
  if (shown.length < notes.length) shown.push("…");
  return `Có gì mới:\n${shown.join("\n")}`;
}

export function updatePrompt(version: string, body?: string): string {
  const notes = notesBlock(body);
  if (!notes) return `Phiên bản mới ${version} đã có! Bạn có muốn cập nhật ngay không?`;
  return `Phiên bản mới ${version} đã có!\n\n${notes}\n\nBạn có muốn cập nhật ngay không?`;
}

/** So hai phiên bản x.y.z theo số (bỏ hậu tố -beta…): âm khi a < b. */
export function compareVersions(a: string, b: string): number {
  const parts = (v: string) => v.split(/[-+]/)[0].split(".").map((n) => Number(n) || 0);
  const [pa, pb] = [parts(a), parts(b)];
  for (let i = 0; i < 3; i++) {
    if ((pa[i] ?? 0) !== (pb[i] ?? 0)) return (pa[i] ?? 0) - (pb[i] ?? 0);
  }
  return 0;
}

/**
 * Bản đang chạy thấp hơn mốc bắt buộc ghi trong release notes (`<!-- min-version: x.y.z -->`) thì phải cập nhật,
 * không cho bấm Không. Không có mốc (mặc định) hoặc đã đạt mốc thì null.
 */
export function forcedUpdate(body: string | undefined, currentVersion: string): { minVersion: string; reason: string | null } | null {
  const min = /<!--\s*min-version:\s*(\d+\.\d+\.\d+)\s*-->/.exec(body ?? "")?.[1];
  if (!min || compareVersions(currentVersion, min) >= 0) return null;
  const reason = /<!--\s*min-reason:\s*([\s\S]*?)\s*-->/.exec(body ?? "")?.[1]?.trim() || null;
  return { minVersion: min, reason };
}

export function forcedPrompt(update: Pick<UpdateHandle, "version" | "currentVersion" | "body">, reason: string | null): string {
  const why = reason ? `\n\nLý do: ${reason}` : "";
  const notes = notesBlock(update.body);
  return (
    `Phiên bản ${update.version} là bản cập nhật bắt buộc — bản ${update.currentVersion} đang dùng không dùng tiếp được.${why}` +
    `${notes ? `\n\n${notes}` : ""}\n\nApp sẽ tải, cài rồi tự khởi động lại.`
  );
}

/** Bản bắt buộc: không có nút Không; cài lỗi thì Thử lại hoặc Thoát app — không cho dùng tiếp bản cũ. */
async function forceInstall(deps: UpdateCheckDeps, update: UpdateHandle, reason: string | null): Promise<UpdateCheckResult> {
  await deps.message(forcedPrompt(update, reason), { title: UPDATE_TITLE, kind: "warning", okLabel: "Cập nhật ngay" });
  for (;;) {
    try {
      await update.downloadAndInstall();
      break;
    } catch (error) {
      deps.warn("Cài bản cập nhật bắt buộc thất bại:", error);
      const detail = error instanceof Error ? error.message : String(error);
      const retry = await deps.ask(
        `Chưa cài được bản ${update.version} (${detail}).\n\nĐây là bản cập nhật bắt buộc: thử lại, hoặc thoát app rồi mở lại sau.`,
        { title: UPDATE_TITLE, kind: "error", okLabel: "Thử lại", cancelLabel: "Thoát app" },
      );
      if (!retry) {
        await deps.exit(0);
        return "exited";
      }
    }
  }
  await deps.message("Cập nhật hoàn tất. Ứng dụng sẽ khởi động lại.", { title: "Cập nhật thành công" });
  await deps.relaunch();
  return "installed";
}

/**
 * Luồng cập nhật y hệt novelkit: dò → hỏi hộp thoại native → tải & cài → báo → khởi động lại.
 * Lỗi ở bất kỳ bước nào (offline, endpoint chưa có release, chữ ký sai) chỉ warn, không chặn app.
 * Bản đang chạy dưới mốc bắt buộc (`forcedUpdate`) thì không hỏi Có/Không mà cài luôn.
 */
export async function runUpdateCheck(deps: UpdateCheckDeps): Promise<UpdateCheckResult> {
  try {
    const update = await deps.check();
    if (!update) return "none";
    const forced = forcedUpdate(update.body, update.currentVersion);
    if (forced) return await forceInstall(deps, update, forced.reason);
    const yes = await deps.ask(updatePrompt(update.version, update.body), { title: UPDATE_TITLE, kind: "info" });
    if (!yes) return "declined";
    await update.downloadAndInstall();
    await deps.message("Cập nhật hoàn tất. Ứng dụng sẽ khởi động lại.", { title: "Cập nhật thành công" });
    await deps.relaunch();
    return "installed";
  } catch (error) {
    deps.warn("Kiểm tra cập nhật thất bại:", error);
    return "failed";
  }
}

/** Deps thật, import động để vitest/jsdom không kéo `@tauri-apps/*` khi hook bị tắt. */
async function tauriDeps(): Promise<UpdateCheckDeps> {
  const [{ check }, { ask, message }, { relaunch, exit }] = await Promise.all([
    import("@tauri-apps/plugin-updater"),
    import("@tauri-apps/plugin-dialog"),
    import("@tauri-apps/plugin-process"),
  ]);
  return { check, ask, message, relaunch, exit, warn: console.warn };
}

/** Dò bản mới một lần khi app mở. Tắt ở dev server: không có bản cài nào để cập nhật. */
export function useUpdateCheck(enabled: boolean = !import.meta.env.DEV): void {
  useEffect(() => {
    if (!enabled) return;
    void tauriDeps().then(runUpdateCheck);
  }, [enabled]);
}
