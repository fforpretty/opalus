# Virelai —Current Limitations

**Audience:** Early Access users and contributors.

Virelai **v0.8.6 Early Access** is an **open-source desktop writing and project knowledge application** for Windows (GPL-3.0-only). A Windows x64 installer (`Virelai_0.8.6_x64-setup.exe`) is distributed from **[GitHub Releases](https://github.com/fforpretty/virelai/releases)**. This is **not** a finished commercial product: there is **no Authenticode code signing**, and **no promise of production-grade support**. Optional in-app updates verify packages with Tauri ed25519 signatures (ADR-044). Optional Google Drive backup uploads encrypted `.vlbackup` packages only. **Virelai does not provide real-time cloud sync**; you restore those packages when you choose—devices do not stay in sync automatically. Application source is licensed under GPL-3.0-only; see the repository [`LICENSE`](../../LICENSE).

This document lists capabilities that are **out of scope or unfinished today**. Do not treat roadmap ideas elsewhere in the repository as shipped features.

---

## Distribution and platforms

- **Direct distribution only.** Installers and in-app updates come from **[GitHub Releases](https://github.com/fforpretty/virelai)** (linked from [opalus.ink](https://opalus.ink)). Virelai is **not** listed on Microsoft Store, Steam, or other app stores in this release stage.
- **Official installers are free.** Official Early Access binaries from GitHub Releases are free of charge. Redistribution of GPL-licensed copies must follow GPL-3.0 (see [`LICENSE`](../../LICENSE)). Third-party AI/cloud fees are separate.
- **No Authenticode / EV code signing.** Windows SmartScreen may warn on first run of a setup EXE (including after an in-app update installs a new unsigned installer).
- **In-app updates** (when the installed build includes the updater): check on startup (optional) or from Settings → About; download only after you confirm. Packages are verified with an ed25519 public key embedded in the app. Updates require network access to GitHub Releases.
- Builds **without** the updater plugin cannot self-update; install a containing release manually once.
- **No MSI / MSIX** packages.
- **No macOS or Linux** distribution packages in this release stage.
- Building from source is supported for anyone; see [CONTRIBUTING.md](../../CONTRIBUTING.md). Official Windows installers remain the recommended path for most users.
- **Brand / identity:** the product name and mark remain studio-reserved identity assets (not licensed for trademark-style use on non-official products); they are **not** registered trademarks at this time (do not treat docs or UI as claiming ®). See [`assets/brand/README.md`](../../assets/brand/README.md).

## Cloud, accounts, and collaboration

- **No real-time cloud sync** and **no automatic multi-device synchronization** (optional encrypted Drive backup/restore only).
- **Optional account identity** (sign-in / sign-up in Settings) does **not** host or sync your writing data; projects stay in the local SQLite database.
- **No collaboration** or shared projects between people.

## Writing and editor

- Chapter **character counts** and **writing activity** (added/net by local calendar day) update on save; **effective editing time** is recorded from chapter editing, knowledge draft edits, and Agent composer typing (idle session split; default 2 minutes, adjustable in Settings). Both appear on the **Statistics** page from when tracking began—there is still **no** invented historical chart, writing streak gamification, or Agent token/cost dashboard.
- **Theme**, **UI language**, **interface text size**, **close-to-tray**, **editor preferences** (autosave on/off, delay presets, body font preset or imported custom font, size, line spacing, find match-case default), **workspace pane defaults**, and **Agent rail expand-by-default** persist locally (for example via `localStorage`) and **do change runtime behavior**. They are **not** stored in the SQLite `AppSettings` table yet and are **not** included in database backup/restore; wiping browser/webview storage or using a fresh profile resets them independently of the database. Imported custom font **files** live under app data and are also outside SQLite backup/restore.
- Autosave delay is limited to **presets** (1s / 2s / 5s / 10s); there is no free-form millisecond control.
- Keyboard shortcuts are **fixed** in this Early Access build (not user-remappable).
- Autosave reduces risk of loss but **does not guarantee** that every keystroke survives a crash or forced process kill. Prefer an explicit save when you change something important.
- Chapter body illustrations (PNG / JPEG / WebP / GIF, ≤ 5 MiB each) are stored in the database and travel with backup/restore; deleting an image from the editor does not yet reclaim the BLOB. There is **no** standalone media library UI.
- PDF/Word **import** still discards layout, images, and complex structure (imported files do not restore embedded figures as `virelai-media://` assets).

## Knowledge

- Knowledge entries are **owned by a single project**. The Knowledge **Library** view is a cross-project **read catalog**; create/edit/delete still happen in the source project. There is no separate global entry store or top-level Library module.
- Default knowledge type **storage names** remain English (`Character`, `Location`, …). The UI shows **localized labels** for those builtins (zh-Hans / en-US); user-renamed or custom types display as stored.

## Story Simulation

- Marked **Beta** in navigation. Playable modes today: **Roleplay** and **Scene Simulation** (each needs ≥1 NPC cast member before sending; sessions may be created empty). Legacy Character RP / Multi RP sessions remain usable and display as Roleplay. Interactive Story remains schema-reserved.
- Scene settings (`SceneConfig`) edits affect **later turns only**; they do not rewrite history messages or refresh cast snapshots.
- Simulation does **not** write chapter bodies and does **not** share Agent chat sessions. The Agent may list/create/update sessions, cast, and memories, and open a session in the UI; it **cannot** send, regenerate, continue, or cancel Simulation turns (play turns in the Simulation UI).
- **Regenerate / Continue / Edit & Resend** apply only to the **latest** complete assistant turn on an **active** (non-archived) session. Older turns are not editable; there is no multi-branch timeline UI.
- Edit & Resend versions author input and turn director notes; it does **not** edit Scene Brief or Session Instructions from that control.
- Cast cards are **snapshots** at add/refresh time. Regenerating a turn uses **current** session instructions and cast snapshots (historical prompt snapshots are not persisted).
- Cancel aborts the in-flight provider HTTP request and stores a cancelled assistant row (does not wait for the provider to finish).
- **Story length** (Short / Medium / Long / Unlimited) is **Scene-only**. Roleplay may store a length value but does not enforce caps. Short/Medium/Long apply hard caps on generated scene text (~8k / ~25k / ~60k characters); Unlimited has no hard stop. Near the cap (~85%) the UI warns; at/over the cap **Send** and **Continue** are blocked (Regenerate / Edit & Resend / raising the tier remain available).
- **Session memory** applies to Roleplay and Scene (Inherit / Auto / Hybrid / Off). Hybrid candidates never inject until confirmed. AI extraction may use an extra model call after a successful turn. Confirmed memories inject only while their source assistant row is still the **active complete** version on the timeline.
- **Player identity** (`My identity`) is **Roleplay-only** (at most one per session). It is a session-scoped snapshot (hand-write or Knowledge import) with **no write-back** to Knowledge. The same Knowledge entry cannot be both NPC cast and player identity. Scene mode has no player avatar.

## Search

- There is **no** separate header Search dialog for project content. Content search is exposed through the **Agent** rail.
- **Settings** has its own sidebar keyword search (jumps to matching options); it does not search manuscripts or knowledge.
- Project search is **keyword-based** (`LIKE` substring matching), not semantic or vector search.
- The Agent search UI path is **query-only** for the current / named project. **Type and tag filters are not available in the UI** (even if related APIs exist for other callers).
- Results are capped (about **100** merged hits). Search is not a full-text index product.

## Text import

- Import targets **writing chapters** only (not knowledge entries).
- Supported inputs: **.txt**, **.md** / **.markdown**, **.docx**, **.pdf**, and paste. Other formats (epub, rtf, — are out of scope.
- Writing Import supports **multi-file** selection into one volume (order preserved). Agent attach remains **one file** at a time.
- **.docx** / **.pdf** extraction is **lossy**: styles, images, tables, and complex layout are discarded; you get plain paragraph text. Some PDFs (scanned images, uncommon CJK encodings) may yield little or no text.
- Size caps apply **per file** (about **5 MiB** raw / **500k** characters after parse). Oversized files are rejected.
- Staged imports for Agent live **in memory** (about one hour TTL) and are cleared on app restart.
- The Agent **cannot** read arbitrary filesystem paths; only content you staged via Import UI or Agent attach.

## Manuscript export (PDF / Word)

- Outline export can write **PDF** or **Word (.docx)**. Both lightly strip Markdown markers; this is not a full typesetting / print-production pipeline.
- PDF wraps lines with an approximate character-width budget (not true glyph metrics or custom print CSS), uses first-line indent and wider leading for body prose, starts each chapter on a new page, and draws simple page numbers.
- Word export uses paragraph styles with first-line indent and page breaks between chapters. Prefer Word when you need further editing in Microsoft Word or LibreOffice.
- Standalone chapter illustrations referenced as `![…](virelai-media://…)` are **embedded** when the asset exists and decodes; missing or undecodable images become a short placeholder and do **not** fail the whole export. External/`http(s)` image URLs are not fetched.
- Project export order is **front → body (independent chapters in outline tree order, then body volumes) → back**. Nested chapters follow depth-first tree order.
- **Virelai does not ship or redistribute fonts.** On Windows, PDF export tries to **embed a font already installed** under `%WINDIR%\Fonts`, preferring candidates such as Microsoft YaHei (`msyh.ttf` / `msyhbd.ttf`), SimHei / SimFang / SimKai, Arial Unicode, Noto Sans SC, then Arial. If none load, the PDF falls back to builtin **Helvetica** and many CJK glyphs may be missing or blank. Word export requests Microsoft YaHei as the run font when available on the reader's machine.
- Embedding a font that is already on your machine into a PDF you export does **not** make Virelai a font redistributor. Font license terms from Microsoft / the font vendor still apply to your use of those fonts. Custom editor fonts you import for on-screen editing are **not** used for PDF/Word export in this Early Access build.

## Inline continuation

- Requires a configured AI Provider. Ghost text is a suggestion only; it is not auto-committed until you accept with **Tab** (or dismiss it).
- Full-auto mode is optional; **Alt+W** remains available either way. Empty / echo replies fail soft (no scary protocol banner) and may yield no ghost.
- Continuation can inject chapter-linked story/knowledge summaries when links exist; it is not a full manuscript RAG pipeline and does not guarantee factual consistency with every knowledge entry.

## Voice dictation (speech-to-text)

- Optional. Core writing and knowledge still work offline without a microphone or Provider.
- Settings → AI & Agent chooses **Cloud** or **Local** dictation.
- **Cloud:** uses your **enabled AI Provider** when **Supports transcription** is on and an API key is set. Virelai does not operate a speech service or bill for minutes. Audio is sent to `{base_url}/v1/audio/transcriptions` for OpenAI-compatible hosts. When `base_url` is DeepSeek’s official host (`api.deepseek.com`), Virelai uses `/v1/tools/asr` instead. Treat that as leaving your machine when the endpoint is not loopback. Unsupported endpoints fail closed; typing remains available.
- **Local:** optional on-device **whisper.cpp** (MIT). Virelai does **not** ship the binary or GGML model in the installer. On first use you download the official Windows x64 tools (~4 MiB) and the multilingual **base** model (~148 MiB) into AppData. Inference runs on CPU on this PC; audio is not uploaded for local mode. Quality/speed depend on hardware; Chinese and other languages use the multilingual base model (not `.en`).
- Dictation inserts **phrase by phrase** when you pause (not token-by-token streaming). Local mode keeps a loopback whisper-server warm after the runtime is installed so later phrases are faster.
- Available in the chapter editor toolbar and Agent composer. Max clip about 60 seconds / 5 MiB.

## Agent (docked multi-chat rail)

- There is **no** separate Ask AI header dialog. Read-only Q&A and search both go through the **Agent**.
- Chapter / knowledge / 随记 / 简纲 context chips (up to three each) attach **saved** bodies only; they are **not** persisted across app restart and do **not** include unsaved drafts. There is no `@` mention grammar yet. Agent can list/read 随记 and 简纲 but cannot create/edit/delete them via tools.
- Context for ask/search uses **persisted** project content only. **Unsaved editor drafts are not included.**
- Streaming responses are **not** a finished product feature in this Early Access build.
- Agent model features need a configured OpenAI-compatible provider. Remote providers require network access. Virelai itself does not ship a local model runtime.
- Related materials may be sent to **the provider URL you configured**. Treat that as leaving your machine when the endpoint is not loopback.
- The Agent **auto-applies** WRITE changes (tags, knowledge, chapter bodies, staged imports) and shows a review strip so you can **undo** (persisted about 7 days). Chapter-body edits fail closed if the saved chapter changed underfoot. Attached chapters inject **text only** — body `virelai-media://` links are not decoded as pixels. You may **paste or attach up to 3 images** in the Agent composer for analysis (PNG / JPEG / WebP / GIF, ≤ 5 MiB each); those bytes go to your configured Provider and a copy is kept on the chat journal for transcript display/export (not chapter `media_assets` / project backup). The Agent still cannot upload or edit chapter illustrations. Vision requires a Provider/model that accepts image inputs.
- **DANGER** deletes still require strong confirmation before execution and are not Agent-undoable afterward.
- Multi-chat sessions are **local SQLite rows**.
- Restore of a database backup **clears** Agent chat sessions.
- The ask-style fallback path (when tools are unavailable) does not apply WRITE/DANGER mutations.

## Backup, restore, and uninstall

- Backup and restore are **manual** (Settings → Data). There is no schedule and no automatic multi-device sync.
- Local SQLite backup will **not overwrite** an existing destination file; choose a new path. Chapter illustrations in `media_assets` are included because they live in the database; imported custom editor fonts are **not**. Large illustrations increase database and backup size.
- Encrypted `.vlbackup` export/restore and optional **Google Drive** upload/list/restore of those packages are available; Drive is not real-time sync.
- Local SQLite backup publish uses a fail-closed step that may **fail on some volumes** (for example certain FAT/exFAT or network locations that cannot hard-link). Prefer a normal local NTFS folder you control.
- Uninstall **keeps app data by default**. Choosing “delete application data—**typically removes** the app’s Roaming and LocalAppData folders for the bundle identifier (including the local database and usual log folders). This is the installer’s expected behavior, not a guarantee re-verified on every machine. **API keys in Windows Credential Manager are not automatically removed** by uninstall.

## What this document is not

- It is **not** a commitment that any listed gap will ship next.
- It is **not** a substitute for reading `USER_GUIDE.md` for how shipped features actually behave.

For how to use what *does* work today, see [`USER_GUIDE.md`](./USER_GUIDE.md). For what changed in this Early Access build, see [`RELEASE_NOTES.md`](./RELEASE_NOTES.md).
