import { zodResolver } from "@hookform/resolvers/zod";
import { AlertTriangle, Download, History, RefreshCw, Save, Sparkles, Upload } from "lucide-react";
import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { FormProvider, useForm, useWatch } from "react-hook-form";
import { toast } from "sonner";

import { AiFillDialog } from "@/components/ai-fill-dialog";
import { CastPanel } from "@/components/cast-panel";
import { CheckRulesEditor } from "@/components/check-rules-editor";
import { GlossaryEditor } from "@/components/glossary-editor";
import { GlossaryExportDialog } from "@/components/glossary-export-dialog";
import { GlossaryPendingPanel } from "@/components/glossary-pending-panel";
import { PromptEditor } from "@/components/prompt-editor";
import { ResetStoryDialog } from "@/components/reset-story-dialog";
import { SyncProgressDialog } from "@/components/sync-progress-dialog";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";
import { TitlesPanel } from "@/components/titles-panel";
import { VnCheckPanel } from "@/components/vn-check-panel";
import { useStoryDefaults } from "@/hooks/use-story-defaults";
import { castLoad, rawInfo, rawSave, saveStory, storyPov, storySnapshot, type PovReport, type RawInfo } from "@/lib/api";
import { latestAddressing } from "@/lib/cast-addressing";
import { GENRE_NAMES, GENRE_SETTINGS, storyConfigSchema, GENRE_TONES, STORY_POVS } from "@/lib/schema";
import { fromFormValues, storyFormSchema, toFormValues, type StoryFormValues } from "@/lib/story-form";
import { povNotices } from "@/lib/story-pov";
import {
  GENRE_NAMES_LABELS,
  GENRE_SETTING_LABELS,
  GLOSSARY_KEYS,
  GLOSSARY_LABELS,
  type StoryConfig,
  type StoryGenre,
  GENRE_TONE_LABELS,
  STORY_POV_LABELS,
  STORY_SPEECH_LABELS,
  type StorySpeechChoice,
} from "@/lib/types";
import { cn } from "@/lib/utils";
import { selectCurrentRunning, useStoryStore } from "@/store/story";

const SECTIONS = [
  { id: "info", label: "Thông tin" },
  { id: "style", label: "Style" },
  { id: "glossary", label: "Glossary" },
  { id: "cast", label: "Nhân vật" },
  { id: "titles", label: "Tiêu đề chương" },
  { id: "vn", label: "Kiểm tra VN" },
  { id: "rules", label: "Rule kiểm tra" },
  { id: "prompt", label: "Prompt" },
] as const;
type SectionId = (typeof SECTIONS)[number]["id"];

function Field({ id, label, hint, children }: { id: string; label: string; hint?: string; children: ReactNode }) {
  return (
    <div className="flex flex-col gap-1.5">
      <Label htmlFor={id}>{label}</Label>
      {children}
      {hint && <p className="text-xs text-muted-foreground">{hint}</p>}
    </div>
  );
}

/**
 * Mỗi mục là một tab: chỉ mục đang chọn được render — glossary + rule + prompt cùng lúc là quá dài và lag.
 * Thể loại nằm chung tab Thông tin (chỉ hai ô chọn) để người dùng không bỏ sót khi lập hồ sơ.
 */
function Section({ id, active, title, children }: { id: SectionId; active: SectionId; title: string; children: ReactNode }) {
  if (id !== active) return null;
  return (
    <section id={`sec-${id}`} role="tabpanel" aria-label={title}>
      <h2 className="mb-3 text-lg font-semibold tracking-tight">{title}</h2>
      <div className="flex flex-col gap-4">{children}</div>
    </section>
  );
}

