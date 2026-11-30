import { z } from "zod";

import { GENRE_NAMES, GENRE_SETTINGS, GENRE_TONES, STORY_POVS } from "@/lib/schema";
import { GLOSSARY_KEYS, type StoryConfig } from "@/lib/types";

const pairSchema = z.object({ source: z.string(), target: z.string() });
const ruleSchema = z.object({ pattern: z.string(), flags: z.string(), message: z.string() });

export const storyFormSchema = z.object({
  name: z.string(),
  sourceUrl: z.string(),
  protagonist: z.string(),
  summary: z.string(),
  genreSetting: z.enum(GENRE_SETTINGS),
  genreNames: z.enum(GENRE_NAMES),
  genreTone: z.enum(GENRE_TONES),
  /** "unset" = chưa chọn ngôi kể (Select không nhận giá trị rỗng). */
  genrePov: z.enum(["unset", ...STORY_POVS]),
  /** Tự xưng của truyện hỗn hợp: "unset" = theo cảnh (mặc định, không ghi field), "ta" = `ta` mọi cảnh. */
  genreSpeech: z.enum(["unset", "ta"]),
  customPrompt: z.string(),
  voice: z.string(),
  toneRules: z.string(),
  avoid: z.string(),
  signaturePhrases: z.array(pairSchema),
  glossary: z.object({
    names: z.array(pairSchema),
    places: z.array(pairSchema),
    items: z.array(pairSchema),
    creatures: z.array(pairSchema),
    skills: z.array(pairSchema),
    common: z.array(pairSchema),
    signature_phrases: z.array(pairSchema),
    addressing: z.array(pairSchema),
  }),
  checkRules: z.array(ruleSchema),
  autoGlossary: z.enum(["inherit", "on", "off"]),
  /** Mỗi dòng `0843 ancient` (hoặc `0843 cổ đại`): từ chương 0843 dùng bối cảnh đó. */
  settingArcs: z.string(),
});

export type StoryFormValues = z.infer<typeof storyFormSchema>;
export type Pair = z.infer<typeof pairSchema>;

const toPairs = (record: Record<string, string>): Pair[] =>
  Object.entries(record).map(([source, target]) => ({ source, target }));
const fromPairs = (pairs: Pair[]): Record<string, string> =>
  Object.fromEntries(
    pairs.filter((p) => p.source.trim() && p.target.trim()).map((p) => [p.source.trim(), p.target.trim()]),
  );
const lines = (list: string[]) => list.join("\n");
const fromLines = (text: string) =>
  text
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter(Boolean);

const EMPTY_GLOSSARY: StoryConfig["glossary"] = {
  names: {},
  places: {},
  items: {},
  creatures: {},
  skills: {},
  common: {},
  signature_phrases: {},
  addressing: {},
};

/** Glossary record (Rust) → mảng cặp cho GlossaryEditor; `undefined` = 8 nhóm rỗng. */
export function glossaryToPairs(glossary: StoryConfig["glossary"] | undefined): StoryFormValues["glossary"] {
  const g = glossary ?? EMPTY_GLOSSARY;
  return {
    names: toPairs(g.names),
    places: toPairs(g.places),
    items: toPairs(g.items),
    creatures: toPairs(g.creatures),
    skills: toPairs(g.skills),
    common: toPairs(g.common),
    signature_phrases: toPairs(g.signature_phrases),
    addressing: toPairs(g.addressing),
  };
}

export function pairsToGlossary(pairs: StoryFormValues["glossary"]): StoryConfig["glossary"] {
  return {
    names: fromPairs(pairs.names),
    places: fromPairs(pairs.places),
    items: fromPairs(pairs.items),
    creatures: fromPairs(pairs.creatures),
    skills: fromPairs(pairs.skills),
    common: fromPairs(pairs.common),
    signature_phrases: fromPairs(pairs.signature_phrases),
    addressing: fromPairs(pairs.addressing),
  };
}

export function toFormValues(config: StoryConfig): StoryFormValues {
  return {
    name: config.name,
    sourceUrl: config.sourceUrl,
    protagonist: config.protagonist,
    summary: config.summary,
    genreSetting: config.genre.setting,
    genreNames: config.genre.names,
    genreTone: config.genre.tone,
    genrePov: config.genre.pov ?? "unset",
    genreSpeech: config.genre.speech === "ta" ? "ta" : "unset",
    customPrompt: config.customPrompt,
    voice: config.style.voice,
    toneRules: lines(config.style.toneRules),
    avoid: lines(config.style.avoid),
    signaturePhrases: toPairs(config.style.signaturePhrases),
    glossary: glossaryToPairs(config.glossary),
    checkRules: config.checkRules.map((rule) => ({
      pattern: rule.pattern,
      flags: rule.flags ?? "",
      message: rule.message,
    })),
    autoGlossary: config.autoGlossary,
    settingArcs: lines((config.settingArcs ?? []).map((arc) => `${arc.from} ${arc.setting}`)),
  };
}

