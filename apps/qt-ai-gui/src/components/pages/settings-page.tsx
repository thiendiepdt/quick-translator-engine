import { zodResolver } from "@hookform/resolvers/zod";
import { BookA, FileText, FolderSearch, ListChecks, LoaderCircle, Trash2, TriangleAlert } from "lucide-react";
import { useEffect, useRef, useState, type ComponentProps, type ReactNode } from "react";
import { useForm, useWatch, type FieldPath, type FieldPathValue, type UseFormReturn } from "react-hook-form";
import { toast } from "sonner";
import { z } from "zod";

import { BaseGlossaryDialog } from "@/components/base-glossary-dialog";
import { BasePromptDialog } from "@/components/base-prompt-dialog";
import { BaseRulesDialog } from "@/components/base-rules-dialog";
import { Choice } from "@/components/choice";
import { EffortTable } from "@/components/effort-table";
import { EXTENSIONS_CARD_ID, ExtensionManager } from "@/components/ext-manager";
import { PalettePicker } from "@/components/palette-picker";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { IdiomSettingsEditor } from "@/components/idiom-settings-editor";
import { PADDING_CARD_ID, PaddingSettingsEditor } from "@/components/padding-settings-editor";
import { SettingsNav } from "@/components/settings-nav";
import { VnSettingsEditor } from "@/components/vn-settings-editor";
import { ChangelogList } from "@/components/whats-new";
import { useReadingWidth } from "@/hooks/use-reading-width";
import { useThemeActions } from "@/hooks/use-theme";
import {
  agyDataClean,
  agyDataStats,
  agyStatus,
  appConfigSet,
  pickAgyFile,
  pickFolder,
  saveSettings,
  storySnapshot,
} from "@/lib/api";
import { useAppVersion } from "@/lib/app-version";
import { apiSettingsFromForm, engineFormFromConfig, engineFormSchema } from "@/lib/engine-form";
import { activeModel, MODEL_SETTING_ID, QUICK_MODELS, weakModelWarning } from "@/lib/models";
import { READING_WIDTH_LABELS, READING_WIDTHS } from "@/lib/reading";
import { DEFAULT_API_MODELS, GEMINI_EFFORTS, OPENAI_EFFORTS } from "@/lib/schema";
import type { SettingsSection } from "@/lib/settings-nav";
import { THEME_MODE_LABELS, THEME_MODES } from "@/lib/theme";
import {
  API_PROVIDER_LABELS,
  ENGINE_LABELS,
  type AgyDataStats,
  type AgyStatus,
  type ApiProvider,
  type BaseKind,
  type Engine,
} from "@/lib/types";
import { cn } from "@/lib/utils";
import { selectCurrentRunning, useStoryStore } from "@/store/story";

const settingsFormSchema = engineFormSchema.extend({
  agyPath: z.string(),
  model: z.string(),
  maxSessions: z.number().int().min(1).max(1000),
  maxParallel: z.number().int().min(1).max(20),
  resumeOnQuota: z.boolean(),
  useMcp: z.boolean(),
  chaptersPerSession: z.number().int().min(1).max(100),
  maxReviewRounds: z.number().int().min(0).max(10),
  minLengthRatio: z.number().min(0.1).max(3),
});
type SettingsForm = z.infer<typeof settingsFormSchema>;
const NUMERIC = new Set<keyof SettingsForm>([
  "maxSessions",
  "maxParallel",
  "chaptersPerSession",
  "maxReviewRounds",
  "minLengthRatio",
]);

/** Ô "Bấm X thì thu xuống khay hệ thống" — lưu ngay vào cấu hình app (không qua nút Lưu của trang). */
function CloseToTrayToggle() {
  const config = useStoryStore((s) => s.config);
  const setConfig = useStoryStore((s) => s.setConfig);
  if (!config) return null;

  async function toggle(on: boolean) {
    if (!config) return;
    try {
      setConfig(await appConfigSet({ ...config, closeToTray: on }));
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Không lưu được cấu hình");
    }
  }

  return (
    <div className="flex flex-col gap-1.5">
      <label className="flex items-center gap-2 text-sm font-medium">
        <input type="checkbox" checked={config.closeToTray} onChange={(e) => void toggle(e.target.checked)} />
        Bấm X thì thu xuống khay hệ thống
      </label>
      <p className="text-xs text-muted-foreground">
        Bật: bấm X chỉ ẩn cửa sổ xuống khay (góc phải thanh tác vụ), truyện đang dịch vẫn chạy tiếp; bấm icon ở khay để
        mở lại, chuột phải → Thoát để tắt hẳn. Tắt: bấm X là tắt hẳn app (đang dịch thì hỏi trước). Mặc định tắt.
      </p>
    </div>
  );
}

