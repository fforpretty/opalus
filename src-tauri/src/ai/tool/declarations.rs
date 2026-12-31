//! First SAFE tool declarations (Phase 7-D). Declarations only — no Service handlers.

use serde_json::json;

use super::registry::ToolRegistry;
use super::types::{RiskTier, ScopeClass, ToolDeclaration, ToolId};

/// Default max chapter body characters exposed via future get_chapter reads (7-E).
pub const DEFAULT_CHAPTER_CONTENT_MAX_CHARS: u64 = 4_000;
/// Hard ceiling for the optional max_content_chars argument.
pub const CHAPTER_CONTENT_ABS_MAX_CHARS: u64 = 8_000;

fn project_id_required_params() -> serde_json::Value {
    json!({
        "type": "object",
        "properties": {
            "project_id": {
                "type": "string",
                "minLength": 1,
                "maxLength": 64,
                "description": "Target project id (must match authorized bound project at execution)."
            }
        },
        "required": ["project_id"],
        "additionalProperties": false
    })
}

fn project_scoped_params(extra: serde_json::Value, required: &[&str]) -> serde_json::Value {
    let mut props = serde_json::Map::new();
    props.insert(
        "project_id".into(),
        json!({ "type": "string", "minLength": 1, "maxLength": 64 }),
    );
    if let Some(extra_obj) = extra.as_object() {
        for (key, value) in extra_obj {
            props.insert(key.clone(), value.clone());
        }
    }
    let mut required_all: Vec<String> = vec!["project_id".into()];
    for key in required {
        if *key != "project_id" {
            required_all.push((*key).to_string());
        }
    }
    json!({
        "type": "object",
        "properties": props,
        "required": required_all,
        "additionalProperties": false
    })
}

/// Build the Phase 7-D allowlist registry (SAFE tools only for Provider Schema).
pub fn build_default_safe_registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    for decl in default_safe_declarations() {
        registry
            .register(decl)
            .expect("default SAFE tool ids must be unique");
    }
    registry
}

