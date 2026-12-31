# Virelai — Data Model

**Version:** 0.4  
**Status:** Aligned through Phase 5 AI metadata; Phase 7 Agent persistence; Knowledge Library (ADR-036); Story Simulation sessions through 1.5.5 (migrations `0018`–`0021`)

## 1. Overview

Virelai uses SQLite as its primary structured data store.

The data model is designed around two major domains:

1. Writing Management
2. Knowledge Management

Both domains belong to the same local workspace and can be connected through explicit relationships.

There is no in-memory or temporary substitute for these tables. Schema changes go through migrations. The database connection and migration runner exist from Phase 0. Business tables are created in the phase that ships the corresponding feature.

The MVP does not include timeline or campaign entities. Knowledge **entries remain project-owned**; Library is a cross-project **read catalog** inside Knowledge (ADR-036), not a separate entity store or module.

## 2. Core Entities

### 2.1 Project

Represents an independent writing project.

Fields:

| Field | Type | Description |
|---|---|---|
| id | UUID | Primary identifier |
| name | TEXT | Project name |
| description | TEXT | Project description |
| status | TEXT | Project status |
| writing_format | TEXT | `book` or `web_serial` (migration `0037_project_writing_format`; immutable after create; existing rows default to `book`) |
| created_at | DATETIME | Creation time |
| updated_at | DATETIME | Last modification time |

A project can contain multiple volumes and knowledge entries.

**Writing format:** `book` keeps the front / body / back outline (`ensure_book_sections` may create system front/back volumes). `web_serial` is body-only: the writing outline does not show or create front/back matter, and `ensure_book_sections` / matter-chapter APIs reject the project.

### 2.1.1 Manuscript stages (ADR-050)

**Status:** Migration `0038_manuscript_stages`.

Project-scoped **whole-manuscript snapshots** with a DAG of stages and named branches. Knowledge / tags / relationships are not snapshotted. Soft cap **100 stages per project**.

| Table | Role |
|---|---|
| `manuscript_branches` | Named pointers (`Main` primary + forks); `head_stage_id` |
| `manuscript_stages` | Snapshot nodes: `parent_id`, optional `merge_parent_id`, `branch_id`, title, chapter/word counts |
| `manuscript_stage_volumes` / `manuscript_stage_chapters` | Copied volume + chapter rows (ids preserved; full Markdown bodies) |
| `manuscript_project_state` | `active_branch_id`, `based_on_stage_id` for the working copy |

Switching a stage replaces working `volumes` / `chapters` and clears chapter-linked relationships. Merge is chapter-select only, then auto-saves a merge stage. Media BLOBs stay in `media_assets`; Markdown may keep `virelai-media://` refs.

### 2.2 Volume

Represents a volume or major section within a project.

Fields:

| Field | Type | Description |
|---|---|---|
| id | UUID | Primary identifier |
| project_id | UUID | Parent project |
| title | TEXT | Volume title |
| description | TEXT | Description |
| matter | TEXT | `front` / `body` / `back` (default `body`; migration `0032_book_matter`) |
| sort_order | INTEGER | Display order within the same matter |
| created_at | DATETIME | Creation time |
| updated_at | DATETIME | Last modification time |

A volume belongs to one project and contains multiple chapters. Listing and PDF export order volumes as front → body → back for `book` projects. User-created volumes are always `body`. Each **book** project has at most one system front volume and one system back volume (created by `ensure_book_sections`); those cannot be deleted. Front/back **pages** (title page, copyright, TOC, …) are **not** auto-seeded — add them from the outline when needed. **Web serial** projects never create those system volumes; project PDF export is body-only.

### 2.3 Chapter

Represents a chapter or nested writing section.

Fields:

| Field | Type | Description |
|---|---|---|
| id | UUID | Primary identifier |
| project_id | UUID | Parent project |
| volume_id | UUID | Parent volume, **nullable** (migration `0033_chapter_volume_optional`) |
| parent_id | UUID | Parent chapter, nullable |
| title | TEXT | Chapter title |
| content | TEXT | Markdown content |
| sort_order | INTEGER | Display order |
| status | TEXT | Draft / In Progress / Completed |
| role | TEXT | Nullable publishing role (migration `0032_book_matter`) |
| word_count | INTEGER | Word count |
| created_at | DATETIME | Creation time |
| updated_at | DATETIME | Last modification time |

`volume_id` may be **NULL** for independent body-root chapters (and their descendants when nested under such a root). Front/back pages live under the system front/back volumes.

`role` values: `title_page`, `copyright`, `dedication`, `toc`, `preface` (front); `afterword`, `acknowledgments`, `appendix`, `author_bio` (back). Body chapters and **custom** front/back pages keep `role` null. Chapter summaries also expose derived `matter` (`front` / `body` / `back`): from the parent volume when present, otherwise `body` for independent chapters.

The parent_id field supports hierarchical chapters with multiple nesting levels.

Chapter content is stored as Markdown in `content`. Autosave updates `content`, `word_count`, and `updated_at` in one transaction. Nested chapters must belong to the same project; when the parent has a volume, the child must share that `volume_id`, and when the parent is independent (`volume_id` NULL), the child stays independent. `parent_id` must not form a cycle. `word_count` is Unicode character length of `content` (Markdown markers included). The table of contents is an editable chapter with `role = toc`; regenerate overwrites its content from the body outline on demand.

Inline illustrations use Markdown image links of the form `![alt](virelai-media://{media_assets.id})`. Bytes live in `media_assets` (ADR-046), not in `content`.

### 2.3.0 MediaAsset (`media_assets`)

**Status:** Migration `0036_media_assets` (ADR-046).

Project-scoped image BLOBs for chapter body illustrations.

| Field | Type | Description |
|---|---|---|
| id | UUID | Primary identifier |
| project_id | UUID | Owning project (`ON DELETE CASCADE`) |
| mime | TEXT | `image/png` \| `image/jpeg` \| `image/webp` \| `image/gif` |
| byte_size | INTEGER | Payload length in bytes |
| sha256 | TEXT | Hex digest; unique with `project_id` for dedupe |
| bytes | BLOB | Image payload |
| created_at | TEXT | Creation time (ISO) |
| updated_at | TEXT | Last modification time (ISO) |

Import rejects unsupported types and payloads over **5 MiB**. Orphan rows (unreferenced after Markdown edits) are not auto-GC’d in this slice.

### 2.3.1 WritingDayStats

Daily writing activity aggregates (migration `0014_writing_day_stats`). Rows are upserted in the same transaction as a chapter body save when content actually changes.

| Field | Type | Description |
|-------|------|-------------|
| day | TEXT | Local calendar day `YYYY-MM-DD` |
| project_id | TEXT | Project id (no FK; retained after project delete) |
| chars_added | INTEGER | Sum of `max(0, new_n - old_n)` |
| chars_removed | INTEGER | Sum of `max(0, old_n - new_n)` |
| net_chars | INTEGER | Sum of `new_n - old_n` |
| save_events | INTEGER | Number of content-changing saves |

Primary key: `(day, project_id)`. History is not backfilled for days before tracking began.

### 2.3.2 WritingFocusSessions

Effective activity sessions (migrations `0015_writing_focus_sessions`, `0016_writing_focus_activity_kinds`). Rows are written when a user focus session ends (idle beyond the Settings threshold, default 120s; or target switch, leave, or unload)—not from `save_chapter_content`. Sources: chapter editor body changes, knowledge entry draft edits, and Agent composer typing. Agent WRITE tool mutations, import, and hydrate remounts do not create sessions.