function Card({ id, title, description, children }: { id?: string; title: string; description: string; children: ReactNode }) {
  return (
    <section id={id} className="scroll-mt-4 rounded-lg border bg-card p-5">
      <h2 className="text-base font-semibold">{title}</h2>
      <p className="mb-4 text-sm text-muted-foreground">{description}</p>
      <div className="flex flex-col gap-4">{children}</div>
    </section>
  );
}

const ENGINES: readonly Engine[] = ["agy", "api"];
const API_PROVIDERS: readonly ApiProvider[] = ["gemini", "openai"];

const FORM_ID = "settings-form";

/** Mã khối cho cột mục lục; Chương ngắn và Extension giữ mã cũ vì trang khác nhảy tới bằng mã đó. */
const SECTION_IDS = {
  appearance: "settings-appearance",
  library: "settings-library",
  base: "settings-base",
  vn: "settings-vn",
  idioms: "settings-idioms",
  agyData: "settings-agy-data",
  engine: "settings-engine",
  app: "settings-app",
  story: "settings-story",
  changelog: "settings-changelog",
} as const;

/** Thứ tự đúng như các khối trên trang. */
const SETTINGS_SECTIONS: readonly SettingsSection[] = [
  { id: SECTION_IDS.appearance, label: "Giao diện" },
  { id: SECTION_IDS.library, label: "Thư viện" },
  { id: SECTION_IDS.base, label: "Mặc định" },
  { id: SECTION_IDS.vn, label: "Nhạy cảm VN" },
  { id: PADDING_CARD_ID, label: "Chương ngắn" },
  { id: SECTION_IDS.idioms, label: "Thành ngữ" },
  { id: EXTENSIONS_CARD_ID, label: "Extension" },
  { id: SECTION_IDS.agyData, label: "Hội thoại agy" },
  { id: SECTION_IDS.engine, label: "Động cơ dịch" },
  { id: SECTION_IDS.app, label: "App" },
  { id: SECTION_IDS.story, label: "Truyện này" },
  { id: SECTION_IDS.changelog, label: "Có gì mới" },
];

/**
 * Footer cố định dưới khung cuộn (ngoài form, nút Lưu nối vào form qua thuộc tính form=): người dùng
 * sửa ô nào cũng thấy nút Lưu ngay trước mắt thay vì phải cuộn xuống cuối trang. Chưa sửa gì thì nút mờ.
 */
function SaveBar({ dirty, running, saving, onReset }: { dirty: boolean; running: boolean; saving: boolean; onReset: () => void }) {
  const status = !dirty
    ? "Giao diện và Thư viện tự lưu; ba mục dưới sửa xong bấm Lưu."
    : running
      ? "Có thay đổi chưa lưu. Dừng dịch rồi mới lưu được."
      : "Có thay đổi chưa lưu.";
  return (
    <footer data-testid="save-bar" className="shrink-0 border-t bg-background px-8 py-3">
      <div className="mx-auto flex max-w-3xl items-center justify-between gap-3">
        <p className={cn("text-sm", dirty ? "font-medium text-foreground" : "text-muted-foreground")}>{status}</p>
        <div className="flex shrink-0 gap-2">
          <Button type="button" variant="ghost" size="sm" onClick={onReset} disabled={!dirty || saving}>
            Hoàn tác
          </Button>
          <Button type="submit" form={FORM_ID} size="sm" disabled={!dirty || running || saving}>
            Lưu App + Truyện này
          </Button>
        </div>
      </div>
    </footer>
  );
}

