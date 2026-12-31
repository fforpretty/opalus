# Virelai

[English](README.md) | [简体中文](README.zh-CN.md)

**v0.7.8 Early Access** — an **open-source** (GPL-3.0) desktop writing and knowledge workspace for novelists and long-form writers.

Virelai is **not just a Markdown editor**. It brings **long-form writing**, **worldbuilding knowledge**, and **AI-assisted story play** into one Windows workbench—with your data local by default.

<p align="center">
  <img src="assets/brand/opalus-mark.png" alt="Virelai mark" width="128" />
</p>

**Site:** [opalus.ink](https://opalus.ink) · **Source:** [fforpretty/virelai](https://github.com/fforpretty/virelai) · **Downloads:** [GitHub Releases](https://github.com/fforpretty/virelai/releases/latest)

## What you get (v0.7.8)

| Area | What it does |
|------|----------------|
| **Writing** | Projects, volumes, nested chapters, Markdown editor, autosave, import/export |
| **Knowledge** | Characters, places, lore types, tags, relationships, chapter links, cross-project picks |
| **Agent** | Docked multi-chat rail over your saved project content; proposes writes you confirm |
| **Scratch & brief** | Workspace notepad + four-kernel story brief; attach to Agent; included in DB backup |
| **Simulation** | Beta Roleplay with Knowledge cast (single / multi-character interaction) |
| **Backup** | Local backup/restore, encrypted `.opbackup`, optional upload to **your** Google Drive |

**Cloud sync:** Virelai does **not** provide real-time cloud sync. You may save encrypted backup packages to your own Google Drive and restore them when you need to. Devices do **not** stay in sync automatically.

## Product previews

Illustrative UI layouts (Cream Gallery). Real window chrome may differ slightly; replace with live captures under [`docs/marketing/screenshots/`](docs/marketing/screenshots/) when available.

| Writing | Knowledge |
|:--:|:--:|
| ![Writing](docs/marketing/screenshots/01-writing.svg) | ![Knowledge](docs/marketing/screenshots/02-knowledge.svg) |
| **Agent** | **Simulation (Roleplay)** |
| ![Agent](docs/marketing/screenshots/03-agent.svg) | ![Simulation](docs/marketing/screenshots/04-simulation.svg) |

<p align="center">
  <img src="docs/marketing/screenshots/05-backup.svg" alt="Backup messaging" width="720" />
</p>

## Status (Early Access)

- **Virelai v0.7.8 Early Access** for **Windows x64**
- Installer (current published asset name): **`OPALUS_0.7.8_x64-setup.exe`** from **[GitHub Releases](https://github.com/fforpretty/virelai/releases)** (also linked from [opalus.ink](https://opalus.ink)). Builds after the Virelai rebrand produce `Virelai_<ver>_x64-setup.exe`.
- **Direct distribution only** — not listed on Microsoft Store or other app stores
- **No Authenticode code signing** yet — Windows SmartScreen may warn on first run
- **In-app updates** via GitHub Releases (`latest.json`, ed25519-verified)
- **Optional** account identity in Settings (not required for local writing)
- Core **Writing** and **Knowledge** work **offline**
- **Agent** / Simulation need a configured AI provider (and network when that provider is remote)

Known gaps: [`docs/user/LIMITATIONS.md`](docs/user/LIMITATIONS.md).

## Features (detail)

### Writing

- Outline (front / body / back), independent or volume-grouped chapters, nested Markdown editing, autosave
- Chapter body fonts (presets + import), size, and line spacing in Settings
- Character counts in the chapter editor; saved counts feed the Statistics page
- Find & replace (**Ctrl+F** / **Ctrl+H**), undo/redo, and in-app context menus
- Outline rail with drag-and-drop reorder and relocate (across volumes or to independent roots)
- Import from **.txt**, **.md**, **.docx**, **.pdf**, or paste (Word/PDF → plain text)
- Export project / section / chapter to **PDF** (plain-text oriented; system CJK fonts when available)

### Knowledge

- Built-in and custom knowledge types, entries, tags, and relationships
- Seeded structured fields on built-in types; collapsible entry detail sections
- Project **relationship graph**; chapter ↔ knowledge links from the writing workspace
- Destructive deletes confirm in the app UI before running

### Statistics

- Local progress board: workspace totals, writing activity, per-project breakdowns, recent edits
- Counts from the local database only (no cloud analytics)

### Story Simulation (Beta)

- **Roleplay** sessions with Knowledge cast, director notes, and archive/unarchive
- Regenerate / Continue / Edit & Resend on the latest turn, with recoverable reply versions
- Session memory (manual or Auto/Hybrid extraction)
- Optional Roleplay **My identity** card; Stop aborts the in-flight model request

### Agent (docked rail)

- Multi-chat sessions in local SQLite (create / switch / delete)
- Ask about any project by name; search saved chapters and knowledge
- Can **open** a project, chapter, or knowledge entry in the matching workspace
- Attach a file or paste a long block; Agent can propose imports and other writes
- **WRITE** applies with an undo review strip; **DANGER** still requires strong confirmation

### Data

- Manual **backup / restore** of the local database from Settings
- Password-protected **encrypted `.opbackup`** export/import
- Optional **Google Drive** upload of those encrypted packages when signed in — **not** real-time sync
- API keys in **Windows Credential Manager** (not plaintext in SQLite)

## Install (Windows x64)

1. Open **[GitHub Releases latest](https://github.com/fforpretty/virelai/releases/latest)** (or the **v0.7.8** Release).
2. Download **`OPALUS_0.7.8_x64-setup.exe`**.
3. Run the installer. If **SmartScreen** appears, choose **More info** → **Run anyway** only if you trust this official Release.
4. First launch creates the local database under `%APPDATA%\com.opalus.app\`.

### System requirements

- Windows **x64**
- **WebView2** runtime (Edge WebView2). If missing, first install may need **network** to obtain it.
- Optional: network for remote AI providers, in-app updates, and Drive backup

### Uninstall

- Default uninstall **keeps** application data (including the database).
- Choosing **delete application data** typically removes Roaming/LocalAppData for `com.opalus.app` — treat that as destructive.
- **API keys in Credential Manager are not reliably removed** by uninstall. Clear keys in Settings first when possible.

## Privacy & security

- **Database:** `%APPDATA%\com.opalus.app\opalus.sqlite`
- **Logs (typical):** `%LOCALAPPDATA%\com.opalus.app\logs\`
- Writing and knowledge stay in the local SQLite file
- **Agent** sends only materials that enter the prompt to **the provider URL you configure**
- Unsaved editor drafts are not included in model context by default
- **API keys** live in the **Windows Credential Manager** (`com.opalus.app.ai-provider`)

Do not paste API keys, full manuscripts, or live databases into public feedback channels.

Privacy policy (site): [opalus.ink/privacy.html](https://opalus.ink/privacy.html)

## Known limitations (summary)

- Unsigned installer (no Authenticode); SmartScreen warnings are expected
- No macOS/Linux packages in this release
- No real-time cloud sync or collaboration; optional account identity and encrypted Drive backup
- Agent project lookup is keyword/`LIKE`, not semantic search
- PDF import/export is lossy / plain-text oriented
- Agent mutations apply only after your confirmation

Full list: [`docs/user/LIMITATIONS.md`](docs/user/LIMITATIONS.md).

## What's new in v0.7.8

**Chapter illustrations** (insert, caption, PDF embed, right-click export/delete), **Agent vision** (paste/attach images in chat with transcript preview and export), and related editor/settings polish. Full notes: [`docs/user/RELEASE_NOTES.md`](docs/user/RELEASE_NOTES.md).

## Product manifesto

Internal product brake pad — what Virelai **will not** become: [`docs/PRODUCT_MANIFESTO.md`](docs/PRODUCT_MANIFESTO.md).

## User docs

| Doc | Purpose |
|-----|---------|
| [`docs/user/RELEASE_NOTES.md`](docs/user/RELEASE_NOTES.md) | Release highlights (EN + 中文) for GitHub Releases |
| [`docs/user/USER_GUIDE.md`](docs/user/USER_GUIDE.md) | Install, Writing, Knowledge, Simulation, Agent, Backup/Restore |
| [`docs/user/TROUBLESHOOTING.md`](docs/user/TROUBLESHOOTING.md) | Install, WebView2, SmartScreen, database, AI, backup/restore |
| [`docs/user/LIMITATIONS.md`](docs/user/LIMITATIONS.md) | Explicit non-goals and unfinished areas |

## Build from source

Anyone can build Virelai from this repository. See [CONTRIBUTING.md](CONTRIBUTING.md) for contribution guidelines.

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
- `src-tauri/target/release/bundle/nsis/OPALUS_0.7.8_x64-setup.exe`

| Command | Purpose |
|---------|---------|
| `npm run tauri dev` | Dev app |
| `npm run typecheck` | TypeScript check |
| `npm run test` | Frontend Vitest suite |
| `npm run tauri build` | Production binary / NSIS |

Rust tests: `cargo test --lib` from `src-tauri/`.

## Bug reports and feedback

- **Bugs / Early Access feedback:** use **[GitHub Issues](https://github.com/fforpretty/virelai/issues)** or this repository’s Issues. Include Virelai version, Windows version, and redacted steps. Do **not** attach API keys or private manuscripts.
- **Security-sensitive reports:** contact the maintainers privately; never post live credentials.
- **Contributions:** pull requests are welcome under [CONTRIBUTING.md](CONTRIBUTING.md). By contributing you agree your changes are licensed under GPL-3.0-only.

## License

Virelai application source code is licensed under the **GNU General Public License v3.0 only** — see [LICENSE](LICENSE).

Official Early Access installers from [GitHub Releases](https://github.com/fforpretty/virelai/releases) remain **free of charge**. Optional third-party AI/cloud fees are yours. Redistribution of GPL-licensed copies must follow GPL-3.0.

Third-party open-source components used in builds are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) (regenerate with `npm run licenses:notices`). Brand assets under [`assets/brand/`](assets/brand/) (product name and marks) remain studio-reserved identity and are **not** licensed for trademark-style use on non-official products—see that folder’s README. The name and marks are **not** registered trademarks at this time.