const SETTING_WORDS: Record<string, StoryConfig["genre"]["setting"]> = {
  ancient: "ancient",
  "cổ đại": "ancient",
  modern: "modern",
  "hiện đại": "modern",
  mixed: "mixed",
  "hỗn hợp": "mixed",
};

/** `0843 ancient` / `0843 cổ đại` mỗi dòng → mốc bối cảnh; dòng sai bỏ qua. */
export function parseSettingArcs(text: string): StoryConfig["settingArcs"] {
  return fromLines(text).flatMap((line) => {
    const match = /^(\S+)\s+(.+)$/u.exec(line.trim());
    const setting = match ? SETTING_WORDS[match[2].trim().toLowerCase()] : undefined;
    return match && setting ? [{ from: match[1], setting }] : [];
  });
}

/** Form → config. `autoGlossaryLog` không sửa trên form; snapshot không mang nhật ký (rỗng), Rust giữ bản trên đĩa khi lưu. */
export function fromFormValues(values: StoryFormValues, base: StoryConfig): StoryConfig {
  return {
    name: values.name,
    sourceUrl: values.sourceUrl,
    protagonist: values.protagonist,
    summary: values.summary,
    genre: {
      setting: values.genreSetting,
      names: values.genreNames,
      tone: values.genreTone,
      ...(values.genrePov === "unset" ? {} : { pov: values.genrePov }),
      ...(values.genreSpeech === "ta" ? { speech: "ta" as const } : {}),
    },
    glossary: pairsToGlossary(values.glossary),
    style: {
      voice: values.voice,
      toneRules: fromLines(values.toneRules),
      signaturePhrases: fromPairs(values.signaturePhrases),
      avoid: fromLines(values.avoid),
    },
    customPrompt: values.customPrompt,
    checkRules: values.checkRules
      .filter((rule) => rule.pattern.trim() && rule.message.trim())
      .map((rule) => ({
        pattern: rule.pattern,
        ...(rule.flags.trim() ? { flags: rule.flags.trim() } : {}),
        message: rule.message,
      })),
    autoGlossaryLog: base.autoGlossaryLog,
    autoGlossary: values.autoGlossary,
    settingArcs: parseSettingArcs(values.settingArcs),
  };
}

/** Chế độ sửa dạng văn bản của bảng glossary: mỗi dòng `Hán=Việt`. */
export function pairsToText(pairs: Pair[]): string {
  return pairs.map((pair) => `${pair.source}=${pair.target}`).join("\n");
}

/** Dòng trống bỏ; dòng không có `=` giữ source và target rỗng để người dùng thấy mà sửa. */
export function textToPairs(text: string): Pair[] {
  return text
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean)
    .map((line) => {
      const index = line.indexOf("=");
      return index < 0
        ? { source: line, target: "" }
        : { source: line.slice(0, index).trim(), target: line.slice(index + 1).trim() };
    });
}

export interface DiffLine {
  field: string;
  before: string;
  after: string;
}

/** So từng field cấp 1 (glossary/style tách theo nhóm) — đủ để người dùng duyệt kết quả AI điền. */
export function diffStoryConfig(before: StoryConfig, after: StoryConfig): DiffLine[] {
  const entries: Array<[string, unknown, unknown]> = [
    ["name", before.name, after.name],
    ["sourceUrl", before.sourceUrl, after.sourceUrl],
    ["protagonist", before.protagonist, after.protagonist],
    ["summary", before.summary, after.summary],
    ["genre", before.genre, after.genre],
    ["settingArcs", before.settingArcs, after.settingArcs],
    ["customPrompt", before.customPrompt, after.customPrompt],
    ["style.voice", before.style.voice, after.style.voice],
    ["style.toneRules", before.style.toneRules, after.style.toneRules],
    ["style.signaturePhrases", before.style.signaturePhrases, after.style.signaturePhrases],
    ["style.avoid", before.style.avoid, after.style.avoid],
    ...GLOSSARY_KEYS.map((key): [string, unknown, unknown] => [
      `glossary.${key}`,
      before.glossary[key],
      after.glossary[key],
    ]),
    ["checkRules", before.checkRules, after.checkRules],
    ["autoGlossary", before.autoGlossary, after.autoGlossary],
  ];
  return entries.flatMap(([field, b, a]) => {
    const beforeText = JSON.stringify(b, null, 1);
    const afterText = JSON.stringify(a, null, 1);
    return beforeText === afterText ? [] : [{ field, before: beforeText, after: afterText }];
  });
}