/** Dưới ô Model mặc định: chip chọn nhanh, model agy đang dùng khi để trống, cảnh báo model mức Low / Medium. */
function ModelHelp({ form, agy }: { form: UseFormReturn<SettingsForm>; agy: AgyStatus | undefined }) {
  // Form nạp giá trị bằng reset() trong effect: lần vẽ đầu ô chưa có giá trị.
  const value: unknown = useWatch({ control: form.control, name: "model" });
  const chosen = typeof value === "string" ? value.trim() : "";
  const onPick = (id: string) => form.setValue("model", id, { shouldDirty: true });
  const warning = weakModelWarning(activeModel(chosen, agy));
  return (
    <div className="flex flex-col gap-1.5">
      <div role="group" aria-label="Chọn nhanh model" className="flex flex-wrap items-center gap-1.5">
        <span className="text-xs text-muted-foreground">Chọn nhanh:</span>
        {QUICK_MODELS.map((id) => (
          <button
            key={id}
            type="button"
            aria-pressed={chosen === id}
            onClick={() => onPick(id)}
            className={cn(
              "rounded-full border px-2 py-0.5 font-mono text-xs transition-colors hover:border-primary hover:bg-primary/10 hover:text-primary",
              chosen === id ? "border-primary bg-primary/10 text-primary" : "bg-muted/50 text-foreground",
            )}
          >
            {id}
          </button>
        ))}
      </div>
      {!chosen && (
        <p className="text-xs text-muted-foreground">
          {agy?.defaultModel
            ? `Đang để trống: agy dùng ${agy.defaultModel.label} (model mặc định trong cài đặt của agy).`
            : "Đang để trống: agy tự chọn model (không đọc được model mặc định trong cài đặt của agy)."}
        </p>
      )}
      {warning && (
        <p role="alert" className="flex items-start gap-1.5 text-xs text-status-warning">
          <TriangleAlert className="mt-0.5 size-3.5 shrink-0" /> {warning}
        </p>
      )}
    </div>
  );
}

/**
 * Card "Động cơ dịch": chọn agy hay API key; API thì key/model/base URL theo provider đang chọn
 * (provider kia vẫn giữ giá trị trong form, đổi qua lại không mất key).
 */
function EngineCard({ form, running }: { form: UseFormReturn<SettingsForm>; running: boolean }) {
  const engine = form.watch("engine");
  const provider = form.watch("apiProvider");
  const geminiEffort = form.watch("geminiEffort");
  const openaiEffort = form.watch("openaiEffort");
  const set = <K extends FieldPath<SettingsForm>>(name: K, value: FieldPathValue<SettingsForm, K>) =>
    form.setValue(name, value, { shouldDirty: true });
  const text = (
    name: "geminiApiKey" | "geminiModel" | "geminiBaseUrl" | "openaiApiKey" | "openaiModel" | "openaiBaseUrl",
    label: string,
    hint: string,
    props: ComponentProps<"input"> = {},
  ) => (
    <div className="flex flex-col gap-1.5">
      <Label htmlFor={name}>{label}</Label>
      <Input id={name} autoComplete="off" spellCheck={false} className="font-mono text-xs" {...props} {...form.register(name)} />
      <p className="text-xs text-muted-foreground">{hint}</p>
    </div>
  );
  return (
    <Card
      id={SECTION_IDS.engine}
      title="Động cơ dịch"
      description="agy dùng quota Antigravity qua agent; API key gọi thẳng model bằng key của bạn, không cần cài agy."
    >
      <Choice label="Động cơ dịch" value={engine} options={ENGINES} labels={ENGINE_LABELS} onChange={(v) => set("engine", v)} disabled={running} />
      {engine === "api" && (
        <div className="flex flex-col gap-4 rounded-md border bg-muted/25 p-4">
          <div className="flex flex-col gap-1.5">
            <Label>Nhà cung cấp</Label>
            <Choice
              label="Nhà cung cấp API"
              value={provider}
              options={API_PROVIDERS}
              labels={API_PROVIDER_LABELS}
              onChange={(v) => set("apiProvider", v)}
              disabled={running}
            />
          </div>
          {provider === "gemini" ? (
            <>
              {text("geminiApiKey", "API key Google AI", "Chỉ lưu trong config.json của app trên máy này.", { type: "password" })}
              {text("geminiModel", "Model", `Trống = ${DEFAULT_API_MODELS.gemini}.`, { placeholder: DEFAULT_API_MODELS.gemini })}
              {text("geminiBaseUrl", "Base URL", "Trống = endpoint chính thức của Google; điền khi dùng relay Gemini.", {
                placeholder: "https://generativelanguage.googleapis.com",
              })}
              <EffortTable
                idPrefix="gemini"
                values={geminiEffort}
                options={GEMINI_EFFORTS}
                hint="Gemini 3.x: thinkingLevel; 2.5: minimal = tắt, mức khác = tự động. Mặc định model = không gửi tham số."
                disabled={running}
                onChange={(step, v) => set(`geminiEffort.${step}`, v as (typeof GEMINI_EFFORTS)[number])}
              />
            </>
          ) : (
            <>
              {text("openaiApiKey", "API key", "Key OpenAI hoặc key của hub tương thích.", { type: "password" })}
              {text("openaiModel", "Model", `Trống = ${DEFAULT_API_MODELS.openai}; dùng hub thì gõ model của hub (vd gemini-3.7-flash).`, {
                placeholder: DEFAULT_API_MODELS.openai,
              })}
              {text("openaiBaseUrl", "Base URL", "Trống = https://api.openai.com/v1; hub riêng thì điền tới hết /v1.", {
                placeholder: "https://api.openai.com/v1",
              })}
              <EffortTable
                idPrefix="openai"
                values={openaiEffort}
                options={OPENAI_EFFORTS}
                hint="Gửi reasoning_effort cho từng bước. Mặc định model = không gửi tham số; hub lạ không nhận thì chọn mục này."
                disabled={running}
                onChange={(step, v) => set(`openaiEffort.${step}`, v as (typeof OPENAI_EFFORTS)[number])}
              />
            </>
          )}
        </div>
      )}
    </Card>
  );
}