| Field | Type | Description |
|-------|------|-------------|
| id | TEXT | UUID primary key |
| activity_kind | TEXT | `chapter` / `knowledge` / `agent` |
| project_id | TEXT | Project id (nullable for unbound Agent; no FK) |
| entity_id | TEXT | Chapter id, knowledge entry id, or Agent session id |
| started_at | TEXT | Session start (ISO UTC) |
| ended_at | TEXT | Session end (ISO UTC) |
| active_seconds | INTEGER | Sum of inter-edit gaps within the idle threshold (monotonic clock) |
| added_chars | INTEGER | Char/fingerprint adds for this local day |
| removed_chars | INTEGER | Char/fingerprint removes for this local day |
| local_day | TEXT | Local calendar day `YYYY-MM-DD` for this segment |
| status | TEXT | `completed` (idle end) or `interrupted` (leave/switch/unload) |

Sessions that cross local midnight are stored as one row per local day. Crash without a successful persist does not invent missing time.

### 2.4 KnowledgeType

Defines the types of knowledge entries.

Default types (Character, Location, Event, Object, Organization, World Rule) are **seeded per project** on create (`default_knowledge_types`, migration `0017`). They are ordinary project-scoped rows: `is_builtin = false` and `project_id` required. Users may rename, edit `schema`, or delete them.

Legacy global builtins (`is_builtin = 1`, `project_id` NULL) are migrated once into each existing project by `0017` / Rust migrate; new installs should not retain global builtin rows.

Fields:

| Field | Type | Description |
|---|---|---|
| id | UUID | Primary identifier |
| project_id | UUID | Required for all user-facing types (project-scoped) |
| name | TEXT | Type name |
| description | TEXT | Type description |
| is_builtin | BOOLEAN | Legacy flag; new project types are always `false` |
| schema | TEXT | JSON custom field definitions (see below) |
| created_at | DATETIME | Creation time |

#### KnowledgeType.schema

`schema` is a JSON object stored as TEXT. Any project knowledge type may define and edit a field list. Default types ship with a **seeded** non-empty `schema` (from the former `0013` builtin schemas, now copied into per-project seeds) so entries can store structured `custom_fields` values.

Canonical empty schema: `{"fields": []}`. Legacy `{}` is treated as no custom fields (compatible with early seeds and creates).

Minimal shape:

```json
{
  "fields": [
    { "key": "age", "label": "Age", "type": "number" },
    { "key": "occupation", "label": "Occupation", "type": "text" },
    { "key": "personality", "label": "Personality", "type": "textarea" },
    { "key": "is_alive", "label": "Is Alive", "type": "boolean" }
  ]
}
```

Rules:

- Root must be a JSON object; `fields` must be an array.
- Each field requires `key`, `label`, and `type`.
- `key` is the stable identifier, unique within one schema; once created it must not be renamed in place.
- `label` is non-empty and may change without affecting stored entry values.
- `type` is only `text`, `textarea`, `number`, or `boolean`.
- Array order is the UI display order.
- No required flags, defaults, dependencies, conditional visibility, or field groups in MVP.
- Removing a field from `fields` does not cascade into entry `custom_fields` data.

Schema lives in the existing `schema` TEXT column (ADR-016). Built-in field lists are updated via migrations when the product seeds or revises them.

### 2.5 KnowledgeEntry

Represents a structured knowledge record. **Every entry must have a `project_id`.** Entries are never stored without a project. The Knowledge Library view (ADR-036) exposes a cross-project **read catalog** of these same rows; it does not create a second ownership model.

Fields:

| Field | Type | Description |
|---|---|---|
| id | UUID | Primary identifier |
| project_id | UUID | Parent project (required) |
| type_id | UUID | Knowledge type |
| name | TEXT | Entry name |
| summary | TEXT | Short description |
| content | TEXT | Main content |
| custom_fields | TEXT | JSON object of custom field values (see below) |
| created_at | DATETIME | Creation time |
| updated_at | DATETIME | Last modification time |

`type_id` must reference a knowledge type whose `project_id` matches the entry’s `project_id`.

#### KnowledgeEntry.custom_fields

`custom_fields` is a JSON object stored as TEXT. Keys match `schema.fields[].key`. Example:

