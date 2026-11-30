import type { z } from "zod";

import {
  GLOSSARY_KEYS,
  type agyStatusSchema,
  type aiFillResultSchema,
  type apiProviderSchema,
  type apiSettingsSchema,
  type appConfigSchema,
  type baseViewSchema,
  type castSchema,
  type genderSchema,
  type checkRuleSchema,
  type engineSchema,
  type chapterRowSchema,
  type chapterStatusSchema,
  type chapterViewSchema,
  type ApiStep,
  type exportOutcomeSchema,
  type deleteOutcomeSchema,
  type progressDriftSchema,
  type syncProgressResultSchema,
  type requeueUntrackedResultSchema,
  type retryRangeOutcomeSchema,
  type harnessSettingsSchema,
  type progressSchema,
  type recentSummarySchema,
  type vnEntrySchema,
  type vnHitViewSchema,
  type vnReplacementSchema,
  type vnSettingsSchema,
  type vnStatusSchema,
  type agyDataStatsSchema,
  type titleGroupSchema,
  type titleSurveySchema,
  type importOutcomeSchema,
  type sessionEventSchema,
  type stopReasonSchema,
  type storyConfigSchema,
  type storyDefaultsSchema,
  type storyGenreSchema,
  type storySnapshotSchema,
} from "@/lib/schema";

export { GLOSSARY_KEYS };
export type GlossaryKey = (typeof GLOSSARY_KEYS)[number];
export type ChapterStatus = z.infer<typeof chapterStatusSchema>;
export type StoryConfig = z.infer<typeof storyConfigSchema>;
export type Cast = z.infer<typeof castSchema>;
export type Gender = z.infer<typeof genderSchema>;
export type StoryGenre = z.infer<typeof storyGenreSchema>;
export type GenreSetting = StoryGenre["setting"];
export type GenreNames = StoryGenre["names"];
export type GenreTone = StoryGenre["tone"];
export type StoryPov = NonNullable<StoryGenre["pov"]>;
/** Lựa chọn trên form: "unset" = mặc định theo cảnh (không ghi field), "ta" = `ta` mọi cảnh. */
export type StorySpeechChoice = "unset" | "ta";
export type StoryDefaults = z.infer<typeof storyDefaultsSchema>;
export type CheckRule = z.infer<typeof checkRuleSchema>;
export type BaseView = z.infer<typeof baseViewSchema>;
export type BaseKind = BaseView["kind"];
export type BaseSource = BaseView["source"];

