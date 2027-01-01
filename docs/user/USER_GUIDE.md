# Virelai —User Guide

**Audience:** Early Access users installing from [GitHub Releases](https://github.com/fforpretty/virelai/releases) (direct download; not app stores), and developers who build from source.

Virelai is a **desktop writing and project knowledge application**. You organize novels (or other long-form work) with volumes and chapters, keep worldbuilding in a project knowledge base, and optionally use the docked **Agent** rail with materials grounded in **saved** project content.

This guide describes **behavior that exists in Virelai v0.8.6 Early Access**. See [`LIMITATIONS.md`](./LIMITATIONS.md) for what is out of scope.

---

## 1. What is Virelai?

**Characteristics**

| Trait | Meaning |
|-------|---------|
| **Local-first** | Writing and Knowledge work offline; local SQLite is the system of record; no account required to write. |
| **One workbench** | Manuscript, lore, scratch/brief, Agent, and Simulation share one Windows app. |
| **Stages ≠ sync** | Whole-manuscript snapshots (branch / switch / compare / chapter-pick merge)—not real-time multi-device sync. |
| **Replaceable AI** | You configure the provider; WRITE is visible and undoable; DANGER needs confirmation. |
| **Backup you own** | One Backup / Restore entry (optional encryption); Drive is optional encrypted backup only. |

**What you can do**

- Manage **projects** (Book or Web serial), **volumes**, and hierarchical **chapters** with Markdown (find/replace, undo/redo, in-app menus).
- Use the writing rail **Outline | Stages**: save snapshots, branch, switch, compare, merge by chapter.
- Maintain **knowledge** (types, entries, tags, relationships, graph) and link entries to chapters.
- Use **Scratch / Brief** (notepad + four-kernel story brief); attach to Agent; included in DB backup.
- Use the docked **Agent** over **saved** content; propose writes only after you confirm.
- Run **Story Simulation** (Beta) Roleplay with Knowledge cast.
- **Back up / restore** from Settings (plain or encrypted `.vlbackup`); optional Drive upload of encrypted packages.

Your writing and knowledge live in a **local SQLite database**. An **optional** account enables Drive backup identity; it is **not required** for writing or knowledge. **Virelai does not provide real-time cloud sync.**

Virelai is **not** an AI novel mill and **not** a collaboration cloud. Q&A lives in the **Agent** rail.

Release notes: [`RELEASE_NOTES.md`](./RELEASE_NOTES.md). Virelai application source is GPL-3.0-only (see [`LICENSE`](../../LICENSE)); third-party OSS attribution for builds lives in [`THIRD_PARTY_NOTICES.md`](../../THIRD_PARTY_NOTICES.md).

---

## 2. Getting Started

### Install from GitHub Releases (recommended for most users)

Virelai is distributed **directly** via [GitHub Releases](https://github.com/fforpretty/virelai/releases) and [opalus.ink](https://opalus.ink). It is **not** listed on Microsoft Store or other app stores.

When a **v0.8.6** Release is published on [GitHub Releases](https://github.com/fforpretty/virelai/releases):

1. Open the **[GitHub Releases](https://github.com/fforpretty/virelai/releases)** page.
2. Download **`Virelai_0.8.6_x64-setup.exe`** (Windows x64).
3. Run the installer.

**SmartScreen (unsigned installer):** Virelai Early Access builds are **not code-signed**. Windows may show **“Windows protected your PC—*. If you downloaded the file from the official [GitHub Releases](https://github.com/fforpretty/virelai/releases) page, you can choose **More info** →**Run anyway**. Do not run installers from unknown mirrors.

**WebView2:** The desktop UI needs the **WebView2** runtime. The NSIS installer uses Tauri’s **download bootstrapper**. If WebView2 is missing, the first install may need **network access** to download it. Offline machines without WebView2 already installed may fail until WebView2 is installed manually.

### Build and run from source (developers)

1. Install Node.js, Rust (Windows **MSVC** toolchain), and ensure WebView2 is available.
2. Clone the repository and run `npm install`.
3. Development: `npm run tauri dev`. Release bundle: `npm run tauri build`.

### Updates (in-app)

Builds that include the updater can check [GitHub Releases](https://github.com/fforpretty/virelai/releases) after launch (optional; Settings → About) and prompt when a newer version exists. Download and install run **only after you confirm**. Packages are verified with an embedded ed25519 public key. Installers are still not Authenticode-signed, so SmartScreen may appear. See [`LIMITATIONS.md`](./LIMITATIONS.md).

### First launch and data location

On first successful start, Virelai opens (or creates) a database under:

- Windows: `%APPDATA%\com.virelai.app\virelai.sqlite`  
  (typically `C:\Users\<you>\AppData\Roaming\com.virelai.app\virelai.sqlite`)

Logs (when file logging starts) usually go under:

- `%LOCALAPPDATA%\com.virelai.app\logs\`

### Create a project and open a workspace

1. Create a project from the Writing or Knowledge project flows.
2. Open **Writing** for volumes and chapters, or **Knowledge** for entries and structure.
3. Select a project when you want Writing / Knowledge editors scoped to that work. The **Agent** can also address projects by name without a separate “bind—step.

---

## 3. Writing

### Projects, outline, volumes, and chapters

- **Projects** hold one body of work. You can create, rename, and archive projects (archived projects limit writes). The project list toggles between **Active** and **Archived** views (they are not mixed).
- When you **create** a project, choose a **writing format** (immutable afterward): **Book** (成书) or **Web serial** (网络连载). Existing projects are books.
- The writing rail has two views: **Outline** (大纲) and **Stages** (阶段).
- **Outline:** **Book** projects have **Front** (前置), **Body** (正文), and **Back** (后置). **Web serial** projects show only **Body** (volumes and chapters); front/back matter and related export are not available. Project PDF for a web serial exports the body.
- **Stages:** Manually save a **snapshot of the whole manuscript** (writing only—not knowledge). You can **branch** from a stage, **switch** the working copy back to a stage (confirm if the editor is dirty), **compare** chapters, and **merge** by choosing keep working / use stage / keep both (or append stage-only chapters). Each project holds up to **100** stages; delete old ones to free slots. Stages travel with normal database backups.
- **Body volumes** group chapters inside the body section. You can also create **independent body chapters** with no volume (they appear as roots in Body). New drafts often start as independent chapters.
- **Front / Back** hold publishing pages: add built-in roles (title page, TOC, preface, afterword, appendix, …) or a **custom page** with your own title.
- **Chapters** can be nested. The editor stores Markdown in the chapter’s saved `content`.
- Drag a volume or chapter row to **reorder**. Drag a chapter onto another volume (or into Body as an independent root) to **relocate** it; the subtree moves with it.

### Markdown editing and saving

- Edit chapter text in the built-in Markdown editor.
- While you type, Virelai **autosaves after a short idle delay** when autosave is enabled in Settings. It also saves when you switch chapters or leave the writing workspace through the normal leave flow (including prompts when there are unsaved changes).
- **Ctrl+S** (or **Meta+S**) triggers the same save path when a workspace save handler is active.
- **Undo / redo** are available for chapter edits (editor history).
- Right-click the editor for an **in-app context menu** (cut / copy / paste / select all, find, replace, add selection to Agent chat). If the selection matches a knowledge entry name in the project, **Open in Knowledge** appears.
- Chapter body **font**, **size**, and **line spacing** come from Settings → Editor (see §7).
- **Insert images** from the editor toolbar, or paste / drag image files into the chapter body (PNG, JPEG, WebP, GIF; about **5 MiB** each). Right-click an image to **export** it to a file or **delete** it from the chapter. Images are stored in the project database and referenced in Markdown as `virelai-media://…`; they are included in local / encrypted / Drive backups with the SQLite file. There is no separate media library in this build.
- In the **Agent** rail you can paste or attach images (up to three per message) for analysis; they appear in the chat transcript and can be **exported** via right-click. Chapter chips still send text only; analyzing a chapter figure means attaching that image in Agent (or describing it), not relying on the Markdown link alone.

Autosave lowers the chance of losing work; it is **not** a guarantee against crash or forced quit before the last save finishes. For important edits, use **Ctrl+S** and wait for a successful save.

Theme (light / dark / system), **interface text size**, and UI language (zh-Hans / en-US) are configurable in Settings and persist locally. Editor preferences (autosave, delay presets, body font / size / line spacing, custom font import, find match-case default), workspace pane defaults, close-to-tray, and Agent rail expand-by-default also persist locally on this computer. They are **not** included in database backup/restore.

### Find and replace

In an open chapter editor:

1. Press **Ctrl+F** (find) or **Ctrl+H** (replace), or use the context menu.
2. Enter the query (optional: match case). Use previous / next to move between matches.
3. In replace mode, set the replacement text, then **Replace** or **Replace all**.

Find/replace operates on the chapter body in the editor. Save as usual after edits.

### Importing text into chapters

With a writable project open in Writing:

1. In the volume/chapter rail, choose **Import**.
2. Pick one or more **.txt**, **.md**, **.docx**, or **.pdf** files (multi-select), or paste text into the Paste tab.
3. Choose the destination: **independent chapters** (no volume) or a body volume. Optionally split Markdown by `#` / `##` headings into multiple chapters (applies per file).
4. Review the combined preview, then confirm. Virelai creates the chapter(s) in selection order and opens the first one when possible.

PDF and Word imports keep **plain text only** (no layout, images, or styles).

### Exporting to PDF or Word

From an outline download button, open the export dialog (same idea as Import):

1. Choose the **scope** (project, body, front/back, a volume, or a chapter).
2. Choose the **format** (**PDF** or **Word (.docx)**).
3. Confirm and pick a save path.

PDF uses a system Chinese-capable font when available, with first-line indent, chapter page breaks, and page numbers. Word is better when you need further editing. Markdown markers are lightly stripped; chapter illustrations stored as `virelai-media://` refs are embedded when available. This is not a typeset print pipeline.

### Voice dictation

Optional mic buttons in the **chapter editor toolbar** and **Agent composer** record a short clip (about 60 seconds). Under **Settings → AI & Agent → Voice dictation**, choose **Cloud** (enabled Provider with Supports transcription + API key) or **Local** (on-demand whisper.cpp + multilingual base model in AppData; audio stays on device). Cloud OpenAI-compatible endpoints use `/v1/audio/transcriptions`; when the Provider base URL is DeepSeek’s official host (`api.deepseek.com`), Virelai routes to `/v1/tools/asr` automatically. Core writing still works offline without this.

### Inline continuation

In the chapter editor, **Alt+W** requests a ghost continuation at the caret (always available when a Provider is configured). Optionally enable **full-auto** under the writing aids rail so suggestions appear after a short caret pause. **Tab** accepts the full ghost text and can immediately request the next segment; empty or echo replies fail softly without a protocol error banner. Continuation may use chapter-linked story/knowledge summaries when those links exist. Preferences for auto mode live under the writing aids rail tip/toggle (manual Alt+W stays on).

### Writing aids rail

With a chapter open, the right rail’s writing-aids area covers related knowledge (manual tip always shown; auto suggestions behind a toggle), plus linked and suggested entries. The old chapter “status: draft” strip is not shown in the rail header.

### Agent (writing-related)

The **Agent** panel is a multi-chat column: create or switch chats, then ask about any project by name. You can **Attach file**, paste a long block (about **500+** characters)—Virelai stages that paste automatically—or **paste / attach images** (up to three) for vision analysis when your Provider supports it. Ask the Agent to import text into a project (independent chapters by default, or into a volume when you ask); WRITE tools run immediately and can be undone in chat. The Agent cannot open arbitrary disk paths—only dialog-selected or auto-staged pasted content.

### Statistics

Open **Statistics** in the sidebar for a local progress board: current stock totals, **added today / this week / this month** (length deltas on save), a daily activity chart (7 / 30 / 90 days), **effective editing time** (chapter editing, knowledge editing, and Agent chat typing; idle session split defaults to 2 minutes and is adjustable under Settings → Workspace), per-project writing and knowledge breakdowns, and a recent-edits list. **Added** and **net** are shown separately from focus time. Workspace (all projects) and per-project scopes are separate. Character activity starts when you save chapter changes; focus time starts when you edit chapters/knowledge or type in Agent chat. Older history is not invented. Chapter character counts use Unicode characters (including Markdown), matching the editor. All counts are local—no cloud analytics.

## 4. Knowledge

### Default types

New projects start with six **default types**. They belong to the project and are fully editable (rename, change field list, or delete). Names are localized in the UI when the English seed name is unchanged (for example Character / 角色).

| Name | Role |
|------|------|
| **Character** | People in the story |
| **Location** | Places |
| **Event** | Events |
| **Object** | Important items |
| **Organization** | Groups and factions |
| **World Rule** | Rules of the fictional world |

Each default type has seeded **entry fields** (aliases, occupation, landmarks, and so on) in addition to name and a long-form summary. You can fill those fields on entries and change the field list on the type itself.

### Types, entries, tags, and relationships

- **Knowledge types** are per project. You can define schema fields of type `text`, `textarea`, `number`, or `boolean`, then edit those values on entries of that type.
- **Entries** belong to one project and one type. Draft edits support **undo / redo** in the Knowledge workspace when available.
- **Tags** are per project and can be attached to knowledge entries.
- **Relationships** can connect knowledge entries to each other and connect **chapters** with **knowledge entries**, within the same project.
- **Destructive deletes** (types, tags, entries, relationships) open an **in-app confirmation** dialog; the delete runs only after you confirm.

### Relationship graph

Knowledge workspaces can show a **relationship graph** column (project nodes and edges, optional suggested links).

- Click a node to select it (and open a knowledge entry when offered); empty canvas click clears the local selection.
- Drag a node to move it. Dragging alone does not pin it—the layout can still pull it afterward.
- Double-click a node to pin its position; double-click again to unpin. Right-click also offers pin / unpin.
- Hover or focus within the graph column to emphasize neighbors (dim other nodes). When the graph column is not active, nodes stay at full visibility.

### Knowledge Library

The Knowledge **Library** view is a **cross-project read catalog** of entries. Create/edit/delete still happen in each entry’s source project. Simulation cast can snapshot characters from any project via this catalog.

---

## 5. Story Simulation (Beta)

Open **Simulation** in the sidebar (marked **Beta**). Sessions belong to a project and use your configured AI provider (same Settings → AI Provider as Agent). Simulation does **not** write chapter bodies and does **not** share Agent chats. From the Agent you can ask to create or open a Simulation session and manage cast/memory structure; **turns** (send / regenerate / continue) still happen only in the Simulation workspace.

### Create a session

1. Pick a project, then **New session**.
2. Choose **Roleplay** or **Scene Simulation**.
3. Add at least one **NPC** cast member from Knowledge before sending (sessions may be created empty).
4. Optional: set session instructions / scene brief, memory mode, and (Scene only) story length.

Legacy Character RP / Multi RP sessions still open and display as Roleplay. Interactive Story is not available.

### Cast

- Cast cards are **snapshots** taken when you add or refresh a character. Editing the Knowledge entry later does not change the card until you refresh.
- You can pick characters from the current project or from the Knowledge Library (other projects). Snapshots stay in the Simulation session; they do not create a shared mutable lore store.
- Click a cast name (or player-identity name) to open the source Knowledge entry when one exists.

### Roleplay: My identity

Optional **My identity** panel (Roleplay only):

- Hand-write a summary and fields, or import from a Knowledge entry.
- At most one identity per session; that entry cannot also be an NPC in the cast.
- The snapshot is **session-only** (no write-back to Knowledge). The model must not speak or act as you.
- Scene Simulation has no player avatar — you steer as writer/director.

### Scene settings

Scene brief and SceneConfig fields (location, time, atmosphere, and so on) apply to **later turns only**. Changing them does not rewrite past messages or refresh cast snapshots.

### Turns

- Send a user turn (optional per-turn director notes). While generating, **Stop** aborts the in-flight provider request and stores a cancelled assistant row.
- On the **latest** complete assistant turn of an **active** session: **Regenerate**, **Continue**, or **Edit & Resend**. Older turns are not editable; there is no multi-branch timeline UI.
- Reply versions are recoverable; switching the active version also restores the linked user (± director) input for that turn.
- Edit & Resend versions author input and turn director notes; it does not edit Scene Brief or Session Instructions from that control.

### Session memory

Memory mode (Inherit / Auto / Hybrid / Off) applies to Roleplay and Scene:

- Confirmed memories can inject into later prompts while their source assistant reply is still the **active complete** version.
- **Auto** may extract after a successful turn; **Hybrid** leaves candidates for you to confirm (candidates never inject until confirmed).
- Settings → Workspace can set a default Simulation memory mode for new sessions.

### Story length (Scene only)

Short / Medium / Long apply hard caps on generated scene text (~8k / ~25k / ~60k characters). **Unlimited** has no hard stop. Near the cap the UI warns; at/over the cap **Send** and **Continue** are blocked (you can still raise the tier, Regenerate, or Edit & Resend). Roleplay ignores length caps.

### Archive

Archive a session to make it read-only; unarchive to continue. Destructive deletes confirm in the app UI.

---

## 6. Search (via Agent)

There is **no** separate Search dialog in the header. Project search runs through the **Agent** rail (keyword / substring matching on **saved** content).

### Fields

- **Chapters:** `title`, `content`
- **Knowledge entries:** `name`, long-form summary (`content`; list preview derived from it)

Matching is **keyword / substring** based, not semantic search.

### Results and filters

- Merged results are capped at about **100** hits (chapters are preferred in ordering).
- The Agent search path is **query-only**. **Type and tag filters are not available in the UI.**

### Opening the Agent for search or ask

- Use the **Agent** toolbar / header icon (pressed = open) to show or hide the Agent rail; the companion **navigation** icon works the same way for the left sidebar.
- **Ctrl+K** focuses the Agent input (when no other modal dialog layer is open). See [Keyboard Shortcuts](#9-keyboard-shortcuts).
- With a project in focus, the Agent placeholder invites you to search or ask about that project; unbound (“Global— mode lets you ask about projects by name.

---

## 7. Agent

### Settings overview

Open **Settings**. Use the **search box** in the settings sidebar to jump to a matching option.

Sections:

- **General** — theme, **interface text size**, UI language, **close to system tray**
- **Editor** — autosave and delay (1s / 2s / 5s / 10s); chapter body **font** (serif / sans / song / kai / hei, or an imported `.ttf` / `.otf` / `.woff` / `.woff2`); body size and line spacing; find match-case default
- **Workspace** — default Writing/Knowledge/Simulation panes; focus ring / idle; **Reset workspace layout**
- **AI & Agent** — expand Agent rail by default; allow relationship writes; simulation memory default; AI provider configs
- **Account** — optional sign-in (not required for core writing/knowledge)
- **Data** — backup/restore (optional encryption to `.vlbackup`), optional Google Drive backup; **Open data folder**
- **About** — version, check for updates, feedback link

### Configure a provider (required for model features)

1. Open **Settings → AI Provider** (under AI & Agent).
2. Create or edit an OpenAI-compatible provider (display name, base URL, model).
3. Set an API key. The key is stored in the **Windows Credential Manager** (service name: `com.virelai.app.ai-provider`). The app shows whether a key is saved; it does **not** show the secret again.
4. Enable the provider you want to use (at most one enabled provider in the current design).

### What the Agent does

- Keeps **multiple chat sessions** in local SQLite (create / switch / delete).
- Can **search** and **ask** about **already saved** chapter and knowledge content. **Unsaved editor drafts are not included**—save first if you need recent edits in context.
- Can list **sources** that were inserted into model context when the ask path returns them.
- Can **open** a writing project, chapter, knowledge entry, or Simulation session in the UI when those navigation tools succeed (you should land on the matching workspace view).
- Can manage Story Simulation **structure** (sessions, cast, memories) and open a session; it does **not** send Simulation turns — play those in the Simulation workspace.
- Can **apply WRITE tools immediately**, then show a review strip to **undo** one or all changes from that run (undo survives restart for about 7 days). **DANGER** deletes still need strong confirmation first.
- Writing structure tools match the outline: list/create **volumes**, create chapters with optional `volume_id` (omit for an independent body chapter), relocate chapters, regenerate TOC, and read `parent_id` / `role` / `matter` on chapter lists.
- After a confirmed mutation, Writing / Home / Knowledge refresh so new content appears without remounting the page.
- Restoring a database backup clears Agent chat sessions (see Limitations).

### Attach chapters as context (like pinning files in a chat)

You can hang up to **three saved chapters** on the current Agent chat so the next questions prioritize those chapters:

1. In Writing, open a chapter and choose **Send to Agent**, or
2. In the Agent footer, use **Add chapter** (needs an open writing project) or **Add current chapter** when a chapter is open in Writing.

Attached chapters appear as chips above the input. Click a chip title to open it in Writing; remove a chip anytime. Opening another chapter does **not** auto-replace your chips. Attaches are per chat session in memory (cleared after Restore or app restart).

### Privacy and network

- Materials included in prompts are sent to **the base URL you configured**. Remote providers leave your machine over the network.
- You can **Clear key** from the provider row in Settings. Deleting a provider configuration also tries to remove its credential. If clearing fails, use **Windows Credential Manager** afterward.

---

## 8. Backup and Restore

Open **Settings → Data**.

### Backup

1. Choose **Backup**.
2. Optionally enable **Encrypt backup** (creates a password-protected `.vlbackup`; if you lose the password, the file cannot be recovered).
3. Pick a destination file path that **does not already exist**.
4. If the file already exists, backup **fails without overwriting** it.
5. For encrypted backups, set a password (at least 8 characters) when prompted.

A plain backup is a consistent SQLite snapshot of the live database, including chapter illustrations. Prefer keeping backups outside the install folder, on a volume that supports normal file linking (some FAT/network locations may fail the backup publish step).

### Restore

1. Choose **Restore** and select a backup file (`.sqlite` / `.db`, or encrypted `.vlbackup`).
2. For `.vlbackup`, enter the password used when the backup was created.
3. Confirm the in-app warning: restore **replaces your current local database**.
4. Stay on Settings while restore runs. Navigation away is blocked during an in-flight restore.
5. On **success**, you remain on **Settings**, the workspace **project selection is cleared**, and Agent in-flight project-scoped work is invalidated. Pick a project again before continuing to write.

If restore validation fails, or the app reports that the database could not be recovered, follow the on-screen message. Do not assume the database was restored safely when the UI says otherwise.

### Google Drive (optional)

If you sign in under **Account** and connect Google Drive, you can upload/list/restore encrypted packages from **your** Drive. Virelai does **not** keep devices in sync automatically—you restore when you choose.

### Uninstall and leftover data

When using the GitHub Release NSIS installer (or one you built yourself):

- **Default uninstall keeps application data** (including the database under `%APPDATA%\com.virelai.app\`).
- If you explicitly choose to **delete application data**, that **typically removes** the app’s Roaming and LocalAppData folders for `com.virelai.app` (database and usual logs). Treat that as destructive—not a guarantee re-verified on every machine.
- **API keys in Windows Credential Manager are not removed by uninstall.** Clear keys in Settings before uninstall when possible, or remove leftovers in Credential Manager afterward.

---

## 9. Keyboard Shortcuts

These shortcuts are **in-app** behaviors while Virelai is focused. They are not global OS hotkeys.

| Shortcut | Behavior | When it applies |
|----------|----------|-----------------|
| **Ctrl+S** / **Meta+S** | Requests save on the active Writing or Knowledge save handler | Workspace save source is registered; ignored during IME composition; if a modal dialog layer is open, the browser “Save Page” action is blocked but content save is not run |
| **Ctrl+F** / **Meta+F** | Opens find in the chapter editor | Chapter editor focused |
| **Ctrl+H** / **Meta+H** | Opens find & replace in the chapter editor | Chapter editor focused |
| **Alt+W** | Requests inline continuation (ghost text) at the caret | Chapter editor focused; needs a configured AI Provider |
| **Tab** | Accepts the full inline continuation ghost (and may chain the next segment) | When a continuation ghost is visible in the chapter editor |
| **Ctrl+K** | Focuses the Agent input | **Ctrl only** (Meta+K is not treated as this shortcut); ignored while a modal dialog layer is open |
| **Escape** | Dismisses the topmost app dialog (forms, confirmations, etc.) | Only the top dialog layer; busy dialogs may swallow Escape without closing |

---

## Related documents

- [`RELEASE_NOTES.md`](./RELEASE_NOTES.md) — what changed in each Early Access release
- [`LIMITATIONS.md`](./LIMITATIONS.md) — what is not supported yet
- [`TROUBLESHOOTING.md`](./TROUBLESHOOTING.md) — common failures
- Repository `README.md` / `README.zh-CN.md` — overview and install summary