```json
{
  "age": 25,
  "occupation": "Knight",
  "personality": "Quiet and cautious",
  "is_alive": true
}
```

Rules:

- Legacy `{}` is an empty object (no values set).
- A missing key means the field is unset; do not invent defaults on load or save.
- Value JSON types: `text` / `textarea` → string; `number` → number; `boolean` → boolean.
- Entry updates **merge**: form values overwrite keys managed by the current type schema; keys not in that schema must be retained.
- Deleting a schema field does not delete the orphan key in `custom_fields`.
- Changing a field’s `type` does not auto-convert or delete the stored value; UI must not silently clear incompatible values.
- Parse failure of existing JSON must not silently rewrite the column to `{}`.
- No new column or migration in Phase 3.4 (ADR-016).

Examples:

- Character: A protagonist or supporting character.
- Location: A city, country, or fictional region.
- Event: A historical or ongoing event.
- Object: An important item or artifact.
- Organization: A faction, guild, or institution.
- World Rule: A rule governing the fictional world.

### 2.6 Relationship

Connects knowledge entries and writing content in a single polymorphic table.

Fields:

| Field | Type | Description |
|---|---|---|
| id | UUID | Primary identifier |
| project_id | UUID | Redundant project scope (must match both endpoints) |
| source_type | TEXT | Source entity type |
| source_id | UUID | Source entity ID |
| target_type | TEXT | Target entity type |
| target_id | UUID | Target entity ID |
| relationship_type | TEXT | Free-text classification (trimmed, non-empty) |
| description | TEXT | Optional relationship description |
| created_at | DATETIME | Creation time |

MVP allowed `source_type` / `target_type` values: `chapter`, `knowledge_entry`.

Rules:

- Relationships are **directed** (`source → target`). The reverse direction is a separate row if needed; nothing is auto-mirrored.
- Self-links are forbidden (`source_type = target_type` and `source_id = target_id`).
- Uniqueness: `(source_type, source_id, target_type, target_id, relationship_type)` — the same pair may hold different `relationship_type` values.
- `project_id` is denormalized for listing and project guards. SQLite enforces `project_id → projects`. Rust RelationshipService must still verify both endpoints exist, belong to that project, and use allowed types. Polymorphic `source_id` / `target_id` have no ordinary foreign keys.
- Deleting a chapter or knowledge entry must remove dependent relationship rows in the **same write transaction** (implemented in service delete paths, not by polymorphic FKs).

Examples:

- Chapter → Character: mentions
- Chapter → Location: takes_place_in
- Character → Location: lives_in
- Character → Character: related_to
- Event → Character: involves

See ADR-010 and ADR-015.

## 3. Additional Entities

### 3.1 Tag

Stores reusable tags scoped to a project.

Fields:

- id
- project_id
- name
- created_at

Tag names are unique within a project (case-sensitive after trim). Tags are not shared across projects.

### 3.2 KnowledgeEntryTag

Connects a project-scoped tag with a knowledge entry in the **same** project.

Fields:

- entry_id
- tag_id
- project_id
- created_at

SQLite enforces same-project membership with composite foreign keys:

- `(tag_id, project_id)` → `tags (id, project_id)`
- `(entry_id, project_id)` → `knowledge_entries (id, project_id)`

Deleting a tag or an entry cascades to remove association rows.

**Deferred:** Polymorphic `EntityTag` (`entity_type` / `entity_id`) for chapters and other entities. See ADR-014.

### 3.3 AppSettings

**Status:** Specified for Phase 1; **table not migrated yet.** Settings page UI exists with disabled theme / language / autosave controls. Preferences do not yet persist in SQLite or survive restart.

Planned examples (when implemented):

- Theme
- Language
- Editor preferences
- Autosave delay
- Default workspace

Settings are application-scoped, not project-scoped.

### 3.4 AIProviderConfig (`ai_provider_configs`)

**Status:** Migrated and in use (Phase 5.2; ADR-023/024). Migration `0007_ai_provider_configs`.