pub fn default_safe_declarations() -> Vec<ToolDeclaration> {
    vec![
        ToolDeclaration {
            id: ToolId::new("list_projects"),
            name: "list_projects".into(),
            description: "List local projects (metadata only: id, name, status, timestamps). No chapter or knowledge body content.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "include_archived": {
                        "type": "boolean",
                        "description": "When true, include archived projects."
                    }
                },
                "additionalProperties": false
            }),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::GlobalMetadata,
            requires_project: false,
        },
        ToolDeclaration {
            id: ToolId::new("get_project"),
            name: "get_project".into(),
            description: "Get one project metadata record by id. Does not return chapter or knowledge bodies.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "project_id": {
                        "type": "string",
                        "minLength": 1,
                        "maxLength": 64
                    }
                },
                "required": ["project_id"],
                "additionalProperties": false
            }),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::GlobalMetadata,
            requires_project: false,
        },
        ToolDeclaration {
            id: ToolId::new("open_writing_project"),
            name: "open_writing_project".into(),
            description: "Navigate the Virelai UI to open a project's Writing workspace. Use when the user asks to open/switch to a project. Does not invent ids — pass project_id from list_projects/get_project.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "project_id": {
                        "type": "string",
                        "minLength": 1,
                        "maxLength": 64
                    }
                },
                "required": ["project_id"],
                "additionalProperties": false
            }),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::GlobalMetadata,
            requires_project: false,
        },
        ToolDeclaration {
            id: ToolId::new("open_chapter"),
            name: "open_chapter".into(),
            description: "Navigate the Virelai UI to open a chapter in Writing. Use when the user asks to open a specific chapter. Requires project_id and chapter_id from prior tool results.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "project_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                    "chapter_id": { "type": "string", "minLength": 1, "maxLength": 64 }
                },
                "required": ["project_id", "chapter_id"],
                "additionalProperties": false
            }),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("open_knowledge_entry"),
            name: "open_knowledge_entry".into(),
            description: "Navigate the Virelai UI to open a knowledge entry. Use when the user asks to open a setting/entry. Requires project_id and entry_id from prior tool results.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "project_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                    "entry_id": { "type": "string", "minLength": 1, "maxLength": 64 }
                },
                "required": ["project_id", "entry_id"],
                "additionalProperties": false
            }),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("search_project"),
            name: "search_project".into(),
            description: "Search chapters and knowledge entries within one project (titles/content LIKE). Requires project scope.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "project_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                    "query": { "type": "string", "minLength": 1, "maxLength": 500 },
                    "type_id": {
                        "type": "string",
                        "minLength": 1,
                        "maxLength": 64,
                        "description": "Optional knowledge type UUID from list_knowledge_types (not a name slug)."
                    },
                    "tag_id": { "type": "string", "minLength": 1, "maxLength": 64 }
                },
                "required": ["project_id", "query"],
                "additionalProperties": false
            }),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("list_volumes"),
            name: "list_volumes".into(),
            description: "List volumes for a project (id, title, matter front|body|back, order). Front/back volumes hold publishing pages; body volumes hold numbered book volumes. Independent body chapters may have volume_id null — use list_chapters for those.".into(),
            parameters: project_id_required_params(),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("list_chapters"),
            name: "list_chapters".into(),
            description: "List chapters for a project (metadata: id, title, volume_id, parent_id, role, matter, order). volume_id may be null for independent body chapters. Does not return full body text.".into(),
            parameters: project_id_required_params(),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("get_chapter"),
            name: "get_chapter".into(),
            description: "Get chapter metadata (including parent_id, role, matter; volume_id may be null) and an optional truncated body excerpt. Body is never unbounded; use max_content_chars.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "project_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                    "chapter_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                    "include_content": {
                        "type": "boolean",
                        "description": "When true, include a truncated Markdown body excerpt."
                    },
                    "max_content_chars": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": CHAPTER_CONTENT_ABS_MAX_CHARS,
                        "description": "Max Unicode scalar values of body excerpt when include_content is true."
                    }
                },
                "required": ["project_id", "chapter_id"],
                "additionalProperties": false
            }),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("list_knowledge_types"),
            name: "list_knowledge_types".into(),
            description: "List knowledge types in a project: id UUID, name, description, schema.fields (key/label/type). New projects start with editable defaults (Character, Location, …). Call this before create_knowledge_entry — type_id must be the returned id, never a name slug. When creating/updating an entry, fill custom_fields using those field keys. If nothing fits, create_knowledge_type then use the new id.".into(),
            parameters: project_id_required_params(),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("list_knowledge_entries"),
            name: "list_knowledge_entries".into(),
            description: "List knowledge entries for a project (id, name, type, summary). Not full custom field dumps. Optional type_id must be a UUID from list_knowledge_types.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "project_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                    "type_id": {
                        "type": "string",
                        "minLength": 1,
                        "maxLength": 64,
                        "description": "Optional knowledge type UUID from list_knowledge_types (not a name slug)."
                    }
                },
                "required": ["project_id"],
                "additionalProperties": false
            }),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("get_knowledge_entry"),
            name: "get_knowledge_entry".into(),
            description: "Get one knowledge entry in a project (metadata + fields as stored). Requires project scope.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "project_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                    "entry_id": { "type": "string", "minLength": 1, "maxLength": 64 }
                },
                "required": ["project_id", "entry_id"],
                "additionalProperties": false
            }),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("list_relationships"),
            name: "list_relationships".into(),
            description: "List formal relationships for a chapter or knowledge entry (type, direction, counterpart ids/names). Does not include pending suggestions.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "project_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                    "focus_kind": {
                        "type": "string",
                        "enum": ["chapter", "knowledge_entry"],
                        "description": "Whether focus_id is a chapter or knowledge entry."
                    },
                    "focus_id": { "type": "string", "minLength": 1, "maxLength": 64 }
                },
                "required": ["project_id", "focus_kind", "focus_id"],
                "additionalProperties": false
            }),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("get_staged_import_summary"),
            name: "get_staged_import_summary".into(),
            description: "Summarize a user-staged text import (from the Import UI or Agent attach). Returns label, char count, and chapter preview titles — not the full body. Use before apply_staged_import.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "staged_import_id": {
                        "type": "string",
                        "minLength": 1,
                        "maxLength": 64
                    },
                    "mode": {
                        "type": "string",
                        "enum": ["single", "split_md_headings"],
                        "description": "Preview split mode. Default single (one chapter)."
                    }
                },
                "required": ["staged_import_id"],
                "additionalProperties": false
            }),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::GlobalMetadata,
            requires_project: false,
        },
        // ——— SAFE: workspace-global scratch notes + story briefs (ADR-045) ———
        ToolDeclaration {
            id: ToolId::new("list_scratch_notes"),
            name: "list_scratch_notes".into(),
            description: "List workspace-global scratch notes (随记): id, title, sort_order, timestamps. No body content. Not project-scoped.".into(),
            parameters: json!({
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::GlobalMetadata,
            requires_project: false,
        },
        ToolDeclaration {
            id: ToolId::new("get_scratch_note"),
            name: "get_scratch_note".into(),
            description: "Get one workspace scratch note by id, including body (truncated). Use after list_scratch_notes or when the user attached a note.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "note_id": {
                        "type": "string",
                        "minLength": 1,
                        "maxLength": 64
                    },
                    "max_content_chars": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": 20000,
                        "description": "Max body characters to return. Default matches chapter excerpt budget."
                    }
                },
                "required": ["note_id"],
                "additionalProperties": false
            }),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::GlobalMetadata,
            requires_project: false,
        },
        ToolDeclaration {
            id: ToolId::new("list_story_briefs"),
            name: "list_story_briefs".into(),
            description: "List workspace-global story briefs (简纲): id, title, sort_order, timestamps. No kernel field bodies. Not project-scoped.".into(),
            parameters: json!({
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::GlobalMetadata,
            requires_project: false,
        },
        ToolDeclaration {
            id: ToolId::new("get_story_brief"),
            name: "get_story_brief".into(),
            description: "Get one workspace story brief by id with four kernel fields (core_desire, core_event, core_midpoint, core_ending). Use after list_story_briefs or when the user attached a brief.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "brief_id": {
                        "type": "string",
                        "minLength": 1,
                        "maxLength": 64
                    },
                    "max_field_chars": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": 20000,
                        "description": "Max characters per kernel field. Default matches chapter excerpt budget."
                    }
                },
                "required": ["brief_id"],
                "additionalProperties": false
            }),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::GlobalMetadata,
            requires_project: false,
        },
        // ——— SAFE: Story Simulation structure (no turn driving) ———
        ToolDeclaration {
            id: ToolId::new("list_simulation_sessions"),
            name: "list_simulation_sessions".into(),
            description: "List Story Simulation sessions for a project (id, title, mode, status, timestamps). Does not include messages.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "project_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                    "include_archived": {
                        "type": "boolean",
                        "description": "When true, include archived sessions."
                    }
                },
                "required": ["project_id"],
                "additionalProperties": false
            }),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("get_simulation_session"),
            name: "get_simulation_session".into(),
            description: "Get one Simulation session metadata (title, mode, status, scene_brief, instructions, memory_mode, story_length). Not messages.".into(),
            parameters: project_scoped_params(json!({
                "session_id": { "type": "string", "minLength": 1, "maxLength": 64 }
            }), &["session_id"]),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("list_simulation_participants"),
            name: "list_simulation_participants".into(),
            description: "List cast participants for a Simulation session (id, display_name, role, knowledge_entry_id).".into(),
            parameters: project_scoped_params(json!({
                "session_id": { "type": "string", "minLength": 1, "maxLength": 64 }
            }), &["session_id"]),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("list_simulation_messages"),
            name: "list_simulation_messages".into(),
            description: "List messages in a Simulation session (id, speaker, status, truncated content). Read-only; does not send turns.".into(),
            parameters: project_scoped_params(json!({
                "session_id": { "type": "string", "minLength": 1, "maxLength": 64 }
            }), &["session_id"]),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("list_scene_memories"),
            name: "list_scene_memories".into(),
            description: "List confirmed session memories for a Simulation session (kind, content, subject).".into(),
            parameters: project_scoped_params(json!({
                "session_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                "include_inactive_timeline": { "type": "boolean" }
            }), &["session_id"]),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("list_simulation_character_types"),
            name: "list_simulation_character_types".into(),
            description: "List knowledge types usable when picking Simulation cast characters for a project.".into(),
            parameters: project_id_required_params(),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("list_simulation_character_candidates"),
            name: "list_simulation_character_candidates".into(),
            description: "List knowledge entries that can be added as Simulation participants. Prefer project scope; set library=true to search the Knowledge Library.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "project_id": {
                        "type": "string",
                        "minLength": 1,
                        "maxLength": 64,
                        "description": "Required when library is false."
                    },
                    "library": {
                        "type": "boolean",
                        "description": "When true, search across projects (project_id optional filter)."
                    },
                    "type_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                    "type_name": { "type": "string", "minLength": 1, "maxLength": 100 },
                    "query": { "type": "string", "maxLength": 200 }
                },
                "additionalProperties": false
            }),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: false,
        },
        ToolDeclaration {
            id: ToolId::new("open_simulation_session"),
            name: "open_simulation_session".into(),
            description: "Navigate the Virelai UI to open a Story Simulation session. Use when the user asks to open 演绎 / Simulation. Does not send turns.".into(),
            parameters: project_scoped_params(json!({
                "session_id": { "type": "string", "minLength": 1, "maxLength": 64 }
            }), &["session_id"]),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
    ]
}

