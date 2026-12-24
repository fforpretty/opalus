# OPALUS

[English](README.md) | [简体中文](README.zh-CN.md)

**v0.6.1 Early Access** — a **proprietary** desktop writing and knowledge workspace for novelists and long-form writers.

OPALUS helps you manage projects, chapters, and worldbuilding in one place. When you want help, configure your own OpenAI-compatible model provider and use the docked **Agent** rail to search, ask, and propose changes that apply only after you confirm.

<p align="center">
  <img src="assets/brand/opalus-mark.png" alt="OPALUS mark" width="128" />
</p>

## Status (Early Access)

- **OPALUS v0.6.1 Early Access** for **Windows x64**
- Windows installer: **`OPALUS_0.6.1_x64-setup.exe`** (distributed from **[OPALUS-Releases](https://github.com/fforpretty/OPALUS-Releases/releases)**)
- **No Authenticode code signing** yet — Windows SmartScreen may warn on first run
- **In-app updates** via OPALUS-Releases (ed25519-verified); optional encrypted backups to your own Google Drive; **no** full cloud sync
- **Optional** account identity in Settings (not required for local writing)
- Core **Writing** and **Knowledge** work **offline**
- **Agent** model features need a configured AI provider (and network when that provider is remote)

Known gaps: [`docs/user/LIMITATIONS.md`](docs/user/LIMITATIONS.md).

## Features

### Writing

- Projects, volumes, and nested chapters with a Markdown editor and autosave
- Character counts in the chapter editor; saved counts feed the Statistics page
- Find & replace (**Ctrl+F** / **Ctrl+H**), undo/redo, and in-app context menus (cut/copy/paste, add selection to Agent, open matching knowledge entries)
- Outline rail with drag-and-drop reorder (including moving chapters across volumes)
- Import drafts from one or more **.txt**, **.md**, **.docx**, **.pdf** files, or paste (Word/PDF → plain text)
- Export a project or a single chapter to **PDF** (plain-text oriented; system CJK fonts when available)

### Knowledge

- Built-in and custom knowledge types, entries, tags, and relationships
- Seeded structured fields on built-in types; collapsible entry detail sections
- Project **relationship graph** column; chapter ↔ knowledge links from the writing workspace
- Destructive deletes confirm in the app UI before running

### Statistics

- Local progress board: workspace totals, writing activity (today / week / month + 7/30/90-day chart), per-project writing/knowledge breakdowns, and recent edits
- Chapter character counts and save deltas from the local database only (no cloud analytics)

### Story Simulation (Beta)

- **Roleplay** and **Scene Simulation** sessions with Knowledge cast, director notes, and archive/unarchive
- Regenerate / Continue / Edit & Resend on the latest turn, with recoverable reply versions
- Session memory (manual or Auto/Hybrid extraction); Scene story-length caps including Unlimited
- Optional Roleplay **My identity** card; Stop aborts the in-flight model request

### Agent (docked rail)

- Multi-chat sessions stored in local SQLite (create / switch / delete)
- Ask about any project by name, and search saved chapters and knowledge inside a project
- Can **open** a project, chapter, or knowledge entry in the matching workspace view
- Attach a file or paste a long block; Agent can propose imports and other writes
- **WRITE** applies with an undo review strip; **DANGER** still requires strong confirmation

### Data

- Manual **backup / restore** of the local database from Settings (restore confirms in-app)
- Password-protected **encrypted `.opbackup`** export/import; optional **Google Drive** upload of those packages when signed in
- API keys in **Windows Credential Manager** (not plaintext in SQLite)

## Install (Windows x64)

1. Open **[OPALUS-Releases](https://github.com/fforpretty/OPALUS-Releases/releases)** and select the **v0.6.1** Release.
2. Download **`OPALUS_0.6.1_x64-setup.exe`**.
3. Run the installer. If **SmartScreen** appears (“Windows protected your PC”), choose **More info** → **Run anyway** only if you trust this Release from the official repository.
4. First launch creates the local database under `%APPDATA%\com.opalus.app\`.

### System requirements

- Windows **x64**
- **WebView2** runtime (Edge WebView2). Installers use Tauri’s **download bootstrapper**: if WebView2 is missing, the first install may need **network access** to obtain it.
- Optional: network access for remote AI providers

### Uninstall

- Default uninstall **keeps** application data (including the database).
- Choosing **delete application data** typically removes Roaming/LocalAppData for `com.opalus.app` (database and usual logs) — treat that as destructive.
- **API keys in Credential Manager are not reliably removed** by uninstall. Clear keys in Settings first when possible.

## Privacy & security

- **Database:** `%APPDATA%\com.opalus.app\opalus.sqlite`
- **Logs (typical):** `%LOCALAPPDATA%\com.opalus.app\logs\`
- Writing and knowledge stay in the local SQLite file
- **Agent** sends only materials that enter the prompt (saved project content and staged imports you attached) to **the provider URL you configure**
- Unsaved editor drafts are not included in model context by default
- **API keys** live in the **Windows Credential Manager** (`com.opalus.app.ai-provider`)

Do not paste API keys, full manuscripts, or live databases into public feedback channels.

## Known limitations (summary)

- Unsigned installer (no Authenticode); SmartScreen warnings are expected
- No macOS/Linux packages in this release
- No cloud sync or collaboration; optional account identity and in-app updates
- Agent project lookup is keyword/`LIKE`, not semantic search
- PDF import/export is lossy / plain-text oriented
- Agent mutations apply only after your confirmation

Full list: [`docs/user/LIMITATIONS.md`](docs/user/LIMITATIONS.md).

## What’s new in v0.6.1

**In-app updates**, **close to system tray**, and **Active | Archived** list toggles. Full notes: [`docs/user/RELEASE_NOTES.md`](docs/user/RELEASE_NOTES.md).

## User docs

| Doc | Purpose |
|-----|---------|
| [`docs/user/RELEASE_NOTES.md`](docs/user/RELEASE_NOTES.md) | Release highlights (EN + 中文) for GitHub Releases |
| [`docs/user/USER_GUIDE.md`](docs/user/USER_GUIDE.md) | Install, Writing, Knowledge, Simulation, Agent, Backup/Restore |
| [`docs/user/TROUBLESHOOTING.md`](docs/user/TROUBLESHOOTING.md) | Install, WebView2, SmartScreen, database, AI, backup/restore |
| [`docs/user/LIMITATIONS.md`](docs/user/LIMITATIONS.md) | Explicit non-goals and unfinished areas |

## Build from source (authorized maintainers only)

OPALUS is **proprietary**. Source builds are for authorized maintainers with repository access—not a public distribution path.

**Stack:** React + TypeScript (Vite) · Tauri 2 + Rust + SQLite.

```bash
npm install
npm run tauri dev
```

Release / NSIS build:

```bash
npm install
npm run tauri build
```

Typical artifacts:

- `src-tauri/target/release/opalus.exe`
- `src-tauri/target/release/bundle/nsis/OPALUS_0.6.1_x64-setup.exe`

| Command | Purpose |
|---------|---------|
| `npm run tauri dev` | Dev app |
| `npm run typecheck` | TypeScript check |
| `npm run test` | Frontend Vitest suite |
| `npm run tauri build` | Production binary / NSIS |

Rust tests: `cargo test --lib` from `src-tauri/`.

## Bug reports and feedback

- **Bugs / Early Access feedback:** use **[OPALUS-Releases Issues](https://github.com/fforpretty/OPALUS-Releases/issues)**. Include OPALUS version, Windows version, and redacted steps. Do **not** attach API keys or private manuscripts.
- **Security-sensitive reports:** contact the maintainers privately; never post live credentials.
- **Contributions:** external pull requests and community source contributions are **not** accepted. OPALUS is closed-source.

## License

Proprietary — see [LICENSE](LICENSE). All rights reserved.