Stores **non-secret** AI provider configuration metadata in SQLite. Independent of AppSettings (AppSettings remains unimplemented and is not a prerequisite).

Columns (match `0007_ai_provider_configs.sql`):

- `id` (UUID; also the OS credential account name)
- `display_name`
- `base_url`
- `model`
- `enabled` (MVP ask-path uses at most one enabled row; unique partial index enforces singleton)
- `created_at` / `updated_at`

There is no separate `credential_ref` column; the row `id` is the credential account key.

**Not stored in this table:** API keys, bearer tokens, temperature, max tokens (code defaults for MVP).

**API keys:** OS credential store (Windows Credential Manager via Rust `keyring` with `windows-native`)—see ADR-024. Must not appear in public config files, Git, frontend responses, or ordinary business-table plaintext. Frontend DTOs expose `has_credential` only.

**Out of MVP schema:** `AIConversation` / `AIMessage` persistence. Ask AI keeps answers in ephemeral UI state only.

**Phase 7 stance (ADR-029; amended multi-chat):** Agent tasks/journals are in-memory while running. Multiple **chat sessions** persist in SQLite—not one row per project, and not a project-bind focus. Normalized `AIConversation` / `AIMessage` tables remain Future Extensions.

### 3.5 Agent chat sessions (`agent_chat_sessions`)

**Status:** Migration `0010_agent_chat_sessions` (replaces singleton `0009_agent_sessions`).

One row per user chat (Cursor-style). SQLite is **not** the source of truth for business entities; each row stores runtime-owned JSON.

Columns:

- `id` (UUID text primary key)
- `title`
- `created_at` / `updated_at`
- `messages_json` (OpenAI-shaped working messages; opaque to SQL)
- `journal_json` (serialized `JournalEntry[]`)

IPC: `agent_list_sessions` / `agent_create_session` / `agent_delete_session` / `agent_get_session` / `agent_ensure_session`. Restore clears all rows and recreates a default chat.

### 3.5b Scratch notes & story briefs (`scratch_notes`, `story_briefs`)

**Status:** Migration `0034_scratch_and_briefs` (ADR-045).

**Application-scoped** writing aids (no `project_id`). Docked AppShell column toggled from the title bar (ADR-045).

#### `scratch_notes` (随记)

- `id`, `title`, `body`, `sort_order`, `created_at`, `updated_at`

#### `story_briefs` (简纲)

**Status:** Migration `0035_story_brief_core` rebuilds the table (ADR-045 revised).

- `id`, `title`
- Four kernels: `core_desire`, `core_event`, `core_midpoint`, `core_ending`
- `sort_order`, `created_at`, `updated_at`

IPC: `list_scratch_notes` / `create_scratch_note` / `update_scratch_note` / `delete_scratch_note` (and get); `list_story_briefs` / `create_story_brief` / `update_story_brief` / `delete_story_brief` (and get). Included in DB backup/restore.

Agent: attach via `focused_scratch_note_ids` / `focused_story_brief_ids` on `agent_start_task`; SAFE tools `list_scratch_notes` / `get_scratch_note` / `list_story_briefs` / `get_story_brief` (read-only; no Agent WRITE CRUD).

Distinct from Writing **大纲** (Volume/Chapter tree).

### 3.6 Story Simulation (`simulation_*`)

**Status:** Migrations `0018`–`0030` (Story Simulation through Phase 2.3.4 Story Length caps). Independent of `agent_chat_sessions`.

#### `simulation_sessions`

Project-scoped RP session. Modes: `roleplay` | `character_rp` | `multi_rp` | `scene` | `interactive`. Playable: `roleplay` (+ legacy RP) and `scene`. `interactive` remains schema-reserved. Status: `active` | `archived`. Fields include `scene_brief` (Roleplay optional brief), `session_instructions` (director notes; migration `0019`), `scene_config_json` (SceneConfig JSON; migration `0024`; `{}` for non-scene), `memory_mode` (`inherit` | `auto` | `hybrid` | `off`; migration `0025`; Roleplay + Scene), `story_length` (`short` | `medium` | `long` | `unlimited`; migrations `0029`/`0030`; default `medium`; Scene UI/settings; drives `limits_for` / `strategy_for`; hard generated-character caps for Short/Medium/Long on active complete assistant text; `unlimited` uses Long strategy with no hard stop; Roleplay stores default and ignores caps), optional `provider_model`.