export const GENRE_SETTING_LABELS: Record<GenreSetting, { label: string; hint: string }> = {
  ancient: { label: "Cổ đại / tiên hiệp", hint: "ta/ngươi/hắn/nàng, thán từ A?/Hả?/Ừm, cấm vợ/chồng" },
  modern: { label: "Hiện đại", hint: "anh/cô/tôi theo quan hệ, từ đời thường, thán từ hiện đại" },
  mixed: { label: "Hỗn hợp / xuyên qua lại", hint: "Chọn xưng hô theo cảnh; không bắt lỗi xưng hô" },
};
export const GENRE_NAMES_LABELS: Record<GenreNames, { label: string; hint: string }> = {
  han: { label: "Hán-Việt", hint: "Kế Duyên, Bắc Kinh" },
  foreign: { label: "Gốc nước ngoài", hint: "Emily, New York, Naruto" },
  mixed: { label: "Hỗn hợp", hint: "Họ Hán → Hán-Việt, tên phiên âm → gốc" },
};
/** Giọng khác Trung tính: prompt được chèn thêm mục "Giọng văn: …" (không hiện ở tab Prompt), không đụng xưng hô. */
export const GENRE_TONE_LABELS: Record<GenreTone, { label: string; hint: string }> = {
  neutral: { label: "Trung tính", hint: "Mặc định: tiết chế, bám sát nguyên tác; prompt như trước" },
  romance: { label: "Ngôn tình (truyện nữ)", hint: "Giữ ngọt, hài, chớt nhả trong thoại; prompt được chèn thêm mục giọng ngôn tình" },
  witty: {
    label: "Hài hước, cợt nhả",
    hint: "Truyện nam giọng đùa, hậu cung nhật thường: giữ punchline, thán từ tự nhiên, bớt Hán-Việt sách vở; chèn thêm mục giọng",
  },
  punchy: { label: "Sảng văn, dồn dập", hint: "Chiến đấu, vô địch lưu, hệ thống: câu ngắn, khí thế, cảm thán đúng lúc; chèn thêm mục giọng" },
  lyrical: { label: "Cổ phong, trữ tình", hint: "Cổ ngôn, văn thanh: giữ hình ảnh, nhịp cân đối, cho phép Hán-Việt; chèn thêm mục giọng" },
  erotic: {
    label: "Sắc (sắc hiệp, sắc đô thị)",
    hint: "Truyện người lớn: cảnh thân mật dịch đúng độ trực diện của raw, từ vựng truyện sắc, không nói giảm; chèn thêm mục giọng",
  },
  youth: {
    label: "Thanh xuân, đời thường",
    hint: "Đô thị nhẹ nhàng, giải trí văn, học đường: thoại người trẻ tự nhiên, lời kể ấm, đoạn tả nhạc/cảm xúc giữ độ bay bổng; chèn thêm mục giọng",
  },
};
/** Tự xưng trong thoại của truyện hỗn hợp; chỉ hiện khi bối cảnh là Hỗn hợp. */
export const STORY_SPEECH_LABELS: Record<StorySpeechChoice, { label: string; hint: string }> = {
  unset: {
    label: "Theo cảnh (mặc định)",
    hint: "Cảnh hiện đại tự xưng tôi / em / tớ theo quan hệ, cảnh cổ đại xưng ta — hợp vô hạn lưu, xuyên qua lại",
  },
  ta: {
    label: "Ta ở mọi cảnh",
    hint: "Đô thị tu tiên: cảnh cổ / hiện đại lẫn trong một chương, model dễ để lọt tôi vào cảnh cổ — chốt ta mọi cảnh",
  },
};
/** Ngôi kể; "unset" = chưa chọn, prompt như trước (ngôi ba, người kể ngôi một xưng ta). */
export const STORY_POV_LABELS: Record<StoryPov | "unset", { label: string; hint: string }> = {
  unset: { label: "Chưa chọn (như cũ)", hint: "Lời kể ngôi ba; truyện kể ngôi một thì người kể xưng ta" },
  third: { label: "Ngôi ba", hint: "Người kể đứng ngoài truyện, lời kể gọi nhân vật bằng tên hoặc hắn / cô / nàng" },
  "first-ta": { label: "Ngôi một — người kể xưng ta", hint: "Nhân vật tự kể, lời kể xưng ta như giọng convert" },
  "first-toi": { label: "Ngôi một — người kể xưng tôi", hint: "Nhân vật chính tự kể, lời kể xưng tôi — chỉ truyện hiện đại" },
};
export type HarnessSettings = z.infer<typeof harnessSettingsSchema>;
export type ChapterRow = z.infer<typeof chapterRowSchema>;
export type StorySnapshot = z.infer<typeof storySnapshotSchema>;
export type ChapterView = z.infer<typeof chapterViewSchema>;
export type AgyStatus = z.infer<typeof agyStatusSchema>;
export type AppConfig = z.infer<typeof appConfigSchema>;
export type Engine = z.infer<typeof engineSchema>;
export type ApiProvider = z.infer<typeof apiProviderSchema>;
export type ApiSettings = z.infer<typeof apiSettingsSchema>;
export type Progress = z.infer<typeof progressSchema>;
export type StopReason = z.infer<typeof stopReasonSchema>;
export type SessionEvent = z.infer<typeof sessionEventSchema>;
export type AiFillResult = z.infer<typeof aiFillResultSchema>;
export type ExportOutcome = z.infer<typeof exportOutcomeSchema>;
export type RetryRangeOutcome = z.infer<typeof retryRangeOutcomeSchema>;
export type DeleteOutcome = z.infer<typeof deleteOutcomeSchema>;
export type ProgressDrift = z.infer<typeof progressDriftSchema>;
export type SyncProgressResult = z.infer<typeof syncProgressResultSchema>;
export type RequeueUntrackedResult = z.infer<typeof requeueUntrackedResultSchema>;
export type RecentSummary = z.infer<typeof recentSummarySchema>;
export type AgyDataStats = z.infer<typeof agyDataStatsSchema>;
export type TitleGroup = z.infer<typeof titleGroupSchema>;
export type TitleSurvey = z.infer<typeof titleSurveySchema>;
export type ImportOutcome = z.infer<typeof importOutcomeSchema>;

export const GLOSSARY_LABELS: Record<GlossaryKey, string> = {
  names: "Tên nhân vật",
  places: "Địa danh",
  items: "Đồ vật / vũ khí",
  creatures: "Sinh vật",
  skills: "Kỹ năng / công pháp",
  common: "Từ thông dụng",
  signature_phrases: "Cụm từ đặc trưng",
  addressing: "Xưng hô theo cặp",
};

