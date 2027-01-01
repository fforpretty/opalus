# Virelai — Release Notes

> Brand note: the product is **Virelai** (formerly OPALUS). From **v0.8.0**, technical identity is `com.virelai.app` (ADR-049, breaking; no migration). Historical installer filenames below keep their original `OPALUS_*` / early `Virelai_*` names.

## v0.8.6 Early Access (Windows x64)

**Installer:** `Virelai_0.8.6_x64-setup.exe`  
**Compared to:** v0.8.5

### Highlights

- **Inline continuation** — `Alt+W` manual continuation is always on; optional full-auto after caret pause; Tab accepts the full ghost and can chain the next segment; soft-fail empty/echo replies; trim token-limit stubs after a sentence end.
- **Story & knowledge context** — Inline completion can use chapter-linked story/knowledge summaries (already landed mid-cycle; kept in this release bundle).
- **Writing rail** — Related-knowledge panel layout cleanup; shell titled writing aids; chapter status strip removed from the rail header.
- **DeepSeek ASR** — Cloud dictation on `api.deepseek.com` uses official `/v1/tools/asr` (WAV capture already matches).
- **Marketing site** — Fix UTF-8 mojibake on the Chinese homepage introduced in v0.8.5.

### Install

1. Download **`Virelai_0.8.6_x64-setup.exe`** from this Release.
2. Run the installer. Unsigned Authenticode: if SmartScreen appears, use **More info → Run anyway** only if you trust this official Release.

### Notes

- Still Early Access: no Authenticode code signing (SmartScreen may warn).

---

## v0.8.6 Early Access（简体中文）

**安装包：** `Virelai_0.8.6_x64-setup.exe`  
**相对版本：** v0.8.5

### 主要更新

- **智能续写** — `Alt+W` 手动续写常开；可选全自动停笔建议；Tab 接受整段灰字并可接下一段；空回声软失败；裁掉句号后的截断残片。
- **故事与知识上下文** — 续写可使用章节关联的故事/知识摘要（本周期已合入，随本版一并发布）。
- **写作侧栏** — 相关知识面板布局整理；侧栏改为正文辅助分区；去掉顶部「状态：草稿」条。
- **DeepSeek 语音** — `api.deepseek.com` 云端听写改走官方 `/v1/tools/asr`。
- **官网** — 修复 v0.8.5 中文首页 UTF-8 乱码。

### 安装

1. 从本 Release 下载 **`Virelai_0.8.6_x64-setup.exe`**。
2. 运行安装程序。未做 Authenticode 签名：若出现 SmartScreen，确认来自此官方 Release 后可选 **更多信息 → 仍要运行**。

### 说明

- 仍为 Early Access：无 Authenticode 签名（可能触发 SmartScreen）。

---

## v0.8.5 Early Access (Windows x64)

**Installer:** `Virelai_0.8.5_x64-setup.exe`  
**Compared to:** v0.8.4

### Highlights

- **Manuscript export** — Outline export dialog (scope + PDF / Word), with more readable PDF/DOCX assembly.
- **Voice dictation** — Mic in chapter editor and Agent; cloud via your AI Provider (`/v1/audio/transcriptions`), or optional on-device **whisper.cpp** (download runtime to AppData). Phrase-by-phrase insert on pause.
- **Marketing site** — Layout refresh and updated gallery screenshots.

### Install

1. Download **`Virelai_0.8.5_x64-setup.exe`** from this Release.
2. Run the installer. Unsigned Authenticode: if SmartScreen appears, use **More info → Run anyway** only if you trust this official Release.

### Notes

- Still Early Access: no Authenticode code signing (SmartScreen may warn).
- Local whisper binaries/models are **not** in the installer; download on demand under Settings → AI & Agent.

---

## v0.8.5 Early Access（简体中文）

**安装包：** `Virelai_0.8.5_x64-setup.exe`  
**相对版本：** v0.8.4

### 主要更新

- **文稿导出** — 大纲导出对话框（范围 + PDF / Word），PDF/DOCX 可读性改进。
- **语音听写** — 章节编辑器与 Agent 麦克风；云端走你的 AI Provider（`/v1/audio/transcriptions`），或可选本机 **whisper.cpp**（运行时下载到 AppData）。停顿时按句插入。
- **官网** — 版式刷新与截图更新。

### 安装

1. 从本 Release 下载 **`Virelai_0.8.5_x64-setup.exe`**。
2. 运行安装程序。未做 Authenticode 签名：若出现 SmartScreen，确认来自此官方 Release 后可选 **更多信息 → 仍要运行**。

### 说明

- 仍为 Early Access：无 Authenticode 签名（可能触发 SmartScreen）。
- 本地 whisper 程序与模型**不**打进安装包；在「设置 → AI 与 Agent」按需下载。

---

## v0.8.4 Early Access (Windows x64)

**Installer:** `Virelai_0.8.4_x64-setup.exe`  
**Compared to:** v0.8.0

### Highlights

- **Manuscript stages** — Save whole-manuscript snapshots; branch, switch, compare, and chapter-pick merge (ADR-050). Writing rail: Outline | Stages.
- **Writing format** — New projects choose **Book** or **Web serial** (immutable afterward).
- **Backup / Restore** — One Settings → Data row; optional encryption on export; restore accepts `.sqlite` / `.db` / `.vlbackup`.
- **Stage UX** — Git-style timeline (newest on top), distinct branch colors, pending-branch hint before first save, keep Stages tab and chapter selection across switch.

### Install

1. Download **`Virelai_0.8.4_x64-setup.exe`** from this Release.
2. Run the installer. Unsigned Authenticode: if SmartScreen appears, use **More info → Run anyway** only if you trust this official Release.

### Notes

- Still Early Access: no Authenticode code signing (SmartScreen may warn).
- Technical identity remains `com.virelai.app` (same as v0.8.0).

---

## v0.8.4 Early Access（简体中文）

**安装包：** `Virelai_0.8.4_x64-setup.exe`  
**相对版本：** v0.8.0

### 主要更新

- **文稿阶段** — 整稿快照；分叉、切换、对比、按章并入（ADR-050）。写作侧栏：大纲 | 阶段。
- **写作格式** — 新建项目可选 **成书** 或 **网络连载**（创建后不可改）。
- **备份 / 恢复** — 设置 → 数据合并为一行；导出可选加密；恢复支持 `.sqlite` / `.db` / `.vlbackup`。
- **阶段体验** — 类 git 时间线（新在上）、分支配色、未保存分叉提示；切换阶段保留「阶段」页签与章节选中。

### 安装

1. 从本 Release 下载 **`Virelai_0.8.4_x64-setup.exe`**。
2. 运行安装程序。未做 Authenticode 签名：若出现 SmartScreen，确认来自此官方 Release 后可选 **更多信息 → 仍要运行**。

### 说明