#### `simulation_scene_memories`

Confirmed Scene Memory rows (migration `0026`). Bound to `source_assistant_message_id` + `source_response_group_id`. Soft-delete via `user_deleted`. Origins: `user_created` | `user_edited` | `ai_auto` | `ai_confirmed` | `user_confirmed` (`0027`). No FK to messages. Timeline injectability is evaluated dynamically against the active complete assistant version.

#### `simulation_scene_memory_extractions` / `simulation_scene_memory_candidates`

Extraction ledger + Hybrid queue (migration `0028`). Unique `(session_id, source_assistant_message_id)` on extractions. Candidate status: `pending` | `confirmed` | `dismissed`. Session delete cascades. Message sources remain soft-linked.

**SceneConfig** (JSON): `location`, `time`, `atmosphere`, `background`, `objective`, `conflict`, `constraints` — validated Unicode length limits in service; missing keys deserialize empty.

#### `simulation_participants`

Cast rows for a session. Soft-link `knowledge_entry_id` (no FK so entry delete keeps history). `snapshot_json` freezes the card at add/refresh time. Role: `npc` | `user_avatar` | `narrator`. Cross-project entry ids are allowed (ADR-036); ownership of the source entry is unchanged.

**Roleplay player identity (`user_avatar`, ADR-043):** At most one per session (partial unique index, migration `0031`). Optional; may be freeform (`knowledge_entry_id` null) or imported from Knowledge. Session-local edits update the snapshot only (no Knowledge write-back). Send/Continue cast gates and AI portrayal use **NPC** rows only — `user_avatar` is injected as the human’s identity card. Scene rejects `user_avatar`. `narrator` remains unused.

#### `simulation_messages`

Ordered (`seq`) dialogue / audit rows. Speakers: `user` | `assistant` | `director` | `system`. Status: `pending` | `complete` | `cancelled` | `error`.

Versioning (migrations `0020`–`0021`):

| Column | Role |
|---|---|
| `response_group_id` | Groups sibling versions of one turn (assistant reply group, or user/director input group) |
| `version_index` | 1-based index within the group |
| `is_active_version` | Exactly one active complete row per speaker×group (unique indexes for assistant / user / director) |

- **Association:** `assistant.parent_message_id` → generating user revision; optional `user.parent_message_id` → director notes. Switching an active assistant (Phase 1.7) atomically activates that parent chain.
- **Regenerate / Continue:** new inactive-then-activated assistant siblings; Continue stores a full readable reply (prior + continuation). Prompt uses the selected assistant’s linked input.
- **Edit & Resend:** new inactive user (± director) revisions linked to a new assistant version; originals stay complete and inactive; activation of edited inputs happens only on successful assistant completion.
- Provider history injects **active** user/assistant rows only (inactive revisions never enter the prompt).
- Migration `0022` re-syncs active flags from parent links for existing DBs; it does not invent missing parents.

## 4. Entity Relationships

```text
AppSettings (application-scoped)

Project
 ├── Volume
 │    └── Chapter
 │         └── Nested Chapter
 │
 ├── KnowledgeType (project-scoped; defaults seeded on create)
 ├── KnowledgeEntry (always project-scoped)
 ├── Tag
 ├── KnowledgeEntryTag (entry ↔ tag, same project)
 ├── Knowledge Library view reads these rows across projects (ADR-036; ownership unchanged)
 └── SimulationSession
      ├── SimulationParticipant (snapshot; optional soft-link to KnowledgeEntry, any project)
      └── SimulationMessage (versioned by response_group_id)

Chapter
   └── Relationship
          └── KnowledgeEntry

KnowledgeEntry
 ├── Relationship
 │      └── KnowledgeEntry
 └── KnowledgeEntryTag
        └── Tag
```