/// Build the **write-capable** Agent registry (SAFE + WRITE + DANGER).
///
/// WRITE/DANGER declarations are exposed to the model so it can *propose* them,
/// but the runtime intercepts those tiers and never executes without a Proposal
/// + Confirmation Ticket (ADR-030).
pub fn build_default_agent_registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    for decl in default_safe_declarations() {
        registry
            .register(decl)
            .expect("default SAFE tool ids must be unique");
    }
    for decl in default_mutating_declarations() {
        registry
            .register(decl)
            .expect("default mutating tool ids must be unique");
    }
    registry
}

/// WRITE + DANGER + protected-content declarations (Phase 7-F/7-G/7-H).
pub fn default_mutating_declarations() -> Vec<ToolDeclaration> {
    vec![
        // ——— WRITE: create project (global; works unbound) ———
        ToolDeclaration {
            id: ToolId::new("create_project"),
            name: "create_project".into(),
            description: "Create a new writing project (global WRITE; works without a bound project). Optional writing_format: book (default; front/body/back) or web_serial (body-only outline). Format cannot be changed later. When the user wants a first chapter in the same request, finish it in THIS call: pass chapter_title + chapter_content (seeds an independent body chapter unless volume_title is also set), or staged_import_id for attached/pasted drafts (always creates a body volume). Do not create an empty project and wait for a follow-up tool. volume_title alone does not invent an empty chapter.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "name": {
                        "type": "string",
                        "minLength": 1,
                        "maxLength": 200,
                        "description": "Project title."
                    },
                    "description": {
                        "type": "string",
                        "maxLength": 4000,
                        "description": "Optional project synopsis / description."
                    },
                    "writing_format": {
                        "type": "string",
                        "enum": ["book", "web_serial"],
                        "description": "Writing format set at create time and immutable afterward. book = front/body/back outline (default). web_serial = body-only outline (no front/back matter)."
                    },
                    "volume_title": {
                        "type": "string",
                        "minLength": 1,
                        "maxLength": 200,
                        "description": "Optional first volume title. Creates a volume when set (or when a chapter/import seed is set; default Volume 1). Does not create a chapter by itself."
                    },
                    "chapter_title": {
                        "type": "string",
                        "minLength": 1,
                        "maxLength": 200,
                        "description": "Optional first chapter title. With chapter_content, creates that chapter. With staged_import_id + mode single, used as the imported chapter title."
                    },
                    "chapter_content": {
                        "type": "string",
                        "maxLength": 8000,
                        "description": "Optional Markdown body for the first chapter with blank lines between paragraphs (\\n\\n). Prefer with chapter_title. For longer attached drafts, use staged_import_id instead."
                    },
                    "staged_import_id": {
                        "type": "string",
                        "minLength": 1,
                        "maxLength": 64,
                        "description": "Optional staged import id from the user attach/paste flow. Creates a volume and imports chapters in the same create_project call."
                    },
                    "import_mode": {
                        "type": "string",
                        "enum": ["single", "split_md_headings"],
                        "description": "How to split staged_import_id (default single)."
                    }
                },
                "required": ["name"],
                "additionalProperties": false
            }),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::GlobalMetadata,
            requires_project: false,
        },
        // ——— WRITE: volume create ———
        ToolDeclaration {
            id: ToolId::new("create_volume"),
            name: "create_volume".into(),
            description: "Create a body volume in the project (numbered book volumes only; front/back sections already exist). Use when the user wants a new volume before adding chapters to it.".into(),
            parameters: project_scoped_params(
                json!({
                    "title": { "type": "string", "minLength": 1, "maxLength": 200 },
                    "description": {
                        "type": "string",
                        "maxLength": 2000,
                        "description": "Optional volume description."
                    }
                }),
                &["title"],
            ),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        // ——— WRITE: chapter create + staged import ———
        ToolDeclaration {
            id: ToolId::new("create_chapter"),
            name: "create_chapter".into(),
            description: "Create a chapter. Omit volume_id for an independent body chapter (matches the writing outline). Pass a body volume_id to place it in a volume. For book projects only, a front/back volume_id may be used for publishing pages with optional role (title_page, copyright, dedication, toc, preface, afterword, acknowledgments, appendix, author_bio); omit role for a custom front/back page. Web serial projects reject front/back matter. Optional initial Markdown body with blank lines between paragraphs (max 32000 chars). For large drafts, stage via import and use apply_staged_import instead.".into(),
            parameters: project_scoped_params(
                json!({
                    "volume_id": {
                        "type": "string",
                        "minLength": 1,
                        "maxLength": 64,
                        "description": "Optional. Omit for an independent body chapter. Required for front/back matter pages and for chapters inside a body volume."
                    },
                    "title": { "type": "string", "minLength": 1, "maxLength": 200 },
                    "content": {
                        "type": "string",
                        "maxLength": 32000,
                        "description": "Optional initial chapter body as Markdown. Separate paragraphs with blank lines (\\n\\n); do not squeeze all text into one block."
                    },
                    "parent_id": {
                        "type": "string",
                        "minLength": 1,
                        "maxLength": 64,
                        "description": "Optional parent chapter id."
                    },
                    "role": {
                        "type": "string",
                        "enum": [
                            "title_page", "copyright", "dedication", "toc", "preface",
                            "afterword", "acknowledgments", "appendix", "author_bio"
                        ],
                        "description": "Optional publishing role. Body chapters omit this. Front/back roles must match the target volume matter. Omit for a custom front/back page."
                    }
                }),
                &["title"],
            ),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("apply_staged_import"),
            name: "apply_staged_import".into(),
            description: "Apply a staged text import as one or more chapters. Omit volume_id for independent body chapters; pass a body volume_id to place them in a volume. Requires a staged_import_id from the user attach/import flow. Does not read arbitrary filesystem paths.".into(),
            parameters: project_scoped_params(
                json!({
                    "staged_import_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                    "volume_id": {
                        "type": "string",
                        "minLength": 1,
                        "maxLength": 64,
                        "description": "Optional body volume. Omit for independent body chapters."
                    },
                    "mode": {
                        "type": "string",
                        "enum": ["single", "split_md_headings"],
                        "description": "single = one chapter; split_md_headings = split on # / ##."
                    },
                    "title_overrides": {
                        "type": "array",
                        "items": { "type": "string", "minLength": 1, "maxLength": 200 },
                        "description": "Optional titles matching planned chapter count."
                    }
                }),
                &["staged_import_id"],
            ),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("relocate_chapter"),
            name: "relocate_chapter".into(),
            description: "Move a chapter (and its subtree) to another volume/parent group or to independent body (omit target_volume_id). target_index is the 0-based position among siblings in the destination group.".into(),
            parameters: project_scoped_params(
                json!({
                    "chapter_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                    "target_volume_id": {
                        "type": "string",
                        "minLength": 1,
                        "maxLength": 64,
                        "description": "Optional destination volume. Omit to place as an independent body chapter."
                    },
                    "target_parent_id": {
                        "type": "string",
                        "minLength": 1,
                        "maxLength": 64,
                        "description": "Optional parent chapter in the destination group."
                    },
                    "target_index": {
                        "type": "integer",
                        "minimum": 0,
                        "description": "0-based index among siblings after the move."
                    }
                }),
                &["chapter_id", "target_index"],
            ),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("regenerate_toc"),
            name: "regenerate_toc".into(),
            description: "Rebuild the table-of-contents chapter body from the current body outline. Book projects only (not web_serial). Requires an existing toc role chapter in front matter.".into(),
            parameters: project_scoped_params(json!({}), &[]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        // ——— WRITE: tag family (7-F reference family) ———
        ToolDeclaration {
            id: ToolId::new("create_tag"),
            name: "create_tag".into(),
            description: "Create a new tag in the project.".into(),
            parameters: project_scoped_params(json!({
                "name": { "type": "string", "minLength": 1, "maxLength": 100 }
            }), &["name"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("rename_tag"),
            name: "rename_tag".into(),
            description: "Rename an existing tag.".into(),
            parameters: project_scoped_params(json!({
                "tag_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                "name": { "type": "string", "minLength": 1, "maxLength": 100 }
            }), &["tag_id", "name"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("attach_tag_to_entry"),
            name: "attach_tag_to_entry".into(),
            description: "Attach an existing tag to a knowledge entry.".into(),
            parameters: project_scoped_params(json!({
                "entry_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                "tag_id": { "type": "string", "minLength": 1, "maxLength": 64 }
            }), &["entry_id", "tag_id"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("detach_tag_from_entry"),
            name: "detach_tag_from_entry".into(),
            description: "Detach a tag from a knowledge entry.".into(),
            parameters: project_scoped_params(json!({
                "entry_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                "tag_id": { "type": "string", "minLength": 1, "maxLength": 64 }
            }), &["entry_id", "tag_id"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        // ——— WRITE: knowledge types + entry metadata ———
        ToolDeclaration {
            id: ToolId::new("create_knowledge_type"),
            name: "create_knowledge_type".into(),
            description: "Create a knowledge type in the project when the defaults (Character, Location, …) or other existing types do not fit. Returns the new type UUID for create_knowledge_entry. Prefer an existing type from list_knowledge_types when it fits; do not invent type_id values.".into(),
            parameters: project_scoped_params(json!({
                "name": {
                    "type": "string",
                    "minLength": 1,
                    "maxLength": 100,
                    "description": "Display name for the custom type (must be unique in the project)."
                },
                "description": {
                    "type": "string",
                    "maxLength": 1000,
                    "description": "Optional short description of what this type is for."
                }
            }), &["name"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("update_knowledge_entry"),
            name: "update_knowledge_entry".into(),
            description: "Update a knowledge entry's name/summary/content/custom_fields. Omitted fields are kept. When extracting from chapters, always set content (prose body / UI 摘要) and fill custom_fields from schema.fields — do not update only custom_fields.".into(),
            parameters: project_scoped_params(json!({
                "entry_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                "name": { "type": "string", "minLength": 1, "maxLength": 200 },
                "summary": {
                    "type": "string",
                    "maxLength": 4000,
                    "description": "Optional short list-card preview. Prefer filling content; if only summary is set, it is also used as the body."
                },
                "content": {
                    "type": "string",
                    "maxLength": 8000,
                    "description": "Prose entry body shown as 摘要 in the UI. Required when extracting; 2–5 sentences about who/what this is."
                },
                "custom_fields": {
                    "type": "string",
                    "maxLength": 8000,
                    "description": "JSON object of typed fields (keys from list_knowledge_types schema.fields), e.g. {\"age\":\"17\",\"personality\":\"…\"}."
                }
            }), &["entry_id"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("create_knowledge_entry"),
            name: "create_knowledge_entry".into(),
            description: "Create a knowledge entry of the given type. type_id must be a UUID from list_knowledge_types or a just-created create_knowledge_type id, never a name slug. When extracting from text, always set content (prose body / UI 摘要) AND custom_fields from schema.fields.".into(),
            parameters: project_scoped_params(json!({
                "type_id": {
                    "type": "string",
                    "minLength": 1,
                    "maxLength": 64,
                    "description": "Knowledge type UUID from list_knowledge_types (not a name slug)."
                },
                "name": { "type": "string", "minLength": 1, "maxLength": 200 },
                "summary": {
                    "type": "string",
                    "maxLength": 4000,
                    "description": "Optional short list-card preview. Prefer content for the entry body; if only summary is set, it is copied into content."
                },
                "content": {
                    "type": "string",
                    "maxLength": 8000,
                    "description": "Prose entry body shown as 摘要 in the UI. Required when extracting from text: 2–5 sentences. Structured facts still go in custom_fields."
                },
                "custom_fields": {
                    "type": "string",
                    "maxLength": 8000,
                    "description": "JSON object of typed entry fields. Keys MUST match schema.fields from list_knowledge_types for this type_id (e.g. Character: aliases, age, occupation, affiliation, appearance, personality). Omit unknown keys; use empty string only when unknown."
                }
            }), &["type_id", "name"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        // ——— WRITE: relationships (gated by Settings; default off) ———
        ToolDeclaration {
            id: ToolId::new("create_relationship"),
            name: "create_relationship".into(),
            description: "Create a formal relationship between two entities in a project. Allowed pairs: knowledge_entry↔knowledge_entry, or chapter↔knowledge_entry. Prefer list_relationships first to avoid duplicates.".into(),
            parameters: project_scoped_params(json!({
                "source_type": {
                    "type": "string",
                    "enum": ["chapter", "knowledge_entry"]
                },
                "source_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                "target_type": {
                    "type": "string",
                    "enum": ["chapter", "knowledge_entry"]
                },
                "target_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                "relationship_type": {
                    "type": "string",
                    "minLength": 1,
                    "maxLength": 100,
                    "description": "Short type label, e.g. mentions, related_to."
                },
                "description": { "type": "string", "maxLength": 2000 }
            }), &["source_type", "source_id", "target_type", "target_id", "relationship_type"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("delete_relationship"),
            name: "delete_relationship".into(),
            description: "Delete one formal relationship by id (undoable WRITE). Use list_relationships to obtain the id.".into(),
            parameters: project_scoped_params(json!({
                "relationship_id": { "type": "string", "minLength": 1, "maxLength": 64 }
            }), &["relationship_id"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        // ——— WRITE: chapter title ———
        ToolDeclaration {
            id: ToolId::new("rename_chapter"),
            name: "rename_chapter".into(),
            description: "Rename a chapter's title only (does not change body). Use when the user asks to change/rename a chapter title.".into(),
            parameters: project_scoped_params(json!({
                "chapter_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                "title": {
                    "type": "string",
                    "minLength": 1,
                    "maxLength": 200,
                    "description": "New chapter title."
                }
            }), &["chapter_id", "title"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        // ——— WRITE: protected chapter body (7-G; diff + hash precondition) ———
        ToolDeclaration {
            id: ToolId::new("edit_chapter_content"),
            name: "edit_chapter_content".into(),
            description: "Replace a chapter's Markdown body (full replacement). Use blank lines between paragraphs (\\n\\n); do not paste one squeezed block. Fails if the body changed since this edit was prepared. Does not rename the chapter — use rename_chapter for titles.".into(),
            parameters: project_scoped_params(json!({
                "chapter_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                "after": {
                    "type": "string",
                    "maxLength": 8000,
                    "description": "Full chapter body as Markdown with paragraph breaks (\\n\\n between paragraphs)."
                },
                "note": { "type": "string", "maxLength": 500 }
            }), &["chapter_id", "after"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        // ——— WRITE: Story Simulation structure (no turn driving) ———
        ToolDeclaration {
            id: ToolId::new("create_simulation_session"),
            name: "create_simulation_session".into(),
            description: "Create a Story Simulation session (roleplay or scene). Does not send turns — the user plays in the Simulation UI.".into(),
            parameters: project_scoped_params(json!({
                "mode": {
                    "type": "string",
                    "enum": ["roleplay", "scene"],
                    "description": "roleplay = character roleplay; scene = scene simulation."
                },
                "title": { "type": "string", "minLength": 1, "maxLength": 200 },
                "scene_brief": { "type": "string", "maxLength": 4000 },
                "session_instructions": { "type": "string", "maxLength": 8000 },
                "memory_mode": {
                    "type": "string",
                    "enum": ["inherit", "auto", "hybrid", "off"]
                },
                "story_length": {
                    "type": "string",
                    "enum": ["short", "medium", "long", "unlimited"],
                    "description": "Scene only; ignored for roleplay."
                },
                "participant_entry_ids": {
                    "type": "array",
                    "items": { "type": "string", "minLength": 1, "maxLength": 64 },
                    "description": "Knowledge entry ids to snapshot as NPC cast at create time."
                },
                "provider_model": { "type": "string", "maxLength": 200 },
                "scene_location": { "type": "string", "maxLength": 500 },
                "scene_time": { "type": "string", "maxLength": 500 },
                "scene_atmosphere": { "type": "string", "maxLength": 500 },
                "scene_background": { "type": "string", "maxLength": 2000 },
                "scene_objective": { "type": "string", "maxLength": 2000 },
                "scene_conflict": { "type": "string", "maxLength": 2000 },
                "scene_constraints": { "type": "string", "maxLength": 2000 }
            }), &["mode", "title"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("update_simulation_session"),
            name: "update_simulation_session".into(),
            description: "Update a Simulation session's title, brief, instructions, memory_mode, story_length, or scene settings. Active sessions only.".into(),
            parameters: project_scoped_params(json!({
                "session_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                "title": { "type": "string", "minLength": 1, "maxLength": 200 },
                "scene_brief": { "type": "string", "maxLength": 4000 },
                "session_instructions": { "type": "string", "maxLength": 8000 },
                "memory_mode": {
                    "type": "string",
                    "enum": ["inherit", "auto", "hybrid", "off"]
                },
                "story_length": {
                    "type": "string",
                    "enum": ["short", "medium", "long", "unlimited"]
                },
                "provider_model": { "type": "string", "maxLength": 200 },
                "scene_location": { "type": "string", "maxLength": 500 },
                "scene_time": { "type": "string", "maxLength": 500 },
                "scene_atmosphere": { "type": "string", "maxLength": 500 },
                "scene_background": { "type": "string", "maxLength": 2000 },
                "scene_objective": { "type": "string", "maxLength": 2000 },
                "scene_conflict": { "type": "string", "maxLength": 2000 },
                "scene_constraints": { "type": "string", "maxLength": 2000 }
            }), &["session_id"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("archive_simulation_session"),
            name: "archive_simulation_session".into(),
            description: "Archive a Simulation session (hides from Active list).".into(),
            parameters: project_scoped_params(json!({
                "session_id": { "type": "string", "minLength": 1, "maxLength": 64 }
            }), &["session_id"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("unarchive_simulation_session"),
            name: "unarchive_simulation_session".into(),
            description: "Restore an archived Simulation session to Active.".into(),
            parameters: project_scoped_params(json!({
                "session_id": { "type": "string", "minLength": 1, "maxLength": 64 }
            }), &["session_id"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("create_simulation_participant"),
            name: "create_simulation_participant".into(),
            description: "Add a knowledge entry as an NPC participant (snapshot) in a Simulation session.".into(),
            parameters: project_scoped_params(json!({
                "session_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                "knowledge_entry_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                "display_name": { "type": "string", "minLength": 1, "maxLength": 200 }
            }), &["session_id", "knowledge_entry_id"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("update_simulation_participant"),
            name: "update_simulation_participant".into(),
            description: "Update a Simulation participant's session-local display name / summary / content (does not write back to Knowledge).".into(),
            parameters: project_scoped_params(json!({
                "participant_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                "display_name": { "type": "string", "minLength": 1, "maxLength": 200 },
                "summary": { "type": "string", "maxLength": 4000 },
                "content": { "type": "string", "maxLength": 8000 },
                "custom_fields": {
                    "type": "string",
                    "maxLength": 8000,
                    "description": "Optional JSON object replacing snapshot custom_fields."
                }
            }), &["participant_id", "display_name"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("refresh_simulation_participant"),
            name: "refresh_simulation_participant".into(),
            description: "Re-snapshot a participant from its linked knowledge entry (non-undoable).".into(),
            parameters: project_scoped_params(json!({
                "participant_id": { "type": "string", "minLength": 1, "maxLength": 64 }
            }), &["participant_id"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("upsert_simulation_user_avatar"),
            name: "upsert_simulation_user_avatar".into(),
            description: "Create or replace the Roleplay player identity (user_avatar). Import from knowledge_entry_id or pass freeform display_name/summary/content. Non-undoable.".into(),
            parameters: project_scoped_params(json!({
                "session_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                "knowledge_entry_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                "display_name": { "type": "string", "minLength": 1, "maxLength": 200 },
                "summary": { "type": "string", "maxLength": 4000 },
                "content": { "type": "string", "maxLength": 8000 },
                "custom_fields": { "type": "string", "maxLength": 8000 }
            }), &["session_id"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("create_scene_memory"),
            name: "create_scene_memory".into(),
            description: "Create a confirmed session memory bound to an active complete assistant message.".into(),
            parameters: project_scoped_params(json!({
                "session_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                "kind": {
                    "type": "string",
                    "enum": ["event", "fact", "object", "decision"]
                },
                "content": { "type": "string", "minLength": 1, "maxLength": 500 },
                "subject": { "type": "string", "maxLength": 200 },
                "source_assistant_message_id": { "type": "string", "minLength": 1, "maxLength": 64 }
            }), &["session_id", "kind", "content", "source_assistant_message_id"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("update_scene_memory"),
            name: "update_scene_memory".into(),
            description: "Update a confirmed session memory's kind/content/subject.".into(),
            parameters: project_scoped_params(json!({
                "memory_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                "kind": {
                    "type": "string",
                    "enum": ["event", "fact", "object", "decision"]
                },
                "content": { "type": "string", "minLength": 1, "maxLength": 500 },
                "subject": { "type": "string", "maxLength": 200 }
            }), &["memory_id", "kind", "content"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("confirm_scene_memory_candidate"),
            name: "confirm_scene_memory_candidate".into(),
            description: "Confirm a pending AI memory candidate into a session memory (non-undoable).".into(),
            parameters: project_scoped_params(json!({
                "candidate_id": { "type": "string", "minLength": 1, "maxLength": 64 },
                "kind": {
                    "type": "string",
                    "enum": ["event", "fact", "object", "decision"]
                },
                "content": { "type": "string", "minLength": 1, "maxLength": 500 },
                "subject": { "type": "string", "maxLength": 200 }
            }), &["candidate_id"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("dismiss_scene_memory_candidate"),
            name: "dismiss_scene_memory_candidate".into(),
            description: "Dismiss a pending AI memory candidate (non-undoable).".into(),
            parameters: project_scoped_params(json!({
                "candidate_id": { "type": "string", "minLength": 1, "maxLength": 64 }
            }), &["candidate_id"]),
            risk_tier: RiskTier::Write,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        // ——— DANGER: deletes (7-H; preview + strong confirm) ———
        ToolDeclaration {
            id: ToolId::new("delete_tag"),
            name: "delete_tag".into(),
            description: "Delete a tag from the project (destructive).".into(),
            parameters: project_scoped_params(json!({
                "tag_id": { "type": "string", "minLength": 1, "maxLength": 64 }
            }), &["tag_id"]),
            risk_tier: RiskTier::Danger,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("delete_knowledge_entry"),
            name: "delete_knowledge_entry".into(),
            description: "Permanently delete a knowledge entry (destructive).".into(),
            parameters: project_scoped_params(json!({
                "entry_id": { "type": "string", "minLength": 1, "maxLength": 64 }
            }), &["entry_id"]),
            risk_tier: RiskTier::Danger,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("delete_chapter"),
            name: "delete_chapter".into(),
            description: "Permanently delete a chapter and its sub-chapters (destructive).".into(),
            parameters: project_scoped_params(json!({
                "chapter_id": { "type": "string", "minLength": 1, "maxLength": 64 }
            }), &["chapter_id"]),
            risk_tier: RiskTier::Danger,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("delete_project"),
            name: "delete_project".into(),
            description: "Permanently delete an entire project and all its data (destructive, irreversible).".into(),
            parameters: project_scoped_params(json!({}), &[]),
            risk_tier: RiskTier::Danger,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("delete_simulation_session"),
            name: "delete_simulation_session".into(),
            description: "Permanently delete a Simulation session and its messages/cast/memories (destructive).".into(),
            parameters: project_scoped_params(json!({
                "session_id": { "type": "string", "minLength": 1, "maxLength": 64 }
            }), &["session_id"]),
            risk_tier: RiskTier::Danger,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("delete_simulation_participant"),
            name: "delete_simulation_participant".into(),
            description: "Remove a participant from a Simulation session (destructive).".into(),
            parameters: project_scoped_params(json!({
                "participant_id": { "type": "string", "minLength": 1, "maxLength": 64 }
            }), &["participant_id"]),
            risk_tier: RiskTier::Danger,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
        ToolDeclaration {
            id: ToolId::new("delete_scene_memory"),
            name: "delete_scene_memory".into(),
            description: "Soft-delete a confirmed session memory (destructive).".into(),
            parameters: project_scoped_params(json!({
                "memory_id": { "type": "string", "minLength": 1, "maxLength": 64 }
            }), &["memory_id"]),
            risk_tier: RiskTier::Danger,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::tool::types::RiskTier;

    #[test]
    fn default_registry_is_all_safe_and_unique() {
        let reg = build_default_safe_registry();
        assert_eq!(reg.len(), 26);
        for d in reg.iter() {
            assert_eq!(d.risk_tier, RiskTier::Safe);
        }
        let project_tools = [
            "search_project",
            "list_volumes",
            "list_chapters",
            "get_chapter",
            "list_knowledge_types",
            "list_knowledge_entries",
            "get_knowledge_entry",
            "list_relationships",
            "open_chapter",
            "open_knowledge_entry",
            "list_simulation_sessions",
            "get_simulation_session",
            "list_simulation_participants",
            "list_simulation_messages",
            "list_scene_memories",
            "list_simulation_character_types",
            "open_simulation_session",
        ];
        for id in project_tools {
            let d = reg.get_str(id).unwrap();
            assert!(d.requires_project, "{id}");
            assert_eq!(d.scope_class, ScopeClass::ProjectContent);
        }
        assert!(!reg.get_str("list_projects").unwrap().requires_project);
        assert_eq!(
            reg.get_str("list_projects").unwrap().scope_class,
            ScopeClass::GlobalMetadata
        );
        assert!(!reg.get_str("open_writing_project").unwrap().requires_project);
        assert!(!reg
            .get_str("get_staged_import_summary")
            .unwrap()
            .requires_project);
        for id in [
            "list_scratch_notes",
            "get_scratch_note",
            "list_story_briefs",
            "get_story_brief",
        ] {
            let d = reg.get_str(id).unwrap();
            assert!(!d.requires_project, "{id}");
            assert_eq!(d.scope_class, ScopeClass::GlobalMetadata);
        }
        assert!(!reg
            .get_str("list_simulation_character_candidates")
            .unwrap()
            .requires_project);
        assert!(reg.get_str("create_simulation_session").is_none());
    }

    #[test]
    fn provider_callable_matches_all_default_safe() {
        let reg = build_default_safe_registry();
        assert_eq!(reg.provider_callable_declarations().len(), 26);
    }

    #[test]
    fn agent_registry_includes_simulation_structure_tools() {
        let reg = build_default_agent_registry();
        for id in [
            "open_simulation_session",
            "create_simulation_session",
            "archive_simulation_session",
            "delete_simulation_session",
            "create_simulation_participant",
            "create_scene_memory",
            "delete_scene_memory",
        ] {
            assert!(reg.get_str(id).is_some(), "missing {id}");
        }
        assert_eq!(
            reg.get_str("delete_simulation_session").unwrap().risk_tier,
            RiskTier::Danger
        );
        assert_eq!(
            reg.get_str("create_simulation_session").unwrap().risk_tier,
            RiskTier::Write
        );
        // Turn driving stays out of Agent.
        assert!(reg.get_str("simulation_send_turn").is_none());
        assert!(reg.get_str("send_simulation_turn").is_none());
    }

    #[test]
    fn create_chapter_volume_id_is_optional() {
        let reg = build_default_agent_registry();
        let decl = reg.get_str("create_chapter").unwrap();
        let required = decl
            .parameters
            .get("required")
            .and_then(|v| v.as_array())
            .expect("required");
        let required: Vec<&str> = required
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        assert!(required.contains(&"project_id"));
        assert!(required.contains(&"title"));
        assert!(!required.contains(&"volume_id"));
    }

    #[test]
    fn apply_staged_import_volume_id_is_optional() {
        let reg = build_default_agent_registry();
        let decl = reg.get_str("apply_staged_import").unwrap();
        let required = decl
            .parameters
            .get("required")
            .and_then(|v| v.as_array())
            .expect("required");
        let required: Vec<&str> = required
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        assert!(required.contains(&"project_id"));
        assert!(required.contains(&"staged_import_id"));
        assert!(!required.contains(&"volume_id"));
    }
}