export function StoryPage() {
  const root = useStoryStore((s) => s.root);
  const story = useStoryStore((s) => s.snapshot?.story);
  const chapters = useStoryStore((s) => s.snapshot?.chapters);
  const running = useStoryStore(selectCurrentRunning);
  const setSnapshot = useStoryStore((s) => s.setSnapshot);
  const form = useForm<StoryFormValues>({
    resolver: zodResolver(storyFormSchema),
    defaultValues: story ? toFormValues(story) : undefined,
  });
  const autoGlossary = useWatch({ control: form.control, name: "autoGlossary" });
  const genreSetting = useWatch({ control: form.control, name: "genreSetting" });
  const sourceUrl = useWatch({ control: form.control, name: "sourceUrl" });
  // Link tải raw nằm ở download.json (không trong story.json): đọc riêng, lưu riêng khi bấm Lưu.
  // `rawUrl` undefined = chưa sửa; chưa đặt link riêng thì ô hiện theo Link nguồn đang gõ.
  const [raw, setRaw] = useState<RawInfo>();
  const [rawUrl, setRawUrl] = useState<string>();
  useEffect(() => {
    if (!root) return;
    let alive = true;
    rawInfo(root).then(
      (info) => alive && setRaw(info),
      () => alive && setRaw(undefined),
    );
    return () => {
      alive = false;
    };
  }, [root]);
  const genreNames = useWatch({ control: form.control, name: "genreNames" });
  const genreTone = useWatch({ control: form.control, name: "genreTone" });
  const genrePov = useWatch({ control: form.control, name: "genrePov" }) ?? "unset";
  const genreSpeech = useWatch({ control: form.control, name: "genreSpeech" }) ?? "unset";
  const voice = useWatch({ control: form.control, name: "voice" }) ?? "";
  const toneRules = useWatch({ control: form.control, name: "toneRules" }) ?? "";
  // Ngôi kể đoán từ raw (≤60 chương): đọc một lần mỗi truyện để cảnh báo khi ô Ngôi kể lệch raw.
  const [povReport, setPovReport] = useState<PovReport>();
  useEffect(() => {
    if (!root) return;
    let alive = true;
    storyPov(root).then(
      (report) => alive && setPovReport(report),
      () => alive && setPovReport(undefined),
    );
    return () => {
      alive = false;
    };
  }, [root]);
  const glossaryValues = useWatch({ control: form.control, name: "glossary" });
  // Object ổn định theo hai giá trị watch để hook defaults không tải lại mỗi render.
  const genre = useMemo<StoryGenre>(
    () => ({ setting: genreSetting ?? "ancient", names: genreNames ?? "han", tone: genreTone ?? "neutral" }),
    [genreSetting, genreNames, genreTone],
  );
  const defaults = useStoryDefaults(genre);
  // Truyện đang mở hộp thoại AI điền; đổi truyện thì đóng hẳn (xem chỗ render hộp thoại).
  const [fillRoot, setFillRoot] = useState<string>();
  const [exportOpen, setExportOpen] = useState(false);
  const [resetOpen, setResetOpen] = useState(false);
  const [syncOpen, setSyncOpen] = useState(false);
  // Tăng sau mỗi lần reset để CastPanel dựng lại và đọc cast.json mới từ đĩa.
  const [castEpoch, setCastEpoch] = useState(0);
  // Cặp xưng hô đã có mốc trong cast.json → nhóm xưng hô của glossary ghi kèm cặp đang áp.
  const [addressingInUse, setAddressingInUse] = useState<Record<string, { target: string; from: string }>>({});
  useEffect(() => {
    if (!root) return;
    let alive = true;
    void castLoad(root)
      .then((cast) => alive && setAddressingInUse(latestAddressing(cast)))
      .catch(() => alive && setAddressingInUse({}));
    return () => {
      alive = false;
    };
  }, [root, castEpoch]);
  const [active, setActive] = useState<SectionId>("info");
  const fileInput = useRef<HTMLInputElement>(null);
  const scroller = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (story) form.reset(toFormValues(story));
  }, [story, form]);

  if (fillRoot !== undefined && fillRoot !== root) setFillRoot(undefined);
  if (!root || !story) return null;
  const currentRoot = root;
  const currentStory = story;

  async function persist(config: StoryConfig, options?: { fromFill?: boolean }) {
    await saveStory(currentRoot, config, options);
    setSnapshot(await storySnapshot(currentRoot));
    toast.success("Đã lưu hồ sơ truyện");
  }

  const submit = form.handleSubmit(async (values) => {
    try {
      if (form.formState.isDirty) await persist(fromFormValues(values, currentStory));
      if (rawUrl !== undefined && raw) {
        setRaw(await rawSave(currentRoot, { rawUrl, extension: raw.extensionChoice, fileTemplate: raw.fileTemplate, inApp: raw.inApp }));
        setRawUrl(undefined);
        if (!form.formState.isDirty) toast.success("Đã lưu link tải raw");
      }
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Không lưu được");
    }
  });

  function exportJson() {
    const config = fromFormValues(form.getValues(), currentStory);
    const blob = new Blob([`${JSON.stringify(config, null, 2)}\n`], { type: "application/json" });
    const link = document.createElement("a");
    link.href = URL.createObjectURL(blob);
    link.download = `${config.name || "story"}.story.json`;
    link.click();
    URL.revokeObjectURL(link.href);
  }

  async function importJson(file: File) {
    try {
      const parsed = storyConfigSchema.parse(JSON.parse(await file.text()));
      form.reset(toFormValues({ ...parsed, autoGlossaryLog: currentStory.autoGlossaryLog }), {
        keepDefaultValues: true,
      });
      toast.message("Đã nạp JSON vào form — bấm Lưu để ghi");
    } catch {
      toast.error("File không đúng schema story.json của qt-web");
    }
  }

  function jumpTo(id: SectionId) {
    setActive(id);
    if (scroller.current) scroller.current.scrollTop = 0;
  }

  const dirty = form.formState.isDirty || rawUrl !== undefined;
  const rawShown = rawUrl ?? (raw && !raw.rawUrlIsDefault ? raw.rawUrl : sourceUrl);

  return (
    <FormProvider {...form}>
      <form onSubmit={(e) => void submit(e)} className="flex h-full flex-col">
        <div className="grid min-h-0 flex-1 grid-cols-[200px_1fr]">
          <nav className="border-r bg-card/50 p-4">
            <p className="mb-3 text-xs font-medium tracking-widest text-muted-foreground uppercase">Hồ sơ truyện</p>
            <ul className="flex flex-col gap-0.5" role="tablist" aria-label="Mục hồ sơ truyện">
              {SECTIONS.map((section) => (
                <li key={section.id}>
                  <button
                    type="button"
                    role="tab"
                    aria-selected={active === section.id}
                    onClick={() => jumpTo(section.id)}
                    className={cn(
                      "w-full rounded-md px-2 py-1.5 text-left text-sm hover:bg-accent",
                      active === section.id && "bg-accent font-medium",
                    )}
                  >
                    {section.label}
                  </button>
                </li>
              ))}
            </ul>
          </nav>
          <div ref={scroller} className="fine-scrollbar min-h-0 overflow-y-auto">
            <div className="mx-auto flex max-w-3xl flex-col gap-10 px-8 py-8">
              {/* Phần thông tin form ở mục khác vẫn nằm trong react-hook-form dù không render. */}
              <Section id="info" active={active} title="Thông tin">
                <div className="grid grid-cols-2 gap-4">
                  <Field id="name" label="Tên truyện">
                    <Input id="name" {...form.register("name")} />
                  </Field>
                  <Field id="sourceUrl" label="Link nguồn">
                    <Input id="sourceUrl" {...form.register("sourceUrl")} placeholder="https://…" />
                  </Field>
                  <Field id="rawUrl" label="Link tải raw" hint="Trang extension tải raw về; để trống là theo link nguồn.">
                    <Input id="rawUrl" value={rawShown ?? ""} onChange={(e) => setRawUrl(e.target.value)} placeholder="https://…" disabled={!raw} />
                  </Field>
                  <Field id="protagonist" label="Nhân vật chính" hint="Tên Hán-Việt dùng xuyên suốt.">
                    <Input id="protagonist" {...form.register("protagonist")} />
                  </Field>
                  <Field id="autoGlossary" label="Tự thêm tên riêng">
                    <Select
                      value={autoGlossary}
                      onValueChange={(v) =>
                        form.setValue("autoGlossary", v as StoryFormValues["autoGlossary"], { shouldDirty: true })
                      }
                    >
                      <SelectTrigger id="autoGlossary">
                        <SelectValue />
                      </SelectTrigger>
                      <SelectContent>
                        <SelectItem value="inherit">Theo mặc định (bật)</SelectItem>
                        <SelectItem value="on">Bật</SelectItem>
                        <SelectItem value="off">Tắt</SelectItem>
                      </SelectContent>
                    </Select>
                  </Field>
                </div>
                <div className="flex flex-col gap-3 rounded-md border bg-muted/25 p-4">
                  <div>
                    <h3 className="text-sm font-semibold">Thể loại</h3>
                    <p className="text-xs text-muted-foreground">
                      Quyết định prompt và bộ rule kiểm tra mặc định. Prompt riêng hoặc rule riêng (nếu có) vẫn thắng.
                    </p>
                  </div>
                  <div className="grid grid-cols-2 gap-4">
                    <Field id="genreSetting" label="Bối cảnh" hint={GENRE_SETTING_LABELS[genre.setting].hint}>
                      <Select
                        value={genre.setting}
                        onValueChange={(v) => {
                          const setting = v as StoryFormValues["genreSetting"];
                          form.setValue("genreSetting", setting, { shouldDirty: true });
                          // Truyện hiện đại / xuyên qua lại thường để tên riêng hỗn hợp; vẫn đổi lại tay được.
                          if (setting !== "ancient" && form.getValues("genreNames") === "han") {
                            form.setValue("genreNames", "mixed", { shouldDirty: true });
                          }
                          // Xưng tôi chỉ có ở truyện hiện đại; bối cảnh khác người kể ngôi một xưng ta.
                          if (setting !== "modern" && form.getValues("genrePov") === "first-toi") {
                            form.setValue("genrePov", "first-ta", { shouldDirty: true });
                          }
                        }}
                      >
                        <SelectTrigger id="genreSetting" aria-label="Bối cảnh">
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          {GENRE_SETTINGS.map((id) => (
                            <SelectItem key={id} value={id}>
                              {GENRE_SETTING_LABELS[id].label}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    </Field>
                    <Field id="genreNames" label="Tên riêng" hint={GENRE_NAMES_LABELS[genre.names].hint}>
                      <Select
                        value={genre.names}
                        onValueChange={(v) =>
                          form.setValue("genreNames", v as StoryFormValues["genreNames"], { shouldDirty: true })
                        }
                      >
                        <SelectTrigger id="genreNames" aria-label="Tên riêng">
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          {GENRE_NAMES.map((id) => (
                            <SelectItem key={id} value={id}>
                              {GENRE_NAMES_LABELS[id].label}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    </Field>
                    <Field id="genreTone" label="Giọng văn" hint={GENRE_TONE_LABELS[genre.tone].hint}>
                      <Select
                        value={genre.tone}
                        onValueChange={(v) =>
                          form.setValue("genreTone", v as StoryFormValues["genreTone"], { shouldDirty: true })
                        }
                      >
                        <SelectTrigger id="genreTone" aria-label="Giọng văn">
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          {GENRE_TONES.map((id) => (
                            <SelectItem key={id} value={id}>
                              {GENRE_TONE_LABELS[id].label}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    </Field>
                    <Field id="genrePov" label="Ngôi kể" hint={STORY_POV_LABELS[genrePov].hint}>
                      <Select
                        value={genrePov}
                        onValueChange={(v) =>
                          form.setValue("genrePov", v as StoryFormValues["genrePov"], { shouldDirty: true })
                        }
                      >
                        <SelectTrigger id="genrePov" aria-label="Ngôi kể">
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          {(["unset", ...STORY_POVS] as const).map((id) => (
                            <SelectItem key={id} value={id} disabled={id === "first-toi" && genre.setting !== "modern"}>
                              {STORY_POV_LABELS[id].label}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    </Field>
                    {genre.setting === "mixed" && (
                      <Field id="genreSpeech" label="Tự xưng trong thoại" hint={STORY_SPEECH_LABELS[genreSpeech].hint}>
                        <Select
                          value={genreSpeech}
                          onValueChange={(v) =>
                            form.setValue("genreSpeech", v as StorySpeechChoice, { shouldDirty: true })
                          }
                        >
                          <SelectTrigger id="genreSpeech" aria-label="Tự xưng trong thoại">
                            <SelectValue />
                          </SelectTrigger>
                          <SelectContent>
                            {(["unset", "ta"] as const).map((id) => (
                              <SelectItem key={id} value={id}>
                                {STORY_SPEECH_LABELS[id].label}
                              </SelectItem>
                            ))}
                          </SelectContent>
                        </Select>
                      </Field>
                    )}
                  </div>
                  {povNotices({
                    report: povReport,
                    pov: genrePov,
                    savedPov: currentStory.genre.pov ?? "unset",
                    setting: genre.setting,
                    voice,
                    toneRules,
                    doneChapters: (chapters ?? []).filter((chapter) => chapter.status === "done").length,
                  }).map(({ text, lines, fix }) => (
                    <div
                      key={text}
                      role="status"
                      aria-label="Cảnh báo ngôi kể"
                      className="flex items-start gap-2 rounded-md border border-status-warning/40 bg-status-warning/10 px-3 py-2 text-xs text-status-warning"
                    >
                      <AlertTriangle className="mt-0.5 size-4 shrink-0" aria-hidden />
                      <div className="flex flex-col gap-1.5">
                        <span>{text}</span>
                        {lines && (
                          <ul className="list-disc pl-4">
                            {lines.map((line) => (
                              <li key={line}>{line}</li>
                            ))}
                          </ul>
                        )}
                        {fix && (
                          <Button
                            type="button"
                            size="sm"
                            variant="outline"
                            className="w-fit"
                            onClick={() => form.setValue("genrePov", fix.pov, { shouldDirty: true })}
                          >
                            {fix.label}
                          </Button>
                        )}
                      </div>
                    </div>
                  ))}
                </div>
                <Field
                  id="settingArcs"
                  label="Đổi bối cảnh theo chương"
                  hint="Truyện xuyên qua lại giữa các thời: mỗi dòng `số chương bối cảnh`, ví dụ `0843 cổ đại` rồi `0868 hiện đại`. Prompt, check và luật xưng hô theo bối cảnh của từng chương. Để trống nếu cả truyện một bối cảnh."
                >
                  <Textarea id="settingArcs" rows={2} placeholder="0843 cổ đại" {...form.register("settingArcs")} />
                </Field>
                <Field
                  id="summary"
                  label="Tóm tắt"
                  hint="Bối cảnh, tuyến nhân vật, mạch truyện chính — agent đọc để dịch nhất quán."
                >
                  <Textarea id="summary" rows={6} {...form.register("summary")} />
                </Field>
                <Button
                  type="button"
                  variant="secondary"
                  className="w-fit"
                  disabled={running}
                  onClick={() => setFillRoot(currentRoot)}
                >
                  <Sparkles /> AI điền từ tên + link
                </Button>
              </Section>
              <Section id="style" active={active} title="Style">
                <Field id="voice" label="Giọng kể / voice">
                  <Input id="voice" {...form.register("voice")} />
                </Field>
                <Field id="toneRules" label="Tone rules" hint="Mỗi dòng một rule.">
                  <Textarea id="toneRules" rows={5} {...form.register("toneRules")} />
                </Field>
                <Field id="avoid" label="Cách diễn đạt cần tránh" hint="Mỗi dòng một mục.">
                  <Textarea id="avoid" rows={4} {...form.register("avoid")} />
                </Field>
                <GlossaryEditor name="signaturePhrases" label="Cụm từ đặc trưng (style)" />
              </Section>
              <Section id="glossary" active={active} title="Glossary">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <p className="text-xs text-muted-foreground">
                    Kho chung theo bối cảnh (Cài đặt → Bản mặc định → Glossary chung) làm nền; mục ở đây đè khi trùng.
                  </p>
                  <Button type="button" size="sm" variant="outline" onClick={() => setExportOpen(true)}>
                    <Download /> Export Names.txt…
                  </Button>
                </div>
                <GlossaryPendingPanel
                  root={currentRoot}
                  running={running}
                  dirty={form.formState.isDirty}
                  onStoryChanged={() => void storySnapshot(currentRoot).then(setSnapshot)}
                />
                {GLOSSARY_KEYS.map((key) => (
                  <GlossaryEditor
                    key={key}
                    name={`glossary.${key}`}
                    label={GLOSSARY_LABELS[key]}
                    backfill={{ root: currentRoot, running }}
                    inUse={key === "addressing" ? addressingInUse : undefined}
                  />
                ))}
                <GlossaryExportDialog open={exportOpen} onOpenChange={setExportOpen} glossary={glossaryValues} />
              </Section>
              <Section id="cast" active={active} title="Nhân vật & xưng hô">
                {/* Đọc glossary ĐÃ LƯU (không phải form): cast.json bám theo tên trong story.json trên đĩa. */}
                <CastPanel
                  key={castEpoch}
                  root={currentRoot}
                  names={currentStory.glossary.names}
                  addressing={currentStory.glossary.addressing}
                  chapterIds={(chapters ?? []).map((chapter) => chapter.id)}
                  running={running}
                  onStoryChanged={() => void storySnapshot(currentRoot).then(setSnapshot)}
                />
              </Section>
              <Section id="titles" active={active} title="Tiêu đề chương lặp">
                {/* File riêng (titles.json) như bảng nhân vật; dựng lại sau reset để đọc sổ mới. */}
                <TitlesPanel key={castEpoch} root={currentRoot} running={running} />
              </Section>
              <Section id="vn" active={active} title="Kiểm tra nội dung nhạy cảm về Việt Nam">
                <VnCheckPanel key={currentRoot} root={currentRoot} running={running} setting={currentStory.genre.setting} />
              </Section>
              <Section id="rules" active={active} title="Rule kiểm tra">
                <CheckRulesEditor defaults={defaults} />
              </Section>
              <Section id="prompt" active={active} title="Prompt">
                {/* Remount khi đổi genre để editor nạp bản mặc định mới (chỉ có tác dụng khi đang dùng mặc định). */}
                <PromptEditor key={`${genre.setting}/${genre.names}`} defaults={defaults} />
              </Section>
            </div>
          </div>
        </div>
        <footer className="flex items-center gap-2 border-t bg-card px-5 py-3">
          <input
            ref={fileInput}
            type="file"
            accept=".json"
            className="hidden"
            aria-label="Chọn file story.json"
            onChange={(e) => {
              const f = e.target.files?.[0];
              if (f) void importJson(f);
              e.target.value = "";
            }}
          />
          <Button type="button" variant="ghost" size="sm" onClick={() => fileInput.current?.click()}>
            <Upload /> Nhập JSON
          </Button>
          <Button type="button" variant="ghost" size="sm" onClick={exportJson}>
            <Download /> Xuất JSON
          </Button>
          <Button
            type="button"
            variant="ghost"
            size="sm"
            className="text-destructive hover:text-destructive"
            disabled={running}
            title="Đưa truyện về như lúc vừa tạo (giữ raw, out, export) để dịch lại từ đầu"
            onClick={() => setResetOpen(true)}
          >
            <History /> Reset truyện…
          </Button>
          <Button
            type="button"
            variant="ghost"
            size="sm"
            disabled={running || dirty}
            title={
              dirty
                ? "Lưu thay đổi trước — đồng bộ nạp lại hồ sơ từ đĩa, chỗ đang sửa sẽ mất"
                : "Đánh dấu đã dịch các chương đã có bản dịch trong out/ (state.json lệch sau khi đồng bộ Google Drive)"
            }
            onClick={() => setSyncOpen(true)}
          >
            <RefreshCw /> Đồng bộ tiến độ…
          </Button>
          <div className="flex-1" />
          {dirty && <span className="text-xs text-muted-foreground">Có thay đổi chưa lưu</span>}
          <Button type="submit" disabled={running || !dirty || form.formState.isSubmitting}>
            <Save /> Lưu
          </Button>
        </footer>
        <ResetStoryDialog
          root={currentRoot}
          total={chapters?.length ?? 0}
          done={(chapters ?? []).filter((chapter) => chapter.status === "done").length}
          open={resetOpen}
          onOpenChange={setResetOpen}
          onReset={() => setCastEpoch((epoch) => epoch + 1)}
        />
        <SyncProgressDialog root={currentRoot} open={syncOpen} onOpenChange={setSyncOpen} />
        {/* Chỉ dựng khi mở và gắn theo truyện: đổi truyện thì hộp thoại cũ (tên, link, kết quả AI của truyện trước) bị
            huỷ — từng có kết quả AI điền của truyện này bị Áp dụng vào truyện khác sau khi chuyển truyện. */}
        {fillRoot === currentRoot && (
          <AiFillDialog
            key={currentRoot}
            root={currentRoot}
            initialName={form.getValues("name")}
            initialUrl={form.getValues("sourceUrl")}
            open
            onOpenChange={(open) => {
              if (!open) setFillRoot(undefined);
            }}
            onApply={(after) => {
              setFillRoot(undefined);
              void persist(after, { fromFill: true })
                .then(() => form.reset(toFormValues(after)))
                .catch((e: unknown) => toast.error(e instanceof Error ? e.message : "Không lưu được"));
            }}
          />
        )}
      </form>
    </FormProvider>
  );
}
