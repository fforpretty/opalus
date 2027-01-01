# Virelai v0.8.6 Early Access (Windows x64)

**Installer:** `Virelai_0.8.6_x64-setup.exe`  
**Compared to:** v0.8.5

## Highlights

- **Inline continuation** — `Alt+W` manual continuation is always on; optional full-auto after caret pause; Tab accepts the full ghost and can chain the next segment; soft-fail empty/echo replies; trim token-limit stubs after a sentence end.
- **Story & knowledge context** — Inline completion can use chapter-linked story/knowledge summaries (already landed mid-cycle; kept in this release bundle).
- **Writing rail** — Related-knowledge panel layout cleanup; shell titled writing aids; chapter status strip removed from the rail header.
- **DeepSeek ASR** — Cloud dictation on `api.deepseek.com` uses official `/v1/tools/asr` (WAV capture already matches).
- **Marketing site** — Fix UTF-8 mojibake on the Chinese homepage introduced in v0.8.5.

## Install

1. Download **`Virelai_0.8.6_x64-setup.exe`** from this Release.
2. Run the installer. Unsigned Authenticode: if SmartScreen appears, use **More info → Run anyway** only if you trust this official Release.

## Notes

- Still Early Access: no Authenticode code signing (SmartScreen may warn).

---

# Virelai v0.8.6 Early Access（简体中文）

**安装包：** `Virelai_0.8.6_x64-setup.exe`  
**相对版本：** v0.8.5

## 主要更新

- **智能续写** — `Alt+W` 手动续写常开；可选全自动停笔建议；Tab 接受整段灰字并可接下一段；空回声软失败；裁掉句号后的截断残片。
- **故事与知识上下文** — 续写可使用章节关联的故事/知识摘要（本周期已合入，随本版一并发布）。
- **写作侧栏** — 相关知识面板布局整理；侧栏改为正文辅助分区；去掉顶部「状态：草稿」条。
- **DeepSeek 语音** — `api.deepseek.com` 云端听写改走官方 `/v1/tools/asr`。
- **官网** — 修复 v0.8.5 中文首页 UTF-8 乱码。

## 安装

1. 从本 Release 下载 **`Virelai_0.8.6_x64-setup.exe`**。
2. 运行安装程序。未做 Authenticode 签名：若出现 SmartScreen，确认来自此官方 Release 后可选 **更多信息 → 仍要运行**。

## 说明

- 仍为 Early Access：无 Authenticode 签名（可能触发 SmartScreen）。