## 5. Data Integrity Rules

- Every entity must have a unique UUID.
- A volume must belong to a valid project.
- A chapter must belong to a valid project; `volume_id` may be NULL for independent body chapters (when set, the volume must exist in the same project).
- Nested chapters must not form circular parent relationships.
- Knowledge entries must have a project_id and a valid type_id.
- Knowledge types must belong to a project (`project_id` required for user-facing types).
- Type `schema` and entry `custom_fields` follow ADR-016 / ADR-035 merge and orphan-retention rules; UI saves must not drop undisplayed keys.
- Relationships must reference existing entities in the same project; `project_id` on the row is redundant and must stay consistent.
- Relationship rows are directed; self-links are forbidden; duplicates of the same endpoints and `relationship_type` are forbidden.
- Knowledge entry tags must reference a tag and entry in the same project (composite FK).
- Polymorphic associations (Relationship; future EntityTag) are validated in Rust inside the write transaction.
- Deletion must handle dependent records safely (tag/entry tag links cascade via FK; relationship rows are cleaned in the chapter/entry delete transaction).
- Database changes must use migrations.
- Important write operations should use transactions.

## 6. Data Scope

The initial version is project-oriented.

Each project has its own writing content, custom types, tags, knowledge entries, and Simulation sessions.

Knowledge **ownership** stays project-scoped. Cross-project **read catalog** (Library view) and Simulation cast snapshots by entry id are allowed (ADR-036); there is no shared mutable lore store.

## 7. Persistence Timing

| Data | First persisted |
|---|---|
| SQLite file + migration runner | Phase 0 |
| AppSettings | Phase 1 (**not migrated yet**; UI stub only) |
| Project, Volume, Chapter | Phase 2 |
| KnowledgeType, KnowledgeEntry, Relationship, Tag | Phase 3 |
| Backup / restore; unified `LIKE` search | Phase 4 (complete; FTS5 deferred — ADR-017–022) |
| AIProviderConfig metadata (`ai_provider_configs`) | Phase 5.2 (Migration `0007`; ADR-023/024) |
| Agent chat sessions (`agent_chat_sessions`) | Multi-chat (Migration `0010`; ADR-029 amended) |
| Story Simulation (`simulation_sessions` / participants / messages) | Story Simulation 1.1–1.5.5 (Migrations `0018`–`0021`) |
| Chapter body illustrations (`media_assets`) | Migration `0036` (ADR-046); Markdown `virelai-media://` refs in `chapters.content` |
| API keys | Phase 5.2 OS credential store (not SQLite plaintext — ADR-024) |
| AI ask answers / chat history | Not persisted in MVP (ephemeral Global Agent UI state; `AIConversation` / `AIMessage` only if Phase 7-I + schema ADR) |
| Agent Session / Task / Journal | In-memory Global Session (+ optional bound project) through Phase 7-H (ADR-029); not SQLite rows |
| Chapter body Agent apply | No new table in 7-B; optional future `WritingVersion` only with evidence (ADR-031) |

Phase 4.3 backup and restore (ADR-020, ADR-022) operate on the existing SQLite file and `schema_migrations` bookkeeping only. They **do not** add business tables or a new Migration version for backup metadata. Safety copies and staging files are filesystem artifacts outside the schema. Restore candidate acceptance requires applied migrations to be a non-empty **continuous prefix** of the known `MIGRATIONS` list (code order); the user candidate file is never migrated in place.

## 8. Future Extensions

Potential future entities:

- WritingVersion
- ResearchNote
- AIConversation
- AIMessage
- CharacterTimeline
- KnowledgeRevision
- Workspace

`media_assets` (ADR-046) covers the former “Attachment” need for chapter body illustrations; a standalone media library UI remains future work.

These should only be introduced when required by actual product functionality. They are not MVP.