const SIZE_FORMAT = new Intl.NumberFormat("vi-VN", { maximumFractionDigits: 1 });
function formatSize(bytes: number): string {
  const mb = bytes / (1024 * 1024);
  return mb >= 1024 ? `${SIZE_FORMAT.format(mb / 1024)} GB` : `${SIZE_FORMAT.format(mb)} MB`;
}

/**
 * Card "Hội thoại agy": mỗi lượt `agy -p` để lại một hội thoại vài MB trong thư mục dữ liệu của agy và agy
 * không tự xoá. Phiên dịch tự dọn hội thoại của truyện nó sau mỗi lượt; card này cho thấy còn tồn bao nhiêu
 * và dọn phần tồn từ trước. Đo mất vài giây khi có vài trăm hội thoại nên chạy sau khi trang đã hiện.
 */
function AgyDataCard() {
  const [stats, setStats] = useState<AgyDataStats | undefined>();
  const [failed, setFailed] = useState(false);
  const [cleaning, setCleaning] = useState(false);

  useEffect(() => {
    let cancelled = false;
    agyDataStats()
      .then((next) => {
        if (!cancelled) setStats(next);
      })
      .catch(() => {
        if (!cancelled) setFailed(true);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  async function clean() {
    setCleaning(true);
    try {
      const result = await agyDataClean();
      setStats(result.stats);
      const kept = result.kept > 0 ? `; giữ lại ${result.kept} hội thoại của truyện đang dịch hoặc vừa ghi xong` : "";
      if (result.removed > 0) {
        toast.success(`Đã xoá ${result.removed} hội thoại agy, lấy lại ${formatSize(result.freedBytes)}${kept}`);
      } else {
        toast.message(`Chưa xoá được hội thoại nào${kept}`);
      }
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Không dọn được hội thoại agy");
    } finally {
      setCleaning(false);
    }
  }

  return (
    <Card
      id={SECTION_IDS.agyData}
      title="Hội thoại agy"
      description="Mỗi lượt dịch bằng agy để lại một hội thoại vài MB trong thư mục dữ liệu của agy. App tự xoá hội thoại của truyện sau mỗi lượt; nút dưới dọn phần tồn từ trước."
    >
      {failed ? (
        <p className="text-sm text-destructive">Không đo được thư mục dữ liệu của agy.</p>
      ) : !stats ? (
        <p role="status" className="flex items-center gap-2 text-sm text-muted-foreground">
          <LoaderCircle className="size-4 animate-spin" /> Đang đo hội thoại agy…
        </p>
      ) : stats.dataDir === null ? (
        <p className="text-sm text-muted-foreground">Máy này chưa có dữ liệu agy CLI.</p>
      ) : (
        <>
          <div className="flex items-center gap-3">
            <div className="min-w-0 flex-1">
              <p className="text-sm">
                Do app sinh ra: <span className="font-medium tabular-nums">{stats.appCount}</span> hội thoại ·{" "}
                <span className="font-medium tabular-nums">{formatSize(stats.appBytes)}</span>
              </p>
              <p className="truncate font-mono text-xs text-muted-foreground" title={stats.dataDir}>
                {stats.dataDir}
              </p>
            </div>
            <Button
              type="button"
              variant="outline"
              size="sm"
              disabled={cleaning || stats.appCount === 0}
              onClick={() => void clean()}
            >
              {cleaning ? <LoaderCircle className="animate-spin" /> : <Trash2 />} Dọn hội thoại của app
            </Button>
          </div>
          <p className="text-xs text-muted-foreground">
            Hội thoại bạn tự chat bằng agy ({stats.otherCount} · {formatSize(stats.otherBytes)}) không bao giờ bị xoá.
            Hội thoại của truyện đang dịch và hội thoại ghi trong 10 phút gần đây được giữ lại.
          </p>
        </>
      )}
    </Card>
  );
}

/** Card "Có gì mới": ghi chú phát hành (CHANGELOG.md nhúng lúc build) tới bản đang chạy. */
function ChangelogCard() {
  const version = useAppVersion();
  return (
    <Card
      id={SECTION_IDS.changelog}
      title="Có gì mới"
      description={version ? `Đang dùng bản ${version}. Ghi chú các bản đã phát hành, mới nhất trước.` : "Đang đọc phiên bản…"}
    >
      {version && <ChangelogList currentVersion={version} />}
    </Card>
  );
}

export function SettingsPage() {
  const root = useStoryStore((s) => s.root);
  const config = useStoryStore((s) => s.config);
  const settings = useStoryStore((s) => s.snapshot?.settings);
  const agy = useStoryStore((s) => s.agy);
  const running = useStoryStore(selectCurrentRunning);
  const setConfig = useStoryStore((s) => s.setConfig);
  const setAgy = useStoryStore((s) => s.setAgy);
  const setSnapshot = useStoryStore((s) => s.setSnapshot);
  const theme = useThemeActions();
  const reading = useReadingWidth();
  const form = useForm<SettingsForm>({ resolver: zodResolver(settingsFormSchema) });
  const [baseDialog, setBaseDialog] = useState<BaseKind | undefined>();
  const scrollRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (config && settings) {
      form.reset({
        ...engineFormFromConfig(config),
        agyPath: config.agyPath ?? "",
        model: config.model ?? "",
        maxSessions: config.maxSessions,
        maxParallel: config.maxParallel,
        resumeOnQuota: config.resumeOnQuota,
        useMcp: config.useMcp,
        chaptersPerSession: settings.chaptersPerSession,
        maxReviewRounds: settings.maxReviewRounds,
        minLengthRatio: settings.minLengthRatio,
      });
    }
  }, [config, settings, form]);

  /** Lưu App + Truyện này; `true` khi lưu xong. */
  async function save(values: SettingsForm): Promise<boolean> {
    if (!config || !root) return false;
    try {
      const next = await appConfigSet({
        ...config,
        engine: values.engine,
        api: apiSettingsFromForm(values),
        agyPath: values.agyPath.trim() || null,
        model: values.model.trim() || null,
        maxSessions: values.maxSessions,
        maxParallel: values.maxParallel,
        resumeOnQuota: values.resumeOnQuota,
        useMcp: values.useMcp,
      });
      setConfig(next);
      if (next.engine === "agy") setAgy(await agyStatus(next.agyPath ?? undefined));
      await saveSettings(root, {
        chaptersPerSession: values.chaptersPerSession,
        maxReviewRounds: values.maxReviewRounds,
        minLengthRatio: values.minLengthRatio,
      });
      setSnapshot(await storySnapshot(root));
      toast.success("Đã lưu cài đặt");
      return true;
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Không lưu được cài đặt");
      return false;
    }
  }

  const submit = form.handleSubmit(async (values) => {
    await save(values);
  });

  // Còn thay đổi chưa lưu thì rời trang phải hỏi (store giữ lệnh rời trang, hộp dưới trả lời).
  const dirty = form.formState.isDirty;
  const setSettingsDirty = useStoryStore((s) => s.setSettingsDirty);
  const pendingLeave = useStoryStore((s) => s.pendingLeave);
  const resolveLeave = useStoryStore((s) => s.resolveLeave);
  useEffect(() => {
    setSettingsDirty(dirty);
  }, [dirty, setSettingsDirty]);
  useEffect(() => () => setSettingsDirty(false), [setSettingsDirty]);

  async function saveAndLeave() {
    let ok = false;
    await form.handleSubmit(async (values) => {
      ok = await save(values);
    })();
    resolveLeave(ok);
  }

  function discardAndLeave() {
    form.reset();
    resolveLeave(true);
  }

  async function pickAgy() {
    const path = await pickAgyFile();
    if (path) form.setValue("agyPath", path, { shouldDirty: true });
  }

  /** Thư viện lưu ngay (không qua form) như theme, để picker thấy tức thì. */
  async function setLibrary(next: string | null) {
    if (!config) return;
    try {
      setConfig(await appConfigSet({ ...config, libraryRoot: next }));
      toast.success(next ? "Đã đổi thư viện" : "Đã bỏ thư viện");
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Không lưu được cấu hình");
    }
  }

  const field = (name: keyof SettingsForm, label: string, hint: string, props: ComponentProps<"input"> = {}) => (
    <div className="flex flex-col gap-1.5">
      <Label htmlFor={name}>{label}</Label>
      <Input
        id={name}
        {...props}
        {...form.register(name, { valueAsNumber: NUMERIC.has(name) })}
        aria-invalid={Boolean(form.formState.errors[name])}
      />
      <p className={cn("text-xs", form.formState.errors[name] ? "text-destructive" : "text-muted-foreground")}>
        {form.formState.errors[name]?.message ?? hint}
      </p>
    </div>
  );

  return (
    <div className="flex h-full flex-col">
      <div ref={scrollRef} className="fine-scrollbar min-h-0 flex-1 overflow-y-auto">
        {/* Cột nội dung giữ ở giữa như trước; mục lục nằm trong lề trái, sát cột nội dung. Cửa sổ hẹp thì lề trái
            không nhỏ hơn bề rộng mục lục, cột nội dung co lại thay vì bị đè. */}
        <div className="grid grid-cols-[minmax(max-content,1fr)_minmax(0,44rem)_minmax(0,1fr)] gap-x-6 px-8 py-8">
          <SettingsNav sections={SETTINGS_SECTIONS} scrollRef={scrollRef} />
          <div className="flex min-w-0 flex-col gap-6">
            <header>
              <h1 className="text-2xl font-semibold tracking-tight">Cài đặt</h1>
              <p className="text-sm text-muted-foreground">
                Giao diện và App dùng chung mọi truyện; "Truyện này" ghi vào state.json của truyện đang mở.
              </p>
            </header>
            <Card id={SECTION_IDS.appearance} title="Giao diện" description="Áp dụng ngay, lưu vào cấu hình app.">
              <PalettePicker value={theme.palette} onChange={(p) => void theme.setPalette(p)} />
              <div className="flex flex-col gap-1.5">
                <Label>Chế độ</Label>
                <div role="radiogroup" aria-label="Chế độ sáng tối" className="inline-flex w-fit rounded-md border p-0.5">
                  {THEME_MODES.map((mode) => (
                    <button
                      key={mode}
                      type="button"
                      role="radio"
                      aria-checked={theme.mode === mode}
                      onClick={() => void theme.setMode(mode)}
                      className={cn(
                        "rounded-[calc(var(--radius)-2px)] px-3 py-1.5 text-sm",
                        theme.mode === mode ? "bg-primary text-primary-foreground" : "text-muted-foreground hover:bg-accent",
                      )}
                    >
                      {THEME_MODE_LABELS[mode]}
                    </button>
                  ))}
                </div>
              </div>
              <div className="flex flex-col gap-1.5">
                <Label>Chiều ngang văn bản đọc</Label>
                <Choice
                  label="Chiều ngang văn bản đọc"
                  value={reading.width}
                  options={READING_WIDTHS}
                  labels={READING_WIDTH_LABELS}
                  onChange={(v) => void reading.setWidth(v)}
                />
                <p className="text-xs text-muted-foreground">Cũng đổi được ngay trên thanh tab của trang đọc.</p>
              </div>
              <CloseToTrayToggle />
            </Card>
            <Card id={SECTION_IDS.library} title="Thư viện" description="Folder cha chứa mọi truyện: Tạo truyện mới ghi vào đây, màn chọn truyện liệt kê con trực tiếp.">
              <div className="flex items-center gap-2">
                <p className="min-w-0 flex-1 truncate font-mono text-xs" title={config?.libraryRoot ?? undefined}>
                  {config?.libraryRoot ?? <span className="text-muted-foreground">Chưa chọn</span>}
                </p>
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  onClick={() => {
                    void pickFolder("Chọn thư viện (folder cha chứa truyện)").then((root) => {
                      if (root) void setLibrary(root);
                    });
                  }}
                >
                  <FolderSearch /> Chọn
                </Button>
                {config?.libraryRoot && (
                  <Button type="button" variant="ghost" size="sm" onClick={() => void setLibrary(null)}>
                    Bỏ
                  </Button>
                )}
              </div>
            </Card>
            <Card
              id={SECTION_IDS.base}
              title="Bản mặc định"
              description="Prompt, rule và glossary dùng cho mọi truyện chưa có bản riêng. Sửa ở đây là mọi truyện đang dùng mặc định ăn theo, kể cả phiên agy."
            >
              <div className="flex flex-wrap gap-2">
                <Button type="button" variant="outline" size="sm" onClick={() => setBaseDialog("prompt")}>
                  <FileText /> Prompt mặc định
                </Button>
                <Button type="button" variant="outline" size="sm" onClick={() => setBaseDialog("rules")}>
                  <ListChecks /> Rule mặc định
                </Button>
                <Button type="button" variant="outline" size="sm" onClick={() => setBaseDialog("glossary")}>
                  <BookA /> Glossary chung
                </Button>
              </div>
              <p className="text-xs text-muted-foreground">
                File nằm trong thư mục cấu hình app, mục <code>base/</code>. Về mặc định = xoá file.
              </p>
            </Card>
            <Card
              id={SECTION_IDS.vn}
              title="Kiểm tra nội dung nhạy cảm về Việt Nam"
              description="Dùng chung mọi truyện, lưu ở vn-terms.json cạnh bản mặc định. Đổi từ điển thì mỗi truyện quét lại toàn bộ ở lần quét kế tiếp."
            >
              <VnSettingsEditor />
            </Card>
            <Card
              id={PADDING_CARD_ID}
              title="Chương ngắn"
              description="Nền tảng đăng truyện không nhận chương dưới ngưỡng chữ. Chương ngắn được nhắc ở danh sách chương (chip Ngắn) và trang Export; có thể tự chèn văn mẫu hoặc lặp nội dung khi chốt chương. Dùng chung mọi truyện."
            >
              <PaddingSettingsEditor />
            </Card>
            <Card
              id={SECTION_IDS.idioms}
              title="Thành ngữ"
              description="Chương có thành ngữ nào trong bảng thì AI dịch theo cách ghi (nhiều cách ngăn bằng /), chỉ diễn đạt lại khi cách đó làm câu gượng; bản dịch không theo thì cảnh báo khi chốt chương. Bảng chung cập nhật trên GitHub, app tải lại mỗi lần mở; bảng của bạn đè lên: thêm câu mới, sửa hoặc tắt câu của bảng chung. Dùng chung mọi truyện."
            >
              <IdiomSettingsEditor />
            </Card>
            <Card
              id={EXTENSIONS_CARD_ID}
              title="Extension tải raw"
              description="Extension tải chương raw từ trang nguồn cho trang Tải raw. Cài từ file .zip hoặc link https; app hiện domain và quyền extension xin trước khi cài, bản cập nhật xin thêm thì hỏi lại."
            >
              <ExtensionManager />
            </Card>
            <AgyDataCard />
            <form id={FORM_ID} onSubmit={(e) => void submit(e)} className="flex flex-col gap-6">
              <EngineCard form={form} running={running} />
              <Card id={SECTION_IDS.app} title="App" description="Giới hạn phiên chung; đường dẫn agy và model chỉ dùng khi động cơ là agy.">
                {field("maxParallel", "Số truyện dịch song song", "Mỗi truyện một phiên, tối đa 20; API hub dễ trả 429 nếu để cao thì hạ xuống. Mặc định 20.", {
                  type: "number",
                  min: 1,
                  max: 20,
                })}
                <div className="flex flex-col gap-1.5">
                  <Label htmlFor="agyPath">Đường dẫn agy</Label>
                  <div className="flex gap-1">
                    <Input id="agyPath" {...form.register("agyPath")} placeholder="Trống = tự tìm trong PATH" />
                    <Button type="button" variant="outline" size="icon" aria-label="Chọn file agy" onClick={() => void pickAgy()}>
                      <FolderSearch />
                    </Button>
                  </div>
                  <p className="text-xs text-muted-foreground">
                    {agy?.found ? `Đang dùng: ${agy.path}${agy.version ? ` (${agy.version})` : ""}` : "Chưa tìm thấy agy."}
                  </p>
                </div>
                <div id={MODEL_SETTING_ID} className="flex scroll-mt-6 flex-col gap-1.5">
                  {field("model", "Model mặc định", "Trống = model mặc định của agy; danh sách ở dropdown trang Dịch.")}
                  <ModelHelp form={form} agy={agy} />
                </div>
                {field("maxSessions", "Số phiên tối đa mỗi lần Bắt đầu", "Chỉ áp dụng cho agy: mỗi phiên là một lượt agy dịch tối đa số chương mỗi phiên (500 phiên × 10 chương ≈ 5.000 chương). Cầu dao khi agy chạy vòng vô hạn; dịch bằng API key không giới hạn. Mặc định 500.", {
                  type: "number",
                  min: 1,
                  max: 1000,
                })}
                <div className="flex flex-col gap-1.5">
                  <label className="flex items-center gap-2 text-sm font-medium">
                    <input type="checkbox" {...form.register("resumeOnQuota")} />
                    Tự dịch tiếp khi quota agy reset
                  </label>
                  <p className="text-xs text-muted-foreground">
                    Hết quota agy thì phiên không dừng mà chờ tới giờ quota mở lại rồi tự chạy tiếp (app phải mở, máy không
                    ngủ). Bật cũng là chế độ treo qua đêm: agy lỗi, lượt không chốt được chương hay file truyện bị khoá thì
                    phiên chờ 5 phút → 15 phút → 30 phút → 1 giờ rồi thử lại (tối đa 6 lần) thay vì dừng. Tắt thì phiên dừng
                    ngay và báo lý do. Chỉ áp dụng cho động cơ agy; mặc định tắt.
                  </p>
                </div>
                <div className="flex flex-col gap-1.5">
                  <label className="flex items-center gap-2 text-sm font-medium">
                    <input type="checkbox" {...form.register("useMcp")} />
                    Gọi qt-ai qua MCP (đỡ lag màn hình)
                  </label>
                  <p className="text-xs text-muted-foreground">
                    Agent gọi qt-ai bằng tool MCP thay vì lệnh terminal. Trên Windows 10, mỗi lệnh terminal của agy để lại
                    rác trong Desktop Window Manager (khoảng 3–4 lệnh mỗi chương), dịch lâu là kéo cửa sổ bị lag cả máy; gọi
                    tool MCP không để lại gì. Tắt nếu agy báo lỗi tool qt_* — agent quay về chạy lệnh terminal như cũ. Áp dụng
                    từ phiên dịch kế tiếp. Chỉ áp dụng cho động cơ agy; mặc định bật.
                  </p>
                </div>
              </Card>
              <Card id={SECTION_IDS.story} title="Truyện này" description="Ghi vào state.json của truyện đang mở.">
                {field("chaptersPerSession", "Chương / phiên", "Agent dừng sau số chương này để giữ context sạch; mặc định 10.", {
                  type: "number",
                  min: 1,
                  max: 100,
                })}
                {field("maxReviewRounds", "Số vòng soát tối đa", "Hết vòng mà chỉ còn vi phạm rule thì chốt kèm cảnh báo; mặc định 3.", {
                  type: "number",
                  min: 0,
                  max: 10,
                })}
                {field("minLengthRatio", "Tỉ lệ ký tự dịch/raw tối thiểu", "Dưới ngưỡng coi là dịch thiếu; mặc định 0.75.", {
                  type: "number",
                  step: 0.05,
                  min: 0.1,
                  max: 3,
                })}
              </Card>
            </form>
            <ChangelogCard />
          </div>
        </div>
      </div>
      <SaveBar dirty={form.formState.isDirty} running={running} saving={form.formState.isSubmitting} onReset={() => form.reset()} />
      <Dialog open={!!pendingLeave} onOpenChange={(open) => !open && resolveLeave(false)}>
        <DialogContent className="sm:max-w-md">
          <DialogHeader>
            <DialogTitle>Cài đặt chưa lưu</DialogTitle>
            <DialogDescription>
              Bạn đã sửa cài đặt mà chưa bấm Lưu. Rời trang thì các thay đổi này mất.
              {running && " Đang dịch nên chưa lưu được — dừng dịch rồi lưu, hoặc bỏ thay đổi."}
            </DialogDescription>
          </DialogHeader>
          <DialogFooter>
            <Button type="button" variant="ghost" onClick={() => resolveLeave(false)}>
              Ở lại
            </Button>
            <Button type="button" variant="outline" onClick={discardAndLeave}>
              Bỏ thay đổi
            </Button>
            <Button type="button" disabled={running || form.formState.isSubmitting} onClick={() => void saveAndLeave()}>
              Lưu rồi đi tiếp
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
      <BasePromptDialog open={baseDialog === "prompt"} onOpenChange={(o) => setBaseDialog(o ? "prompt" : undefined)} />
      <BaseRulesDialog open={baseDialog === "rules"} onOpenChange={(o) => setBaseDialog(o ? "rules" : undefined)} />
      <BaseGlossaryDialog open={baseDialog === "glossary"} onOpenChange={(o) => setBaseDialog(o ? "glossary" : undefined)} />
    </div>
  );
}
