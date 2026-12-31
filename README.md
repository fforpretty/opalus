# Virelai

[English](README.md) | [简体中文](README.zh-CN.md)

**v0.8.4 Early Access** — an **open-source** (GPL-3.0) Windows workbench for novelists and long-form writers.

Virelai is **not just a Markdown editor**. One desk for **manuscript**, **worldbuilding**, **stages**, and **optional AI**—your files stay local by default.

<p align="center">
  <img src="assets/brand/virelai-mark.png" alt="Virelai mark" width="128" />
</p>

**Site:** [opalus.ink](https://opalus.ink) · **Source:** [fforpretty/virelai](https://github.com/fforpretty/virelai) · **Downloads:** [GitHub Releases](https://github.com/fforpretty/virelai/releases/latest)

## Why Virelai

| Pillar | What it means |
|--------|----------------|
| **Local-first** | Writing and Knowledge work offline. Your SQLite file is the system of record—no account required to write. |
| **One desk for story + lore** | Chapters and worldbuilding live together; link characters and places back to the manuscript. |
| **Stages, not cloud sync** | Save whole-manuscript snapshots, branch endings, switch, compare, and merge by chapter—without real-time multi-device sync. |
| **Replaceable AI** | Agent / Simulation use **your** provider. Writes are visible, confirmed, and WRITE changes are undoable. |
| **Backups you own** | One Backup / Restore flow (optional encryption). Drive upload is *your* encrypted package—**not** live sync. |
| **Open desktop** | GPL-3.0 source; Windows x64 via direct download (not app stores). |

## Modules (v0.8.4)

| Area | What you can do |
|------|-----------------|
| **Writing** | Book or web-serial format; volumes & nested chapters; Markdown; **stages** (branch / switch / compare / chapter-pick merge); import/export |
| **Knowledge** | Types, entries, tags, relationship graph, chapter links, cross-project picks |
| **Scratch & brief** | Workspace notepad + four-kernel story brief; attach to Agent; included in DB backup |
| **Agent** | Docked multi-chat over **saved** project content; proposes writes you confirm |
| **Simulation** | Beta Roleplay with Knowledge cast (single / multi-character) |
| **Data** | Local backup/restore (optional `.vlbackup` encryption); optional upload to **your** Google Drive |

## Product previews

Illustrative UI layouts (Cream Gallery). Real window chrome may differ slightly.

| Writing | Knowledge |
|:--:|:--:|
| ![Writing](site/media/screenshots/01-writing.png) | ![Knowledge](site/media/screenshots/02-knowledge.png) |
| **Agent** | **Simulation (Roleplay)** |
| ![Agent](site/media/screenshots/03-agent.png) | ![Simulation](site/media/screenshots/04-simulation.png) |

<p align="center">
  <img src="site/media/screenshots/05-backup.png" alt="Backup messaging" width="720" />
</p>

## Status (Early Access)

- **Virelai v0.8.4 Early Access** for **Windows x64**
- Installer: **`Virelai_0.8.4_x64-setup.exe`** from **[GitHub Releases](https://github.com/fforpretty/virelai/releases)** (also linked from [opalus.ink](https://opalus.ink))
- **Direct distribution only** — not listed on Microsoft Store or other app stores
- **No Authenticode code signing** yet — Windows SmartScreen may warn on first run
- **In-app updates** via GitHub Releases (`latest.json`, ed25519-verified)
- **Optional** account identity in Settings (not required for local writing)
- Core **Writing** and **Knowledge** work **offline**
- **Agent** / Simulation need a configured AI provider (and network when that provider is remote)

Known gaps: [`docs/user/LIMITATIONS.md`](docs/user/LIMITATIONS.md).

## Features (detail)

### Writing

- New projects choose **Book** (front / body / back) or **Web serial** (body only); format is fixed after create
- Outline rail: **Outline | Stages**; volumes, independent chapters, nesting, drag reorder/relocate
- Markdown editor with autosave; body fonts (presets + import), size, line spacing
- **Manuscript stages:** save a whole-manuscript snapshot; branch; switch back; compare; merge by picking chapters (up to 100 stages per project)
- Character counts in the editor; saved counts feed Statistics
- Find & replace (**Ctrl+F** / **Ctrl+H**), undo/redo, in-app context menus
- Import **.txt** / **.md** / **.docx** / **.pdf** or paste; export project / section / chapter to **PDF**

### Knowledge

- Built-in and custom types, entries, tags, and relationships
- Seeded fields on built-in types; collapsible entry detail
- Project **relationship graph**; chapter ↔ knowledge links from Writing
- Destructive deletes confirm in the app UI

### Scratch, brief & Statistics

- Workspace notepad + four-kernel story brief; attach to Agent; included in DB backup
- Local progress board (totals, activity, per-project, recent edits)—no cloud analytics

### Agent (docked rail)

- Multi-chat in local SQLite; ask/search **saved** chapters and knowledge
- Open a project, chapter, or entry in the matching workspace
- Attach files or long pastes; propose imports and other writes
- **WRITE** applies with an undo strip; **DANGER** needs strong confirmation

### Story Simulation (Beta)

- Roleplay with Knowledge cast, director notes, archive/unarchive
- Regenerate / Continue / Edit & Resend; recoverable reply versions
- Session memory (manual or Auto/Hybrid); optional **My identity**; Stop aborts in-flight requests

### Data

- Settings → **Backup / Restore** (optional password encryption on export)
- Restore accepts plain SQLite or encrypted `.vlbackup`
- Optional **Google Drive** upload of encrypted packages when signed in — **not** sync
- API keys in **Windows Credential Manager** (not plaintext in SQLite)

## Install (Windows x64)

1. Open **[GitHub Releases latest](https://github.com/fforpretty/virelai/releases/latest)** (or the **v0.8.4** Release).
2. Download **`Virelai_0.8.4_x64-setup.exe`**.
3. Run the installer. If **SmartScreen** appears, choose **More info** → **Run anyway** only if you trust this official Release.
4. First launch creates the local database under `%APPDATA%\com.virelai.app\`.

### System requirements

- Windows **x64**
- **WebView2** runtime (Edge WebView2). If missing, first install may need **network** to obtain it.
- Optional: network for remote AI providers, in-app updates, and Drive backup

### Uninstall

- Default uninstall **keeps** application data (including the database).
- Choosing **delete application data** typically removes Roaming/LocalAppData for `com.virelai.app` — treat that as destructive.
- **API keys in Credential Manager are not reliably removed** by uninstall. Clear keys in Settings first when possible.

## Privacy & security

- **Database:** `%APPDATA%\com.virelai.app\virelai.sqlite`
- **Logs (typical):** `%LOCALAPPDATA%\com.virelai.app\logs\`
- Writing and knowledge stay in the local SQLite file
- **Agent** sends only materials that enter the prompt to **the provider URL you configure**
- Unsaved editor drafts are not included in model context by default
- **API keys** live in the **Windows Credential Manager** (`com.virelai.app.ai-provider`)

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

## What's new in v0.8.4

Manuscript **stages** (branch / switch / compare / chapter-pick merge), **Book | Web serial** writing format, and a unified **Backup / Restore** entry with optional encryption. Full notes: [`docs/user/RELEASE_NOTES.md`](docs/user/RELEASE_NOTES.md).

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

- `src-tauri/target/release/virelai.exe`
- `src-tauri/target/release/bundle/nsis/Virelai_0.8.4_x64-setup.exe`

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