export const ENGINE_LABELS: Record<Engine, string> = { agy: "Antigravity CLI (agy)", api: "API key" };
export const API_STEP_LABELS: Record<ApiStep, string> = {
  translate: "Dịch (kể cả dịch lại, bù đoạn)",
  review: "Soát vi phạm",
  glossary: "Trích glossary",
  fill: "AI điền hồ sơ",
};
export const API_PROVIDER_LABELS: Record<ApiProvider, string> = { gemini: "Gemini", openai: "OpenAI-compatible" };

/** Nhãn ngắn cho toolbar/log: "API · Gemini · gemini-3.7-flash" hoặc "agy". */
export function engineLabel(config: Pick<AppConfig, "engine" | "api"> | undefined): string {
  if (!config || config.engine !== "api") return "agy";
  const active = config.api[config.api.provider];
  const model = active.model.trim() || (config.api.provider === "gemini" ? "gemini-3.7-flash" : "gpt-5.6-sol");
  return `API · ${API_PROVIDER_LABELS[config.api.provider]} · ${model}`;
}

export const STATUS_LABELS: Record<ChapterStatus, string> = {
  queued: "Chờ dịch",
  translating: "Đang dịch",
  done: "Xong",
  error: "Lỗi",
  skipped: "Bỏ qua",
};

/** "02:45" theo giờ máy; khác ngày hôm nay thì kèm ngày: "02:45 ngày 07/10". */
export function clockLabel(ms: number, now: number = Date.now()): string {
  const at = new Date(ms);
  const pad = (value: number) => String(value).padStart(2, "0");
  const time = `${pad(at.getHours())}:${pad(at.getMinutes())}`;
  return at.toDateString() === new Date(now).toDateString() ? time : `${time} ngày ${pad(at.getDate())}/${pad(at.getMonth() + 1)}`;
}

/** Dừng không phải vì xong hay người dùng bấm Dừng — cần hiện lý do bền trên thẻ truyện / toolbar. */
export function isAbnormalStop(reason: StopReason): boolean {
  return reason.kind !== "finished" && reason.kind !== "user_cancelled";
}

/** Lý do dừng rút gọn cho thẻ truyện hẹp; đầy đủ ở `stopReasonLabel`. */
export function stopReasonBrief(reason: StopReason): string {
  switch (reason.kind) {
    case "finished":
      return "dịch xong";
    case "no_progress":
      return "không chốt được chương";
    case "agy_failed":
      return `agy lỗi (mã ${reason.code})`;
    case "api_failed":
      return "lỗi API";
    case "user_cancelled":
      return "đã dừng";
    case "max_sessions":
      return "đủ số phiên tối đa";
    case "quota_exhausted":
      return "hết quota agy";
    case "internal":
      return "lỗi đọc/ghi file";
  }
}

export function stopReasonLabel(reason: StopReason): string {
  switch (reason.kind) {
    case "finished":
      return "Hết hàng đợi — dịch xong.";
    case "no_progress":
      return "Phiên vừa rồi không chốt thêm chương nào — đã dừng để khỏi đốt quota. Xem log và trạng thái chương.";
    case "agy_failed":
      return `agy thoát lỗi (mã ${reason.code}) hai lần liên tiếp — kiểm tra đăng nhập, quota, mạng.`;
    case "api_failed":
      return `Gọi API lỗi — đã dừng, chương đang dịch trả về hàng đợi. ${reason.message}`;
    case "user_cancelled":
      return "Đã dừng theo yêu cầu.";
    case "max_sessions":
      return "Đã chạy đủ số phiên tối đa trong Cài đặt.";
    case "quota_exhausted":
      return `Hết quota agy — quota mở lại lúc ${clockLabel(reason.reset_at)}. Bật "Tự dịch tiếp khi quota agy reset" trong Cài đặt để app tự chạy lại.`;
    case "internal":
      return `Lỗi nội bộ: ${reason.message}`;
  }
}

export type VnHitView = z.infer<typeof vnHitViewSchema>;
export type VnSettings = z.infer<typeof vnSettingsSchema>;
export type VnEntry = z.infer<typeof vnEntrySchema>;
export type VnReplacement = z.infer<typeof vnReplacementSchema>;
export type VnStatus = z.infer<typeof vnStatusSchema>;
export const VN_GROUP_LABELS = { ten: "Tên gọi VN", cq: "Chủ quyền biển đảo", ls: "Chiến tranh, lịch sử", hd: "Địa danh hiện đại" } as const;
export const VN_LABEL_TEXT = { xucpham: "Xúc phạm", nhaycam: "Nhạy cảm", trungtinh: "Trung tính", khonglienquan: "Không liên quan" } as const;
