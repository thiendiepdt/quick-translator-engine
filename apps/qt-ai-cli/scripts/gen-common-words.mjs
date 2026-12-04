// Sinh crates/qt-ai-core/data/common-words.txt (và very-common-words.txt) từ QT2025/Resources/idf.txt (IDF của jieba): từ Hán 2–4 chữ có
// IDF < 9,5 là từ thường (一个, 经济, 值班…), không đưa vào gợi ý thuật ngữ lặp (term_hints.rs). Thuật ngữ riêng
// (规培, 玉简) không có trong bảng hoặc IDF cao. Chạy: node apps/qt-ai-cli/scripts/gen-common-words.mjs
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const repo = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../..");
const words = [];
// IDF < 7: từ rất thường (当然, 准备, 发生) — bộ quét thuật ngữ dịch nhiều kiểu (term_drift.rs) bỏ qua vì dịch theo
// câu là đúng; vẫn xét từ thường vừa (王后, 侍女) vì hay bị trôi giữa các lượt dịch.
const veryCommon = [];
for (const line of fs.readFileSync(path.join(repo, "QT2025/Resources/idf.txt"), "utf8").split(/\r?\n/)) {
  const [word, idf] = line.trim().split(/\s+/);
  if (!word || !/^\p{Script=Han}{2,4}$/u.test(word)) continue;
  if (Number(idf) < 9.5) words.push(word);
  if (Number(idf) < 7) veryCommon.push(word);
}
words.sort();
veryCommon.sort();
fs.writeFileSync(path.join(repo, "crates/qt-ai-core/data/common-words.txt"), words.join("\n") + "\n");
fs.writeFileSync(path.join(repo, "crates/qt-ai-core/data/very-common-words.txt"), veryCommon.join("\n") + "\n");
console.log(`Đã ghi ${words.length} từ thường, ${veryCommon.length} từ rất thường`);