- 仍为 Early Access：无 Authenticode 签名（可能触发 SmartScreen）。
- 技术身份仍为 `com.virelai.app`（与 v0.8.0 相同）。

---

## v0.8.0 Early Access (Windows x64)

**Installer:** `Virelai_0.8.0_x64-setup.exe`  
**Compared to:** v0.7.9

### Highlights

- **Breaking technical identity** — Tauri id / AppData `com.virelai.app`, database `virelai.sqlite`, keyring `com.virelai.app.*`, media scheme `virelai-media://`, encrypted backups `.vlbackup` / magic `VLBK` (ADR-049). **No migration** from `com.opalus.app` / `.opbackup`.
- **Package rename** — npm/Cargo package `virelai`, binary `virelai.exe`, brand assets `virelai-mark*`.
- **Domain kept** — [opalus.ink](https://opalus.ink); updater signing keys not rotated.

### Install

1. Uninstall any prior OPALUS/Virelai build if present; optionally delete `%APPDATA%\com.opalus.app` and related LocalAppData / Credential Manager leftovers.
2. Download **`Virelai_0.8.0_x64-setup.exe`** from this Release.
3. Run the installer. Unsigned Authenticode: if SmartScreen appears, use **More info → Run anyway** only if you trust this official Release.

### Notes

- Still Early Access: no Authenticode code signing (SmartScreen may warn).
- Pre-0.8.0 databases, media URIs, and `.opbackup` packages are **not** opened by this build.

---

## v0.8.0 Early Access（简体中文）

**安装包：** `Virelai_0.8.0_x64-setup.exe`  
**相对版本：** v0.7.9

### 主要更新

- **破坏性技术身份更名** — AppData `com.virelai.app`、数据库 `virelai.sqlite`、凭据 `com.virelai.app.*`、媒体 `virelai-media://`、加密备份 `.vlbackup`/`VLBK`（ADR-049）。**不提供**从 `com.opalus.app` / `.opbackup` 的迁移。
- **包名更名** — npm/Cargo `virelai`，二进制 `virelai.exe`，品牌资源 `virelai-mark*`。
- **域名保留** — [opalus.ink](https://opalus.ink)；更新签名密钥不轮换。

### 安装

1. 如有旧版 OPALUS/Virelai，请先卸载；可选删除 `%APPDATA%\com.opalus.app` 及相关 LocalAppData / 凭据项。
2. 从本 Release 下载 **`Virelai_0.8.0_x64-setup.exe`**。
3. 运行安装程序。未做 Authenticode 签名：若出现 SmartScreen，确认来自此官方 Release 后可选 **更多信息 → 仍要运行**。

### 说明

- 仍为 Early Access：无 Authenticode 签名（可能触发 SmartScreen）。
- 本版本**不会**打开 0.8.0 之前的数据库、媒体 URI 或 `.opbackup` 包。

---

## v0.7.9 Early Access (Windows x64)

**Installer:** `Virelai_0.7.9_x64-setup.exe`  
**Compared to:** v0.7.8

### Highlights

- **Product rebrand** — User-facing name is **Virelai** (window title, About, tray, installer display name, docs, site).
- **Single official repository** — Source, Issues, and GitHub Releases all live at [fforpretty/virelai](https://github.com/fforpretty/virelai). The separate Releases-only repo is retired.
- **Upgrade-safe identity** — AppData / database / keyring / `opalus-media://` / `.opbackup` markers stayed on `com.opalus.app` so existing user data continued to work.
- **GPL-3.0-only** — Application source remains open source; brand marks stay studio-reserved. Domain [opalus.ink](https://opalus.ink) is kept.

### Install

1. Download **`Virelai_0.7.9_x64-setup.exe`** from this Release.
2. Run the installer. Unsigned Authenticode: if SmartScreen appears, use **More info → Run anyway** only if you trust this official Release.
3. WebView2 is required; first install may need network if WebView2 is missing.

### Notes

- Still Early Access: no Authenticode code signing (SmartScreen may warn).
- **Virelai does not provide real-time cloud sync.**
- In-app updates use `latest.json` on this repository’s Releases.

---

## v0.7.9 Early Access（简体中文）

**安装包：** `Virelai_0.7.9_x64-setup.exe`  
**相对版本：** v0.7.8

### 主要更新

- **产品更名** — 面向用户的名称为 **Virelai**（窗口标题、关于、托盘、安装包显示名、文档与官网）。
- **单一正式仓库** — 源码、Issues 与 GitHub Releases 均在 [fforpretty/virelai](https://github.com/fforpretty/virelai)；独立发行仓已退役。
- **升级兼容** — AppData / 数据库 / 凭据库 / `opalus-media://` / `.opbackup` 等仍使用 `com.opalus.app`，已有用户数据可继续使用。
- **GPL-3.0-only** — 应用源码开源；品牌资产仍由工作室保留。域名 [opalus.ink](https://opalus.ink) 保留。

### 安装

1. 从本 Release 下载 **`Virelai_0.7.9_x64-setup.exe`**。
2. 运行安装程序。未做 Authenticode 签名：若出现 SmartScreen，确认来自此官方 Release 后可选 **更多信息 → 仍要运行**。
3. 需要 WebView2；若本机没有，首次安装可能需联网下载。

### 说明

- 仍为 Early Access：无 Authenticode 签名（可能触发 SmartScreen）。
- **Virelai 不提供实时云同步。**
- 应用内更新使用本仓库 Releases 上的 `latest.json`。

---

## v0.7.8 Early Access (Windows x64)

**Installer:** `OPALUS_0.7.8_x64-setup.exe`  
**Compared to:** v0.7.5

### Highlights

- **Chapter illustrations** — Insert PNG / JPEG / WebP / GIF into chapter bodies (toolbar, paste, or drag); stored in SQLite as `virelai-media://` refs and included in backup/restore; PDF export embeds them when available.
- **Image context actions** — Right-click a chapter figure to export or delete; right-click menus hide unavailable actions.
- **Agent vision** — Paste or attach up to three images in the Agent composer for analysis (Provider must support vision); images show in the chat bubble and can be exported via right-click.
- **Agent attach & knowledge extract** — Single paperclip control for attachments; chapter links stay editable/openable; Agent fills empty knowledge entry summaries when needed.
- **Agent rewind** — Rewind limited to the last five turns; attached images restore with rewind; rewind notices no longer overlap the transcript.
- **Settings polish** — Removed the redundant “enabled” flash tip on AI provider cards; cleaner composer tool layout.
- **Distribution docs** — Direct download via site / GitHub Releases only (not app stores); brand marks are unregistered identity assets (no ® claim).

### Install

1. Download **`OPALUS_0.7.8_x64-setup.exe`** from this Release.
2. Run the installer. Unsigned build: if SmartScreen appears, use **More info → Run anyway** only if you trust this official Release.
3. WebView2 is required; first install may need network if WebView2 is missing.

### Notes

- Still Early Access: no Authenticode code signing (SmartScreen may warn).
- **Virelai does not provide real-time cloud sync.** You may save encrypted backup packages to your own Google Drive and restore them when needed.
- In-app updates work when `latest.json` is published with the Release.
- Deleting a chapter illustration removes it from the editor (undoable) but does not yet garbage-collect the database BLOB.

---

## v0.7.8 Early Access（简体中文）

**安装包：** `OPALUS_0.7.8_x64-setup.exe`  
**相对版本：** v0.7.5

### 主要更新

- **正文插图** — 章节可插入 PNG / JPEG / WebP / GIF（工具栏、粘贴或拖拽）；以 `virelai-media://` 存入 SQLite 并随备份/恢复带走；PDF 导出在可用时嵌入。
- **图片右键操作** — 正文插图可导出或删除；不可用的右键菜单项不再显示。
- **Agent 识图** — 聊天可粘贴/附加最多 3 张图做分析（需 Provider 支持视觉）；图片显示在气泡内，并可右键导出。
- **Agent 挂载与知识提取** — 附件合并为单一回形针控件；章节链接可编辑/打开；摘要为空时 Agent 会补全知识条目内容。
- **Agent 回溯** — 仅最近五轮可回溯；回溯会恢复附件图片；提示不再遮挡会话记录。
- **设置与交互打磨** — 去掉 AI 提供商卡片多余的「已启用」闪提示；输入栏工具布局更整齐。
- **分发说明** — 仅官网 / GitHub Releases 直接下载（不上应用商店）；品牌标识为未注册的产品形象资产（不宣称 ®）。

### 安装

1. 从本 Release 下载 **`OPALUS_0.7.8_x64-setup.exe`**。
2. 运行安装程序。未签名：若出现 SmartScreen，仅在确认来自本仓库官方 Release 时选择 **更多信息 → 仍要运行**。
3. 需要 WebView2；若本机没有，首次安装可能需联网下载。

### 说明

- 仍为 Early Access：无 Authenticode 代码签名（SmartScreen 可能提示）。
- **Virelai 不提供实时云同步。** 你可以选择将加密备份包保存到自己的 Google Drive，并在需要时恢复。
- 在 Release 附带 `latest.json` 时可应用内更新。
- 从正文删除插图可撤销，但目前不会回收数据库中的图片 BLOB。

---

## v0.7.5 Early Access (Windows x64)

**Installer:** `OPALUS_0.7.5_x64-setup.exe`  
**Compared to:** v0.7.0

### Highlights

- **Scratch notes & story briefs** — Docked workspace panel for freeform notes and a four-kernel brief (desire, forcing event, midpoint, ending with cost); included in database backup/restore.
- **Agent context from modules** — Attach chapters, knowledge, scratch notes, or briefs from those surfaces; Agent can list/read notes and briefs (read-only).
- **Summarize brief → scratch** — One click turns a filled brief into a scratch note.
- **Writing outline** — TOC regenerate lives on the outline row; attach-to-Agent sits beside the chapter title.
- **Import & Agent–Simulation** — Independent-chapter import paths and Agent↔Simulation bridge polish from the post-0.7.0 line.

### Install

1. Download **`OPALUS_0.7.5_x64-setup.exe`** from this Release.
2. Run the installer. Unsigned build: if SmartScreen appears, use **More info → Run anyway** only if you trust this official Release.
3. WebView2 is required; first install may need network if WebView2 is missing.

### Notes

- Still Early Access: no Authenticode code signing (SmartScreen may warn).
- **Virelai does not provide real-time cloud sync.** You may save encrypted backup packages to your own Google Drive and restore them when needed.
- In-app updates work when `latest.json` is published with the Release.

---

## v0.7.5 Early Access（简体中文）

**安装包：** `OPALUS_0.7.5_x64-setup.exe`  
**相对版本：** v0.7.0

### 主要更新

- **随记与简纲** — 工作区级侧栏：自由随记 + 四核简纲（欲望、迫使事件、中点翻转、带代价结局）；纳入数据库备份/恢复。
- **模块挂到 Agent** — 在写作/知识/随记/简纲处挂引用；Agent 可列举与阅读随记、简纲（只读）。
- **简纲总结成随记** — 一键把已填四核整理为一条随记。
- **写作大纲** — 「从正文重新生成」目录放到大纲行操作；挂到 Agent 紧挨章节标题。
- **导入与 Agent–演绎** — 独立章节导入，以及 0.7.0 之后的 Agent↔演绎桥接打磨。

### 安装

1. 从本 Release 下载 **`OPALUS_0.7.5_x64-setup.exe`**。
2. 运行安装程序。未签名：若出现 SmartScreen，仅在确认来自本仓库官方 Release 时选择 **更多信息 → 仍要运行**。
3. 需要 WebView2；若本机没有，首次安装可能需联网下载。

### 说明

- 仍为 Early Access：无 Authenticode 代码签名（SmartScreen 可能提示）。
- **Virelai 不提供实时云同步。** 你可以选择将加密备份包保存到自己的 Google Drive，并在需要时恢复。
- 在 Release 附带 `latest.json` 时可应用内更新。

---

## v0.7.0 Early Access (Windows x64)

**Installer:** `OPALUS_0.7.0_x64-setup.exe`  
**Compared to:** v0.6.1

### Highlights

- **Independent chapters** — Body chapters no longer require a volume; create and relocate chapters as free roots in the outline.
- **Front/back custom pages** — Add user-titled pages in front/back matter alongside built-in roles (title page, TOC, appendix, …).
- **Editor typography** — Chapter body font presets (serif/sans/song/kai/hei), size and line spacing, plus import of `.ttf` / `.otf` / `.woff` / `.woff2`.
- **Settings search** — Find settings by keyword from the Settings sidebar.
- **Agent writing tools** — Optional `volume_id` on create, `list_volumes` / `create_volume`, structure fields on list/get, `relocate_chapter`, `regenerate_toc`; project first-chapter seeding matches the writing outline.
- **Outline polish** — Section export for body/volume/front/back, UI font size in Settings, and related writing UX fixes.

### Install

1. Download **`OPALUS_0.7.0_x64-setup.exe`** from this Release.
2. Run the installer. Unsigned build: if SmartScreen appears, use **More info → Run anyway** only if you trust this official Release.
3. WebView2 is required; first install may need network if WebView2 is missing.

### Notes

- Still Early Access: no Authenticode code signing (SmartScreen may warn).
- **Virelai does not provide real-time cloud sync.** You may save encrypted backup packages to your own Google Drive and restore them when needed.
- In-app updates work when `latest.json` is published with the Release.

---

## v0.7.0 Early Access（简体中文）

**安装包：** `OPALUS_0.7.0_x64-setup.exe`  
**相对版本：** v0.6.1

### 主要更新

- **独立章节** — 正文不必先建卷；可在大纲中创建/搬迁为独立根章节。
- **前置/后置自定义页** — 除扉页、目录、附录等角色页外，可添加自定义标题页。
- **正文字体** — 章节字体预设（衬线/无衬线/宋/楷/黑）、字号与行距，并支持导入 `.ttf` / `.otf` / `.woff` / `.woff2`。
- **设置搜索** — 在设置侧栏按关键词查找选项。
- **Agent 写作工具** — 建章可选 `volume_id`，新增列卷/建卷、结构字段、搬迁与重建目录；建项目首章与写作大纲一致。
- **大纲体验** — 正文/卷/前/后导出、界面字号，以及其他写作相关打磨。

### 安装

1. 从本 Release 下载 **`OPALUS_0.7.0_x64-setup.exe`**。
2. 运行安装程序。未签名：若出现 SmartScreen，仅在确认来自本仓库官方 Release 时选择 **更多信息 → 仍要运行**。
3. 需要 WebView2；若本机没有，首次安装可能需联网下载。

### 说明

- 仍为 Early Access：无 Authenticode 代码签名（SmartScreen 可能提示）。
- **Virelai 不提供实时云同步。** 你可以选择将加密备份包保存到自己的 Google Drive，并在需要时恢复。
- 在 Release 附带 `latest.json` 时可应用内更新。

---

## v0.6.1 Early Access (Windows x64)

**Installer:** `OPALUS_0.6.1_x64-setup.exe`  
**Compared to:** v0.6.0

### Highlights

- **In-app updates** — Optional check on startup or from Settings → About; confirm before download/install. Packages are ed25519-verified against GitHub Releases (`latest.json`).
- **Close to system tray** — Optional setting: window × hides Virelai to the notification area. Restore from the tray icon; quit from the tray menu or by turning the setting off and closing again.
- **Active | Archived toggles** — Writing, Knowledge, and Simulation lists use exclusive Active/Archived scope buttons instead of a mixed checkbox.

### Install

1. Download **`OPALUS_0.6.1_x64-setup.exe`** from this Release.
2. Run the installer. Unsigned build: if SmartScreen appears, use **More info → Run anyway** only if you trust this official Release.
3. WebView2 is required; first install may need network if WebView2 is missing.

### Notes

- Still Early Access: no Authenticode code signing (SmartScreen may warn).
- **Virelai does not provide real-time cloud sync.** You may save encrypted backup packages to your own Google Drive and restore them when needed.
- First updater-capable install may need a manual setup once; later versions can update in-app when `latest.json` is published with the Release.

---

## v0.6.1 Early Access（简体中文）

**安装包：** `OPALUS_0.6.1_x64-setup.exe`  
**相对版本：** v0.6.0

### 主要更新

- **应用内更新** — 可在启动时或 设置 → 关于 检查更新；下载安装前需确认。安装包经 ed25519 校验（GitHub Releases 的 `latest.json`）。
- **关闭时收到托盘** — 可选：点窗口 × 隐藏到系统托盘。点托盘图标恢复；退出用托盘菜单，或关掉该开关后再关闭窗口。
- **进行中 | 已归档切换** — 写作 / 知识库 / 演绎列表改为互斥的「进行中 / 已归档」切换，不再混用勾选。

### 安装

1. 从本 Release 下载 **`OPALUS_0.6.1_x64-setup.exe`**。
2. 运行安装程序。未签名：若出现 SmartScreen，仅在确认来自本仓库官方 Release 时选择 **更多信息 → 仍要运行**。
3. 需要 WebView2；若本机没有，首次安装可能需联网下载。

### 说明

- 仍为 Early Access：无 Authenticode 代码签名（SmartScreen 可能提示）。
- **Virelai 不提供实时云同步。** 你可以选择将加密备份包保存到自己的 Google Drive，并在需要时恢复。
- 首次具备更新能力的安装可能需手动装一次；之后在 Release 附带 `latest.json` 时可应用内更新。

---

## v0.6.0 Early Access (Windows x64)

**Installer:** `OPALUS_0.6.0_x64-setup.exe`  
**Compared to:** v0.5.6

### Highlights

- **Story Simulation (Beta)** — New sidebar workspace for **Roleplay** and **Scene Simulation**: cast from Knowledge, director notes, archive/unarchive, and **Regenerate / Continue / Edit & Resend** on the latest turn (with recoverable reply versions).
- **Scene Simulation** — Scene brief and settings; the model narrates the scene while you steer as writer/director (not as an in-scene avatar).
- **Session memory** — Confirmed memories for Roleplay and Scene (manual or Auto/Hybrid AI extraction). Memories follow the **active** reply timeline; Hybrid keeps candidates for review.
- **Story length (Scene)** — Short / Medium / Long with hard caps on generated scene text (~8k / ~25k / ~60k), plus **Unlimited** (no hard stop). At the cap, Send/Continue are blocked; Raise tier, Regenerate, or Edit & Resend remain available. Roleplay ignores length caps.
- **Roleplay player identity** — Optional **My identity** card (hand-write or import from Knowledge). Session-only snapshot; the model must not portray you. Scene stays director/observer only.
- **Stop aborts mid-flight** — Cancel stops the in-progress provider request and marks the turn cancelled (no waiting for a full reply).
- **Knowledge Library** — Cross-project read catalog; Simulation cast can snapshot characters from any project (edits stay in the source project).

### Install

1. Download **`OPALUS_0.6.0_x64-setup.exe`** from this Release.
2. Run the installer. Unsigned build: if SmartScreen appears, use **More info → Run anyway** only if you trust this official Release.
3. WebView2 is required; first install may need network if WebView2 is missing.

### Notes

- Still Early Access: no code signing, no auto-updater, no full cloud sync (Drive backup is opt-in, encrypted packages only).
- Story Simulation is marked **Beta** in the nav; Interactive Story remains reserved.
- Simulation needs a configured AI provider (same as Agent).
- Full behavior: [`USER_GUIDE.md`](./USER_GUIDE.md) · gaps: [`LIMITATIONS.md`](./LIMITATIONS.md) · help: [`TROUBLESHOOTING.md`](./TROUBLESHOOTING.md)

---

## v0.6.0 Early Access（简体中文）

**安装包：** `OPALUS_0.6.0_x64-setup.exe`  
**相对版本：** v0.5.6

### 主要更新

- **故事演绎（Beta）** — 侧栏新工作区，支持**角色扮演**与**场景演绎**：从知识库选角、导演备注、归档/取消归档，以及对最新回合的**重新生成 / 续写 / 编辑并重发**（可切换回复版本）。
- **场景演绎** — 场景简述与设定；模型推进场面，你以作者/导演方式介入（不以场内化身出演）。
- **会话记忆** — 角色扮演与场景共用确认记忆（可手写，或自动/混合由 AI 抽取）。记忆跟随**当前有效**回复时间线；混合模式提供待审候选。
- **剧情长度（场景）** — 短/中/长对生成正文设硬上限（约 8k / 25k / 60k），另有**不限篇幅**（无硬停）。到上限后不可发送/续写，仍可调高档位或重生成/编辑。角色扮演不受篇幅上限约束。
- **角色扮演·我的身份** — 可选身份卡（手写或从知识库导入）。仅作用于本会话快照；模型不得代你发言/行动。场景模式仍为导演/旁观。
- **可中止的停止** — 「停止」会中断进行中的模型请求并标记该回合为已取消（无需等完整回复）。
- **知识库总览（Library）** — 跨项目只读目录；演绎可从任意项目快照角色（写入仍在原项目）。

### 安装

1. 从本 Release 下载 **`OPALUS_0.6.0_x64-setup.exe`**。
2. 运行安装程序。未签名：若出现 SmartScreen，仅在确认来自本仓库官方 Release 时选择 **更多信息 → 仍要运行**。
3. 需要 WebView2；若本机没有，首次安装可能需联网下载。

### 说明

- 仍为 Early Access：无代码签名、无自动更新、无完整云同步（Drive 云备份为可选，且仅加密包）。
- 侧栏「演绎」带 **Beta** 标记；互动故事仍未开放。
- 演绎需配置 AI 服务（与 Agent 相同）。
- 完整说明：[`USER_GUIDE.md`](./USER_GUIDE.md) · 限制：[`LIMITATIONS.md`](./LIMITATIONS.md) · 排障：[`TROUBLESHOOTING.md`](./TROUBLESHOOTING.md)

---

## v0.5.6 Early Access (Windows x64)

**Installer:** `OPALUS_0.5.6_x64-setup.exe`  
**Compared to:** v0.5.5

### Highlights

- **Settings polish** — Data, AI, and Account panels use a clearer row layout with shorter, user-facing copy (no developer/ops wording in the UI).
- **Account forms** — Sign-in / sign-up / reset / change-password screens are tighter and consistent with the rest of Settings.
- **Email confirm → sign-in** — After leaving to verify email in the browser, returning to Virelai opens the sign-in form with the email filled in.
- **Delete account (RPC)** — In-app delete calls the project SQL RPC (`docs/ops/supabase_delete_own_account.sql`) instead of a GoTrue admin-only endpoint, so self-delete works with the publishable key.

### Install

1. Download **`OPALUS_0.5.6_x64-setup.exe`** from this Release.
2. Run the installer. Unsigned build: if SmartScreen appears, use **More info → Run anyway** only if you trust this official Release.
3. WebView2 is required; first install may need network if WebView2 is missing.

### Notes

- Still Early Access: no code signing, no auto-updater, no full cloud sync (Drive backup is opt-in, encrypted packages only).
- Delete account requires the SQL RPC to be installed once on the Auth project.
- Google Drive cloud backup in **Testing** OAuth mode still needs Test users added in Google Cloud Console (or publish the OAuth app).
- Full behavior: [`USER_GUIDE.md`](./USER_GUIDE.md) · gaps: [`LIMITATIONS.md`](./LIMITATIONS.md) · help: [`TROUBLESHOOTING.md`](./TROUBLESHOOTING.md)

---

## v0.5.6 Early Access（简体中文）

**安装包：** `OPALUS_0.5.6_x64-setup.exe`  
**相对版本：** v0.5.5

### 主要更新

- **设置页整理** — 数据、AI、账号分区改为更清晰的行布局，文案更短、面向用户（界面不再出现开发/运维口吻）。
- **账号表单** — 登录 / 注册 / 重置 / 改密与设置页风格一致。
- **邮箱验证后回登录** — 在浏览器完成验证后回到 Virelai，会自动进入登录页并预填邮箱。
- **注销账号（RPC）** — 应用内注销改为调用项目 SQL RPC（`docs/ops/supabase_delete_own_account.sql`），公开密钥即可自助注销。

### 安装

1. 从本 Release 下载 **`OPALUS_0.5.6_x64-setup.exe`**。
2. 运行安装程序。未签名：若出现 SmartScreen，仅在确认来自本仓库官方 Release 时选择 **更多信息 → 仍要运行**。
3. 需要 WebView2；若本机没有，首次安装可能需联网下载。

### 说明

- 仍为 Early Access：无代码签名、无自动更新、无完整云同步（Drive 云备份为可选，且仅加密包）。
- 注销账号需在 Auth 项目中一次性执行上述 SQL RPC。
- Google Drive 云备份若 OAuth 仍为 Testing，仍需在 Google Cloud 控制台添加 Test users（或将应用发布到 Production）。
- 完整说明：[`USER_GUIDE.md`](./USER_GUIDE.md) · 限制：[`LIMITATIONS.md`](./LIMITATIONS.md) · 排障：[`TROUBLESHOOTING.md`](./TROUBLESHOOTING.md)

---

## v0.5.5 Early Access (Windows x64)

**Installer:** `OPALUS_0.5.5_x64-setup.exe`  
**Compared to:** v0.5.3

### Highlights

- **Delete account** — Settings → Account can permanently delete the Virelai account on the server (with confirmation) so the same email can be registered again. Local writing data is not deleted; Google Drive authorization for that account is cleared. Requires the project SQL RPC in [`docs/ops/supabase_delete_own_account.sql`](../ops/supabase_delete_own_account.sql) (Auth has no self-serve delete with the publishable key).
- **Email confirmation landing** — Static confirm-success page under `site/` for hosting at the product domain (e.g. `https://opalus.ink`) so verification redirects are no longer a blank page.

### Install

1. Download **`OPALUS_0.5.5_x64-setup.exe`** from this Release.
2. Run the installer. Unsigned build: if SmartScreen appears, use **More info → Run anyway** only if you trust this official Release.
3. WebView2 is required; first install may need network if WebView2 is missing.

### Notes

- Still Early Access: no code signing, no auto-updater, no full cloud sync (Drive backup is opt-in, encrypted packages only).
- Account email delivery and the confirm landing URL depend on your Auth / SMTP / Site URL configuration.
- Full behavior: [`USER_GUIDE.md`](./USER_GUIDE.md) · gaps: [`LIMITATIONS.md`](./LIMITATIONS.md) · help: [`TROUBLESHOOTING.md`](./TROUBLESHOOTING.md)

---

## v0.5.5 Early Access（简体中文）

**安装包：** `OPALUS_0.5.5_x64-setup.exe`  
**相对版本：** v0.5.3

### 主要更新

- **注销账号** — 设置 → 账号可在确认后永久删除服务器上的 Virelai 账号，便于用同一邮箱重新注册。本机写作数据不会删除；该账号的 Google Drive 授权会被清除。需先在项目执行 [`docs/ops/supabase_delete_own_account.sql`](../ops/supabase_delete_own_account.sql)（公开密钥无法直接调用 Auth 管理删除接口）。
- **邮箱确认落地页** — 仓库 `site/` 提供确认成功静态页，可托管到产品域名（如 `https://opalus.ink`），避免验证跳转落在空白页。

### 安装

1. 从本 Release 下载 **`OPALUS_0.5.5_x64-setup.exe`**。
2. 运行安装程序。未签名：若出现 SmartScreen，仅在确认来自本仓库官方 Release 时选择 **更多信息 → 仍要运行**。
3. 需要 WebView2；若本机没有，首次安装可能需联网下载。

### 说明

- 仍为 Early Access：无代码签名、无自动更新、无完整云同步（Drive 云备份为可选，且仅加密包）。
- 账号邮件送达与确认落地页地址取决于你的 Auth / SMTP / Site URL 配置。
- 完整说明：[`USER_GUIDE.md`](./USER_GUIDE.md) · 限制：[`LIMITATIONS.md`](./LIMITATIONS.md) · 排障：[`TROUBLESHOOTING.md`](./TROUBLESHOOTING.md)

---

## v0.5.3 Early Access (Windows x64)

**Installer:** `OPALUS_0.5.3_x64-setup.exe`  
**Compared to:** v0.5.0

### Highlights

- **Encrypted local backup** — Settings → Data can export/import password-protected `.vlbackup` packages (Argon2id + XChaCha20-Poly1305). Lost passwords cannot be recovered.
- **Google Drive cloud backup** — After signing in to Virelai and authorizing Google (Desktop OAuth + PKCE), upload and restore encrypted backups to your own Drive. Plaintext SQLite is never uploaded. Uses the Windows system proxy when configured.
- **Build config** — Optional `VIRELAI_GOOGLE_OAUTH_CLIENT_ID` / `VIRELAI_GOOGLE_OAUTH_CLIENT_SECRET` via repo-root `.env` (see `.env.example`). Google’s token endpoint still requires the Desktop client secret even with PKCE.

### Install

1. Download **`OPALUS_0.5.3_x64-setup.exe`** from this Release.
2. Run the installer. Unsigned build: if SmartScreen appears, use **More info → Run anyway** only if you trust this official Release.
3. WebView2 is required; first install may need network if WebView2 is missing.

### Notes

- Still Early Access: no code signing, no auto-updater, no full cloud sync (Drive backup is opt-in, encrypted packages only).
- Cloud backup needs an Virelai account, Google Desktop OAuth credentials in the build, and network access to Google (system proxy / TUN if required).
- Full behavior: [`USER_GUIDE.md`](./USER_GUIDE.md) · gaps: [`LIMITATIONS.md`](./LIMITATIONS.md) · help: [`TROUBLESHOOTING.md`](./TROUBLESHOOTING.md)

---

## v0.5.3 Early Access（简体中文）

**安装包：** `OPALUS_0.5.3_x64-setup.exe`  
**相对版本：** v0.5.0

### 主要更新

- **本地加密备份** — 设置 → 数据可导出/导入密码保护的 `.vlbackup`（Argon2id + XChaCha20-Poly1305）。密码丢失无法恢复。
- **Google Drive 云备份** — 登录 Virelai 并完成 Google 授权后，可将加密备份上传到你自己的网盘并恢复。不会上传明文 SQLite。若系统已配置代理会自动使用。
- **构建配置** — 可选通过仓库根目录 `.env` 嵌入 `VIRELAI_GOOGLE_OAUTH_CLIENT_ID` / `VIRELAI_GOOGLE_OAUTH_CLIENT_SECRET`（见 `.env.example`）。即便使用 PKCE，Google 换票仍要求 Desktop 客户端密钥。

### 安装

1. 从本 Release 下载 **`OPALUS_0.5.3_x64-setup.exe`**。
2. 运行安装程序。未签名：若出现 SmartScreen，仅在确认来自本仓库官方 Release 时选择 **更多信息 → 仍要运行**。
3. 需要 WebView2；若本机没有，首次安装可能需联网下载。

### 说明

- 仍为 Early Access：无代码签名、无自动更新、无完整云同步（Drive 云备份为可选，且仅加密包）。
- 云备份需要 Virelai 账号、构建时嵌入的 Google Desktop OAuth 凭据，以及可达 Google 的网络（必要时开系统代理/TUN）。
- 完整说明：[`USER_GUIDE.md`](./USER_GUIDE.md) · 限制：[`LIMITATIONS.md`](./LIMITATIONS.md) · 排障：[`TROUBLESHOOTING.md`](./TROUBLESHOOTING.md)

---

## v0.5.0 Early Access (Windows x64)

**Installer:** `OPALUS_0.5.0_x64-setup.exe`  
**Compared to:** v0.4.5

### Highlights

- **Optional account** — Settings → Account supports sign-up, email verification, sign-in / sign-out, change password, and forgot-password with an in-app email code. Sessions stay in the OS credential store; tokens never reach the UI. Local writing data is unchanged by login. Cloud sync is still not included.
- **Agent context** — Attach knowledge entries as chips; narrow implicit attach of the open chapter/entry when the message clearly refers to it (ADR-033/related attach work).
- **Build config** — Optional Supabase public Auth keys via repo-root `.env` at build time (see `.env.example`).

### Install

1. Download **`OPALUS_0.5.0_x64-setup.exe`** from this Release.
2. Run the installer. Unsigned build: if SmartScreen appears, use **More info → Run anyway** only if you trust this official Release.
3. WebView2 is required; first install may need network if WebView2 is missing.

### Notes

- Still Early Access: no code signing, no auto-updater, no cloud sync.
- Account email delivery depends on your Supabase Auth / SMTP configuration.
- Full behavior: [`USER_GUIDE.md`](./USER_GUIDE.md) · gaps: [`LIMITATIONS.md`](./LIMITATIONS.md) · help: [`TROUBLESHOOTING.md`](./TROUBLESHOOTING.md)

---

## v0.5.0 Early Access（简体中文）

**安装包：** `OPALUS_0.5.0_x64-setup.exe`  
**相对版本：** v0.4.5

### 主要更新

- **可选账号** — 设置 → 账号支持注册、邮箱验证、登录/退出、修改密码，以及应用内验证码找回密码。会话保存在系统凭据存储，token 不进入界面。登录不改动本地写作数据。仍无云同步。
- **Agent 上下文** — 可挂载知识条目芯片；在明确指代当前打开文档时做窄范围隐式挂载。
- **构建配置** — 可选通过仓库根目录 `.env` 在构建时嵌入 Supabase 公开 Auth 配置（见 `.env.example`）。

### 安装

1. 从本 Release 下载 **`OPALUS_0.5.0_x64-setup.exe`**。
2. 运行安装程序。未签名：若出现 SmartScreen，仅在确认来自本仓库官方 Release 时选择 **更多信息 → 仍要运行**。
3. 需要 WebView2；若本机没有，首次安装可能需联网下载。

### 说明

- 仍为 Early Access：无代码签名、无自动更新、无云同步。
- 账号相关邮件送达取决于你的 Supabase Auth / SMTP 配置。
- 完整说明：[`USER_GUIDE.md`](./USER_GUIDE.md) · 限制：[`LIMITATIONS.md`](./LIMITATIONS.md) · 排障：[`TROUBLESHOOTING.md`](./TROUBLESHOOTING.md)

---

## v0.4.5 Early Access (Windows x64)

**Installer:** `OPALUS_0.4.5_x64-setup.exe`  
**Compared to:** v0.4.2

### Highlights

- **Writing activity** — Statistics tracks length deltas on chapter save (added / net by local calendar day). Overview shows today / this week / this month; a daily chart covers 7 / 30 / 90 days. Workspace (all projects) and per-project scopes are separate. Activity begins after this feature is available—older history is not invented.
- **Agent operations** — Consecutive successful write operations fold into one collapsible bubble instead of flooding the transcript.

### Install

1. Download **`OPALUS_0.4.5_x64-setup.exe`** from this Release.
2. Run the installer. Unsigned build: if SmartScreen appears, use **More info → Run anyway** only if you trust this official Release.
3. WebView2 is required; first install may need network if WebView2 is missing.

### Notes

- Still Early Access: no code signing, no auto-updater, no cloud sync.
- Writing activity and statistics remain local-database only.
- Full behavior: [`USER_GUIDE.md`](./USER_GUIDE.md) · gaps: [`LIMITATIONS.md`](./LIMITATIONS.md) · help: [`TROUBLESHOOTING.md`](./TROUBLESHOOTING.md)

---

## v0.4.5 Early Access（简体中文）

**安装包：** `OPALUS_0.4.5_x64-setup.exe`  
**相对版本：** v0.4.2

### 主要更新

- **写作活动** — 统计页按章节保存时的字数增减记录本机日历日活动（新增 / 净增）。总览展示今日 / 本周 / 本月；日更图支持 7 / 30 / 90 天。工作区（全部项目）与单项目范围分开。活动从本功能可用后开始累计，不伪造历史。
- **Agent 操作** — 连续成功的写入操作收成一个可折叠气泡，避免对话里逐条刷屏。

### 安装

1. 从本 Release 下载 **`OPALUS_0.4.5_x64-setup.exe`**。
2. 运行安装程序。未签名：若出现 SmartScreen，仅在确认来自本仓库官方 Release 时选择 **更多信息 → 仍要运行**。
3. 需要 WebView2；若本机没有，首次安装可能需联网下载。

### 说明

- 仍为 Early Access：无代码签名、无自动更新、无云同步。
- 写作活动与统计仍仅来自本机数据库。
- 完整说明：[`USER_GUIDE.md`](./USER_GUIDE.md) · 限制：[`LIMITATIONS.md`](./LIMITATIONS.md) · 排障：[`TROUBLESHOOTING.md`](./TROUBLESHOOTING.md)

---

## v0.4.2 Early Access (Windows x64)

**Installer:** `OPALUS_0.4.2_x64-setup.exe`  
**Compared to:** v0.4.0

### Highlights

- **Statistics** — New sidebar page for local progress: workspace overview (all projects), per-project writing and knowledge breakdowns, and a recent-activity list. No cloud analytics or fake daily charts.
- **Word counts** — Saving a chapter body persists a Unicode character count to `chapters.word_count` (same basis as the editor). Statistics aggregates those counts; older rows are backfilled when you open Statistics.
- **Editor counters** — Live character counts in the Writing chapter editor and Knowledge entry body.
- **Built-in knowledge fields** — Built-in types ship with seeded structured fields; entry detail uses collapsible sections (summary body labeled clearly; no separate summary field).

### Install

1. Download **`OPALUS_0.4.2_x64-setup.exe`** from this Release.
2. Run the installer. Unsigned build: if SmartScreen appears, use **More info → Run anyway** only if you trust this official Release.
3. WebView2 is required; first install may need network if WebView2 is missing.

### Notes

- Still Early Access: no code signing, no auto-updater, no cloud sync.
- Statistics and word counts are local-database only.
- Full behavior: [`USER_GUIDE.md`](./USER_GUIDE.md) · gaps: [`LIMITATIONS.md`](./LIMITATIONS.md) · help: [`TROUBLESHOOTING.md`](./TROUBLESHOOTING.md)

---

## v0.4.2 Early Access（简体中文）

**安装包：** `OPALUS_0.4.2_x64-setup.exe`  
**相对版本：** v0.4.0

### 主要更新

- **统计** — 侧栏新增统计页：全部项目总览、单项目写作/知识库分解与最近活动。无云分析、无伪日更曲线。
- **字数落库** — 保存章节正文时按 Unicode 字符数写入 `chapters.word_count`（与编辑器一致）；统计页汇总；打开统计时回填旧数据。
- **编辑器计数** — 写作章节与知识条目正文显示实时字数。
- **内置知识字段** — 内置类型预置结构化字段；条目详情分区可折叠（内容区作为摘要展示，不再单独摘要字段）。

### 安装

1. 从本 Release 下载 **`OPALUS_0.4.2_x64-setup.exe`**。
2. 运行安装程序。未签名：若出现 SmartScreen，仅在确认来自本仓库官方 Release 时选择 **更多信息 → 仍要运行**。
3. 需要 WebView2；若本机没有，首次安装可能需联网下载。

### 说明

- 仍为 Early Access：无代码签名、无自动更新、无云同步。
- 统计与字数仅来自本机数据库。
- 完整说明：[`USER_GUIDE.md`](./USER_GUIDE.md) · 限制：[`LIMITATIONS.md`](./LIMITATIONS.md) · 排障：[`TROUBLESHOOTING.md`](./TROUBLESHOOTING.md)

---

## v0.4.0 Early Access (Windows x64)

**Installer:** `OPALUS_0.4.0_x64-setup.exe`  
**Compared to:** v0.3.5

### Highlights

- **Settings** — Sectioned layout (General, Editor, Workspace, AI & Agent, Data, About): autosave delay presets (1s / 2s / 5s / 10s), chapter body size and line spacing, Find match-case default, Writing/Knowledge pane defaults with **Reset layout**, Agent rail expand-by-default, and Data paths with **Open data folder**.
- **Agent transcript** — WRITE/DANGER changes show as durable **Operation** bubbles (awaiting confirm → accepted / cancelled / done / failed), not one-off flashes.
- **Restore to here** — Rewinds the chat and undoes later Agent content writes, with clearer notices when some changes conflict (e.g. target deleted) or only the chat is restored.
- **Agent → workspace refresh** — Writing outline and Knowledge stay in sync after Agent writes (including when the outline pane was collapsed).
- **Knowledge relationships** — Bidirectional entry links collapse into a single **Mutual** row; counterpart entry names are clickable; types like Mentions / Related are localized.
- **Relationship graph** — Reloads after relationship edits without a full flicker while the panel stays open.
- **Writing Import** — Multi-select `.txt` / `.md` / `.docx` / `.pdf` into one volume (selection order preserved), combined chapter preview, and partial-parse feedback when some files fail.

### Install

1. Download **`OPALUS_0.4.0_x64-setup.exe`** from this Release.
2. Run the installer. Unsigned build: if SmartScreen appears, use **More info → Run anyway** only if you trust this official Release.
3. WebView2 is required; first install may need network if WebView2 is missing.

### Notes

- Still Early Access: no code signing, no auto-updater, no cloud sync.
- Editor/workspace preference presets live in local storage and are **not** included in database backup/restore.
- Full behavior: [`USER_GUIDE.md`](./USER_GUIDE.md) · gaps: [`LIMITATIONS.md`](./LIMITATIONS.md) · help: [`TROUBLESHOOTING.md`](./TROUBLESHOOTING.md)

---

## v0.4.0 Early Access（简体中文）

**安装包：** `OPALUS_0.4.0_x64-setup.exe`  
**相对版本：** v0.3.5

### 主要更新

- **设置** — 分区布局（常规、编辑器、工作区、AI 与 Agent、数据、关于）：自动保存延迟预设（1/2/5/10 秒）、正文字号与行距、查找区分大小写默认值、写作/知识库面板默认与**重置布局**、默认展开 Agent 栏，以及数据路径与**打开数据文件夹**。
- **Agent 对话记录** — WRITE/DANGER 变更以持久的**操作**气泡呈现（待确认 → 已接受 / 已取消 / 已完成 / 失败），不再一闪即逝。
- **回到此处** — 撤回对话并同步撤销之后由 Agent 写入的内容；部分无法撤回（如目标已删除）或仅撤回对话时会给出更明确的提示。
- **Agent 后界面刷新** — Agent 写入后写作大纲与知识库会同步更新（大纲折叠时也能跟上）。
- **知识库关系** — 双向条目关系合并为**相互**一行；对方条目标题可点击打开；「提及 / 相关」等类型本地化显示。
- **关系图** — 关系编辑后可在保持面板打开的情况下软刷新，减少闪烁。
- **写作导入** — 支持多选 `.txt` / `.md` / `.docx` / `.pdf` 导入同一卷（保持选择顺序），合并预览章节，部分文件解析失败时给出提示。

### 安装

1. 从本 Release 下载 **`OPALUS_0.4.0_x64-setup.exe`**。
2. 运行安装程序。未签名：若出现 SmartScreen，仅在确认来自本仓库官方 Release 时选择 **更多信息 → 仍要运行**。
3. 需要 WebView2；若本机没有，首次安装可能需联网下载。

### 说明

- 仍为 Early Access：无代码签名、无自动更新、无云同步。
- 编辑器/工作区偏好保存在本地存储中，**不**包含在数据库备份/恢复内。
- 完整说明：[`USER_GUIDE.md`](./USER_GUIDE.md) · 限制：[`LIMITATIONS.md`](./LIMITATIONS.md) · 排障：[`TROUBLESHOOTING.md`](./TROUBLESHOOTING.md)

---

## v0.3.5 Early Access (Windows x64)

**Installer:** `OPALUS_0.3.5_x64-setup.exe`  
**Compared to:** v0.3.0

### Highlights

- **Editor context menus** — custom right-click menus in Writing (and related text fields) for cut / copy / paste / select all, find & replace, add selection to Agent chat, and **Open in Knowledge** when the selection matches an entry name.
- **Find & replace** — in-chapter find bar with match navigation, replace / replace all, and case sensitivity. Shortcuts: **Ctrl+F** (find), **Ctrl+H** (replace).
- **Undo / redo** — Writing editor history and Knowledge entry draft history (when the workspace exposes undo/redo).
- **Unified confirm dialogs** — destructive deletes (knowledge types, tags, entries, relationships) and Settings **Restore** use the in-app confirm UI; actions run only after you confirm.
- **Relationship graph** — neighbor dimming only while you interact with the graph column; leaving the column restores full node visibility (selection ring can remain).
- **Agent navigation tools** — when the Agent opens a project, chapter, or knowledge entry, the UI navigates to that place.
- **Home** — recently edited list capped at **5** items.

### Install

1. Download **`OPALUS_0.3.5_x64-setup.exe`** from this Release.
2. Run the installer. Unsigned build: if SmartScreen appears, use **More info → Run anyway** only if you trust this official Release.
3. WebView2 is required; first install may need network if WebView2 is missing.

### Notes

- Still Early Access: no code signing, no auto-updater, no cloud sync.
- Full behavior: [`USER_GUIDE.md`](./USER_GUIDE.md) · gaps: [`LIMITATIONS.md`](./LIMITATIONS.md) · help: [`TROUBLESHOOTING.md`](./TROUBLESHOOTING.md)

---

## v0.3.5 Early Access（简体中文）

**安装包：** `OPALUS_0.3.5_x64-setup.exe`  
**相对版本：** v0.3.0

### 主要更新

- **编辑器右键菜单** — 写作等文本区域使用应用内菜单：剪切 / 复制 / 粘贴 / 全选、查找替换、将选区加入 Agent 聊天；选区与知识条目名称匹配时可 **转到知识库**。
- **查找与替换** — 章节内查找栏，支持上/下一个、替换 / 全部替换、区分大小写。快捷键：**Ctrl+F**（查找）、**Ctrl+H**（替换）。
- **撤销 / 重做** — 写作编辑器历史，以及知识条目草稿历史（工作区提供撤销/重做入口时）。
- **统一确认对话框** — 删除知识类型 / 标签 / 条目 / 关系，以及设置中的 **恢复**，均使用应用内确认窗；确认后才执行。
- **关系图** — 仅在关系图栏目交互时虚化非邻接节点；离开该栏目后恢复全部节点正常显示（选中描边可保留）。
- **Agent 打开定位** — Agent 打开项目 / 章节 / 知识条目时，界面会跳转到对应位置。
- **首页** —「最近编辑」最多显示 **5** 条。

### 安装

1. 从本 Release 下载 **`OPALUS_0.3.5_x64-setup.exe`**。
2. 运行安装程序。未签名：若出现 SmartScreen，仅在确认来自本仓库官方 Release 时选择 **更多信息 → 仍要运行**。
3. 需要 WebView2；若本机没有，首次安装可能需联网下载。

### 说明

- 仍为 Early Access：无代码签名、无自动更新、无云同步。
- 完整说明：[`USER_GUIDE.md`](./USER_GUIDE.md) · 限制：[`LIMITATIONS.md`](./LIMITATIONS.md) · 排障：[`TROUBLESHOOTING.md`](./TROUBLESHOOTING.md)
