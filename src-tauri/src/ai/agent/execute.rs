//! SAFE tool execution via existing Services only (Phase 7-E).

use rusqlite::Connection;
use serde_json::{json, Value};

use super::budgets::{
    enforce_json_byte_cap, truncate_chars, CHAPTER_CONTENT_ABS_MAX_CHARS,
    CHAPTER_CONTENT_DEFAULT_CHARS, KNOWLEDGE_ENTRY_MAX_BYTES, TOOL_RESULT_MAX_BYTES,
};
use crate::ai::tool::types::{error_codes, ToolCall, ToolError, ToolResult};
use crate::ai::tool::ToolDeclaration;
use crate::error::AppError;
use crate::models::ImportSplitMode;
use crate::services::{
    chapter_service, import_service, import_staging, knowledge_entry_service,
    knowledge_type_service, project_service, relationship_service, scratch_service,
    search_service, story_brief_service, volume_service,
};

/// Execute one authorized SAFE tool. Caller must hold DB only for this call.
pub fn execute_safe_tool(
    connection: &Connection,
    decl: &ToolDeclaration,
    call: &ToolCall,
) -> Result<ToolResult, ToolError> {
    let payload = match decl.id.as_str() {
        "list_projects" => exec_list_projects(connection, call)?,
        "get_project" => exec_get_project(connection, call)?,
        "open_writing_project" => exec_open_writing_project(connection, call)?,
        "open_chapter" => exec_open_chapter(connection, call)?,
        "open_knowledge_entry" => exec_open_knowledge_entry(connection, call)?,
        "search_project" => exec_search_project(connection, call)?,
        "list_volumes" => exec_list_volumes(connection, call)?,
        "list_chapters" => exec_list_chapters(connection, call)?,
        "get_chapter" => exec_get_chapter(connection, call)?,
        "list_knowledge_types" => exec_list_knowledge_types(connection, call)?,
        "list_knowledge_entries" => exec_list_knowledge_entries(connection, call)?,
        "get_knowledge_entry" => exec_get_knowledge_entry(connection, call)?,
        "list_relationships" => exec_list_relationships(connection, call)?,
        "get_staged_import_summary" => exec_get_staged_import_summary(call)?,
        "list_scratch_notes" => exec_list_scratch_notes(connection, call)?,
        "get_scratch_note" => exec_get_scratch_note(connection, call)?,
        "list_story_briefs" => exec_list_story_briefs(connection, call)?,
        "get_story_brief" => exec_get_story_brief(connection, call)?,
        other => {
            if let Some(sim) = super::simulation_bridge::try_execute_safe(connection, other, call) {
                sim?
            } else {
                return Err(ToolError::new(
                    &call.call_id,
                    error_codes::UNKNOWN_TOOL,
                    format!("no SAFE executor for '{other}'"),
                ));
            }
        }
    };

    let (capped, _) = enforce_json_byte_cap(payload, TOOL_RESULT_MAX_BYTES);
    Ok(ToolResult::success(&call.call_id, capped))
}

fn map_app_err(call_id: &str, err: AppError) -> ToolError {
    let (code, message) = match &err {
        AppError::NotFound(msg) => ("NOT_FOUND", msg.clone()),
        AppError::Validation(msg) => (error_codes::INVALID_ARGUMENTS, msg.clone()),
        other => ("TOOL_EXECUTION_FAILED", other.to_string()),
    };
    ToolError::new(call_id, code, message)
}

fn require_string_arg<'a>(call: &'a ToolCall, key: &str) -> Result<&'a str, ToolError> {
    call.arguments
        .get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            ToolError::new(
                &call.call_id,
                error_codes::INVALID_ARGUMENTS,
                format!("{key} is required"),
            )
        })
}

fn exec_list_projects(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let include_archived = call
        .arguments
        .get("include_archived")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let projects = project_service::list_projects(connection, include_archived)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    let items: Vec<Value> = projects
        .into_iter()
        .map(|p| {
            json!({
                "id": p.id,
                "name": p.name,
                "status": p.status,
                "created_at": p.created_at,
                "updated_at": p.updated_at,
            })
        })
        .collect();
    Ok(json!({ "projects": items }))
}

fn exec_get_project(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let project_id = require_string_arg(call, "project_id")?;
    let p = project_service::get_project(connection, project_id)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    Ok(json!({
        "id": p.id,
        "name": p.name,
        "status": p.status,
        "created_at": p.created_at,
        "updated_at": p.updated_at,
    }))
}

fn exec_open_writing_project(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let project_id = require_string_arg(call, "project_id")?;
    let p = project_service::get_project(connection, project_id)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    Ok(json!({
        "ok": true,
        "action": "open_writing_project",
        "project_id": p.id,
        "name": p.name,
        "status": p.status,
    }))
}

fn exec_open_chapter(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let project_id = require_string_arg(call, "project_id")?;
    let chapter_id = require_string_arg(call, "chapter_id")?;
    let _project = project_service::get_project(connection, project_id)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    let chapter = chapter_service::get_chapter(connection, chapter_id)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    if chapter.project_id != project_id {
        return Err(ToolError::new(
            &call.call_id,
            error_codes::INVALID_ARGUMENTS,
            "chapter_id does not belong to project_id",
        ));
    }
    Ok(json!({
        "ok": true,
        "action": "open_chapter",
        "project_id": project_id,
        "chapter_id": chapter.id,
        "title": chapter.title,
    }))
}

fn exec_open_knowledge_entry(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let project_id = require_string_arg(call, "project_id")?;
    let entry_id = require_string_arg(call, "entry_id")?;
    let _project = project_service::get_project(connection, project_id)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    let entry = knowledge_entry_service::get_knowledge_entry(connection, entry_id)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    if entry.project_id != project_id {
        return Err(ToolError::new(
            &call.call_id,
            error_codes::INVALID_ARGUMENTS,
            "entry_id does not belong to project_id",
        ));
    }
    Ok(json!({
        "ok": true,
        "action": "open_knowledge_entry",
        "project_id": project_id,
        "entry_id": entry.id,
        "name": entry.name,
    }))
}

fn exec_search_project(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let project_id = require_string_arg(call, "project_id")?;
    let query = require_string_arg(call, "query")?;
    let type_id = call
        .arguments
        .get("type_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let tag_id = call
        .arguments
        .get("tag_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let hits = search_service::search_project(connection, project_id, query, type_id, tag_id)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    let items: Vec<Value> = hits
        .into_iter()
        .take(25)
        .map(|h| match h {
            crate::models::SearchHit::Chapter {
                id,
                project_id,
                title,
                matched_fields,
                ..
            } => json!({
                "kind": "chapter",
                "id": id,
                "project_id": project_id,
                "title": title,
                "matched_fields": matched_fields,
            }),
            crate::models::SearchHit::KnowledgeEntry {
                id,
                project_id,
                name,
                summary,
                matched_fields,
                ..
            } => json!({
                "kind": "knowledge_entry",
                "id": id,
                "project_id": project_id,
                "title": name,
                "summary": summary,
                "matched_fields": matched_fields,
            }),
        })
        .collect();
    Ok(json!({ "hits": items }))
}

fn exec_list_volumes(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let project_id = require_string_arg(call, "project_id")?;
    let volumes = volume_service::list_volumes(connection, project_id)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    let items: Vec<Value> = volumes
        .into_iter()
        .map(|v| {
            json!({
                "id": v.id,
                "project_id": v.project_id,
                "title": v.title,
                "description": v.description,
                "matter": v.matter,
                "sort_order": v.sort_order,
            })
        })
        .collect();
    Ok(json!({ "volumes": items }))
}

fn exec_list_chapters(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let project_id = require_string_arg(call, "project_id")?;
    let chapters = chapter_service::list_chapters(connection, project_id)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    let items: Vec<Value> = chapters
        .into_iter()
        .map(|c| {
            json!({
                "id": c.id,
                "project_id": c.project_id,
                "volume_id": c.volume_id,
                "parent_id": c.parent_id,
                "title": c.title,
                "sort_order": c.sort_order,
                "status": c.status,
                "role": c.role,
                "matter": c.matter,
                "word_count": c.word_count,
            })
        })
        .collect();
    Ok(json!({ "chapters": items }))
}

fn exec_get_chapter(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let project_id = require_string_arg(call, "project_id")?;
    let chapter_id = require_string_arg(call, "chapter_id")?;
    let chapter = chapter_service::get_chapter(connection, chapter_id)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    if chapter.project_id != project_id {
        return Err(ToolError::new(
            &call.call_id,
            "PROJECT_ENTITY_MISMATCH",
            "chapter does not belong to the requested project",
        ));
    }

    let include_content = call
        .arguments
        .get("include_content")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let matter = match chapter.volume_id.as_deref() {
        Some(volume_id) => volume_service::get_volume(connection, volume_id)
            .map(|v| v.matter)
            .unwrap_or(crate::models::VolumeMatter::Body),
        None => crate::models::VolumeMatter::Body,
    };

    let mut body = json!({
        "id": chapter.id,
        "project_id": chapter.project_id,
        "volume_id": chapter.volume_id,
        "parent_id": chapter.parent_id,
        "title": chapter.title,
        "sort_order": chapter.sort_order,
        "status": chapter.status,
        "role": chapter.role,
        "matter": matter,
        "word_count": chapter.word_count,
        "updated_at": chapter.updated_at,
    });

    if include_content {
        let requested = call
            .arguments
            .get("max_content_chars")
            .and_then(|v| v.as_u64())
            .map(|n| n as usize)
            .unwrap_or(CHAPTER_CONTENT_DEFAULT_CHARS);
        let max_chars = requested
            .clamp(1, CHAPTER_CONTENT_ABS_MAX_CHARS);
        let (excerpt, truncated) = truncate_chars(&chapter.content, max_chars);
        let content_chars = excerpt.chars().count();
        body.as_object_mut().unwrap().insert(
            "content".into(),
            Value::String(excerpt),
        );
        body.as_object_mut().unwrap().insert(
            "content_truncated".into(),
            Value::Bool(truncated),
        );
        body.as_object_mut().unwrap().insert(
            "content_chars".into(),
            json!(content_chars),
        );
    }

    Ok(body)
}

fn exec_list_knowledge_types(
    connection: &Connection,
    call: &ToolCall,
) -> Result<Value, ToolError> {
    let project_id = require_string_arg(call, "project_id")?;
    let types = knowledge_type_service::list_knowledge_types(connection, project_id)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    let items: Vec<Value> = types
        .into_iter()
        .map(|t| {
            // Include schema so WRITE tools can fill custom_fields by field key.
            let schema = serde_json::from_str::<Value>(&t.schema).unwrap_or_else(|_| json!({}));
            json!({
                "id": t.id,
                "name": t.name,
                "description": t.description,
                "is_builtin": t.is_builtin,
                "schema": schema,
            })
        })
        .collect();
    Ok(json!({ "types": items }))
}

fn exec_list_knowledge_entries(
    connection: &Connection,
    call: &ToolCall,
) -> Result<Value, ToolError> {
    let project_id = require_string_arg(call, "project_id")?;
    let type_id = call
        .arguments
        .get("type_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let entries =
        knowledge_entry_service::list_knowledge_entries(connection, project_id, type_id, None)
            .map_err(|e| map_app_err(&call.call_id, e))?;
    let items: Vec<Value> = entries
        .into_iter()
        .map(|e| {
            // Metadata-oriented list: omit bulky custom_fields dumps.
            json!({
                "id": e.id,
                "project_id": e.project_id,
                "type_id": e.type_id,
                "name": e.name,
                "summary": e.summary,
            })
        })
        .collect();
    Ok(json!({ "entries": items }))
}

fn exec_get_knowledge_entry(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let project_id = require_string_arg(call, "project_id")?;
    let entry_id = require_string_arg(call, "entry_id")?;
    let entry = knowledge_entry_service::get_knowledge_entry(connection, entry_id)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    if entry.project_id != project_id {
        return Err(ToolError::new(
            &call.call_id,
            "PROJECT_ENTITY_MISMATCH",
            "knowledge entry does not belong to the requested project",
        ));
    }

    let mut truncated = false;
    let mut content = entry.content.clone();
    let mut custom_fields = entry.custom_fields.clone();
    let mut summary = entry.summary.clone();

    // Fit under knowledge budget by truncating largest text fields first.
    let mut probe = json!({
        "id": entry.id,
        "project_id": entry.project_id,
        "type_id": entry.type_id,
        "name": entry.name,
        "summary": summary,
        "content": content,
        "custom_fields": custom_fields,
    });
    let mut encoded = serde_json::to_vec(&probe).unwrap_or_default();
    if encoded.len() > KNOWLEDGE_ENTRY_MAX_BYTES {
        truncated = true;
        // Progressive truncation of content then custom_fields then summary.
        let (c, _) = truncate_chars(&content, 2_000);
        content = c;
        let (cf, _) = truncate_chars(&custom_fields, 2_000);
        custom_fields = cf;
        let (s, _) = truncate_chars(&summary, 500);
        summary = s;
        probe = json!({
            "id": entry.id,
            "project_id": entry.project_id,
            "type_id": entry.type_id,
            "name": entry.name,
            "summary": summary,
            "content": content,
            "custom_fields": custom_fields,
            "truncated": true,
        });
        encoded = serde_json::to_vec(&probe).unwrap_or_default();
        if encoded.len() > KNOWLEDGE_ENTRY_MAX_BYTES {
            let (c2, _) = truncate_chars(&content, 400);
            let (cf2, _) = truncate_chars(&custom_fields, 400);
            probe = json!({
                "id": entry.id,
                "project_id": entry.project_id,
                "type_id": entry.type_id,
                "name": entry.name,
                "summary": truncate_chars(&summary, 200).0,
                "content": c2,
                "custom_fields": cf2,
                "truncated": true,
            });
        }
    }

    if truncated {
        if let Some(obj) = probe.as_object_mut() {
            obj.insert("truncated".into(), Value::Bool(true));
        }
    } else if let Some(obj) = probe.as_object_mut() {
        obj.insert("truncated".into(), Value::Bool(false));
    }

    Ok(probe)
}

fn exec_list_relationships(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let project_id = require_string_arg(call, "project_id")?;
    let focus_kind = require_string_arg(call, "focus_kind")?;
    let focus_id = require_string_arg(call, "focus_id")?;

    match focus_kind {
        "chapter" => {
            let chapter = chapter_service::get_chapter(connection, focus_id)
                .map_err(|e| map_app_err(&call.call_id, e))?;
            if chapter.project_id != project_id {
                return Err(ToolError::new(
                    &call.call_id,
                    "PROJECT_ENTITY_MISMATCH",
                    "chapter does not belong to the requested project",
                ));
            }
            let rows = relationship_service::list_chapter_relationships(connection, focus_id)
                .map_err(|e| map_app_err(&call.call_id, e))?;
            let items: Vec<Value> = rows
                .into_iter()
                .map(|r| {
                    json!({
                        "id": r.id,
                        "source_type": r.source_type,
                        "source_id": r.source_id,
                        "target_type": r.target_type,
                        "target_id": r.target_id,
                        "relationship_type": r.relationship_type,
                        "description": r.description,
                        "direction": r.direction,
                        "counterpart_kind": "knowledge_entry",
                        "counterpart_id": r.entry.id,
                        "counterpart_name": r.entry.name,
                    })
                })
                .collect();
            Ok(json!({ "focus_kind": "chapter", "focus_id": focus_id, "relationships": items }))
        }
        "knowledge_entry" => {
            let entry = knowledge_entry_service::get_knowledge_entry(connection, focus_id)
                .map_err(|e| map_app_err(&call.call_id, e))?;
            if entry.project_id != project_id {
                return Err(ToolError::new(
                    &call.call_id,
                    "PROJECT_ENTITY_MISMATCH",
                    "knowledge entry does not belong to the requested project",
                ));
            }
            let entry_rels =
                relationship_service::list_entry_relationships(connection, focus_id)
                    .map_err(|e| map_app_err(&call.call_id, e))?;
            let chapter_rels =
                relationship_service::list_entry_chapter_relationships(connection, focus_id)
                    .map_err(|e| map_app_err(&call.call_id, e))?;
            let mut items: Vec<Value> = entry_rels
                .into_iter()
                .map(|r| {
                    let (counterpart_id, counterpart_name) = if r.direction == "outgoing" {
                        (r.target_entry.id, r.target_entry.name)
                    } else {
                        (r.source_entry.id, r.source_entry.name)
                    };
                    json!({
                        "id": r.id,
                        "source_type": r.source_type,
                        "source_id": r.source_id,
                        "target_type": r.target_type,
                        "target_id": r.target_id,
                        "relationship_type": r.relationship_type,
                        "description": r.description,
                        "direction": r.direction,
                        "counterpart_kind": "knowledge_entry",
                        "counterpart_id": counterpart_id,
                        "counterpart_name": counterpart_name,
                    })
                })
                .collect();
            for r in chapter_rels {
                items.push(json!({
                    "id": r.id,
                    "source_type": r.source_type,
                    "source_id": r.source_id,
                    "target_type": r.target_type,
                    "target_id": r.target_id,
                    "relationship_type": r.relationship_type,
                    "description": r.description,
                    "direction": r.direction,
                    "counterpart_kind": "chapter",
                    "counterpart_id": r.chapter.id,
                    "counterpart_name": r.chapter.title,
                }));
            }
            Ok(json!({
                "focus_kind": "knowledge_entry",
                "focus_id": focus_id,
                "relationships": items
            }))
        }
        other => Err(ToolError::new(
            &call.call_id,
            error_codes::INVALID_ARGUMENTS,
            format!("focus_kind must be chapter or knowledge_entry, got '{other}'"),
        )),
    }
}

fn exec_get_staged_import_summary(call: &ToolCall) -> Result<Value, ToolError> {
    let staged_import_id = require_string_arg(call, "staged_import_id")?;
    let mode = match call
        .arguments
        .get("mode")
        .and_then(|v| v.as_str())
        .unwrap_or("single")
    {
        "split_md_headings" => ImportSplitMode::SplitMdHeadings,
        _ => ImportSplitMode::Single,
    };
    import_service::summary_for_agent(import_staging::global().as_ref(), staged_import_id, mode)
        .map_err(|e| map_app_err(&call.call_id, e))
}

fn exec_list_scratch_notes(
    connection: &Connection,
    call: &ToolCall,
) -> Result<Value, ToolError> {
    let notes = scratch_service::list_notes(connection)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    let items: Vec<Value> = notes
        .into_iter()
        .map(|n| {
            json!({
                "id": n.id,
                "title": n.title,
                "sort_order": n.sort_order,
                "updated_at": n.updated_at,
            })
        })
        .collect();
    Ok(json!({ "notes": items }))
}

fn exec_get_scratch_note(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let note_id = require_string_arg(call, "note_id")?;
    let note = scratch_service::get_note(connection, note_id)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    let requested = call
        .arguments
        .get("max_content_chars")
        .and_then(|v| v.as_u64())
        .map(|n| n as usize)
        .unwrap_or(CHAPTER_CONTENT_DEFAULT_CHARS);
    let max_chars = requested.clamp(1, CHAPTER_CONTENT_ABS_MAX_CHARS);
    let (body, truncated) = truncate_chars(&note.body, max_chars);
    Ok(json!({
        "id": note.id,
        "title": note.title,
        "sort_order": note.sort_order,
        "updated_at": note.updated_at,
        "body": body,
        "body_truncated": truncated,
        "body_chars": body.chars().count(),
    }))
}

fn exec_list_story_briefs(
    connection: &Connection,
    call: &ToolCall,
) -> Result<Value, ToolError> {
    let briefs = story_brief_service::list_briefs(connection)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    let items: Vec<Value> = briefs
        .into_iter()
        .map(|b| {
            json!({
                "id": b.id,
                "title": b.title,
                "sort_order": b.sort_order,
                "updated_at": b.updated_at,
            })
        })
        .collect();
    Ok(json!({ "briefs": items }))
}

fn exec_get_story_brief(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let brief_id = require_string_arg(call, "brief_id")?;
    let brief = story_brief_service::get_brief(connection, brief_id)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    let requested = call
        .arguments
        .get("max_field_chars")
        .and_then(|v| v.as_u64())
        .map(|n| n as usize)
        .unwrap_or(CHAPTER_CONTENT_DEFAULT_CHARS);
    let max_chars = requested.clamp(1, CHAPTER_CONTENT_ABS_MAX_CHARS);
    let (core_desire, desire_truncated) = truncate_chars(&brief.core_desire, max_chars);
    let (core_event, event_truncated) = truncate_chars(&brief.core_event, max_chars);
    let (core_midpoint, midpoint_truncated) = truncate_chars(&brief.core_midpoint, max_chars);
    let (core_ending, ending_truncated) = truncate_chars(&brief.core_ending, max_chars);
    Ok(json!({
        "id": brief.id,
        "title": brief.title,
        "sort_order": brief.sort_order,
        "updated_at": brief.updated_at,
        "core_desire": core_desire,
        "core_event": core_event,
        "core_midpoint": core_midpoint,
        "core_ending": core_ending,
        "fields_truncated": desire_truncated
            || event_truncated
            || midpoint_truncated
            || ending_truncated,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::tool::types::{RiskTier, ScopeClass, ToolDeclaration, ToolId};
    use crate::db::open_memory_migrated;
    use crate::models::{
        CreateChapterInput, CreateKnowledgeEntryInput, CreateProjectInput, CreateVolumeInput,
        ProjectStatus, SaveChapterContentInput,
    };
    use crate::services::{knowledge_type_service, project_service, volume_service};

    fn chapter_decl() -> ToolDeclaration {
        ToolDeclaration {
            id: ToolId::new("get_chapter"),
            name: "get_chapter".into(),
            description: "t".into(),
            parameters: json!({}),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        }
    }

    #[test]
    fn chapter_content_truncated_and_marked() {
        let conn = open_memory_migrated().expect("db");
        let project = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "P".into(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .unwrap();
        let volume = volume_service::create_volume(
            &conn,
            CreateVolumeInput {
                project_id: project.id.clone(),
                title: "V".into(),
                description: None,
            },
        )
        .unwrap();
        let long = "字".repeat(5_000);
        let chapter = chapter_service::create_chapter(
            &conn,
            CreateChapterInput {
                project_id: project.id.clone(),
                volume_id: Some(volume.id),
                title: "C".into(),
                parent_id: None,
                        role: None,
        },
        )
        .unwrap();
        chapter_service::save_chapter_content(
            &conn,
            SaveChapterContentInput {
                id: chapter.id.clone(),
                content: long,
            },
        )
        .unwrap();

        let call = ToolCall {
            call_id: "c1".into(),
            tool_id: ToolId::new("get_chapter"),
            arguments: json!({
                "project_id": project.id,
                "chapter_id": chapter.id,
                "include_content": true,
                "max_content_chars": 100
            }),
        };
        let result = execute_safe_tool(&conn, &chapter_decl(), &call).unwrap();
        assert_eq!(result.payload["content_truncated"], true);
        assert_eq!(result.payload["content_chars"], 100);
        assert_eq!(
            result.payload["content"].as_str().unwrap().chars().count(),
            100
        );
    }

    #[test]
    fn chapter_wrong_project_rejected() {
        let conn = open_memory_migrated().expect("db");
        let a = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "A".into(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .unwrap();
        let b = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "B".into(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .unwrap();
        let volume = volume_service::create_volume(
            &conn,
            CreateVolumeInput {
                project_id: a.id.clone(),
                title: "V".into(),
                description: None,
            },
        )
        .unwrap();
        let chapter = chapter_service::create_chapter(
            &conn,
            CreateChapterInput {
                project_id: a.id,
                volume_id: Some(volume.id),
                title: "C".into(),
                parent_id: None,
                        role: None,
        },
        )
        .unwrap();
        let call = ToolCall {
            call_id: "c1".into(),
            tool_id: ToolId::new("get_chapter"),
            arguments: json!({
                "project_id": b.id,
                "chapter_id": chapter.id,
                "include_content": false
            }),
        };
        let err = execute_safe_tool(&conn, &chapter_decl(), &call).unwrap_err();
        assert_eq!(err.code, "PROJECT_ENTITY_MISMATCH");
    }

    #[test]
    fn archived_project_safe_read_ok() {
        let conn = open_memory_migrated().expect("db");
        let project = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "Arch".into(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .unwrap();
        project_service::archive_project(&conn, &project.id).unwrap();
        let call = ToolCall {
            call_id: "c1".into(),
            tool_id: ToolId::new("get_project"),
            arguments: json!({ "project_id": project.id }),
        };
        let decl = ToolDeclaration {
            id: ToolId::new("get_project"),
            name: "get_project".into(),
            description: "t".into(),
            parameters: json!({}),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::GlobalMetadata,
            requires_project: false,
        };
        let result = execute_safe_tool(&conn, &decl, &call).unwrap();
        assert_eq!(result.payload["id"], project.id);
    }

    #[test]
    fn list_knowledge_types_returns_builtin_ids() {
        let conn = open_memory_migrated().expect("db");
        let project = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "P".into(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .unwrap();
        let call = ToolCall {
            call_id: "c1".into(),
            tool_id: ToolId::new("list_knowledge_types"),
            arguments: json!({ "project_id": project.id }),
        };
        let decl = ToolDeclaration {
            id: ToolId::new("list_knowledge_types"),
            name: "list_knowledge_types".into(),
            description: "t".into(),
            parameters: json!({}),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        };
        let result = execute_safe_tool(&conn, &decl, &call).unwrap();
        let types = result.payload["types"].as_array().unwrap();
        assert!(types.len() >= 6);
        let character = types.iter().find(|t| t["name"] == "Character").unwrap();
        assert_eq!(character["name"], "Character");
        assert_eq!(character["is_builtin"], false);
        let fields = character["schema"]["fields"].as_array().unwrap();
        assert!(
            fields.iter().any(|f| f["key"] == "appearance"),
            "builtin Character schema should expose field keys for Agent custom_fields"
        );
    }

    #[test]
    fn knowledge_entry_sets_truncated_flag() {
        let conn = open_memory_migrated().expect("db");
        let project = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "P".into(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .unwrap();
        let types = knowledge_type_service::list_knowledge_types(&conn, &project.id).unwrap();
        let type_id = types[0].id.clone();
        let huge = "x".repeat(20_000);
        let entry = knowledge_entry_service::create_knowledge_entry(
            &conn,
            CreateKnowledgeEntryInput {
                project_id: project.id.clone(),
                type_id,
                name: "E".into(),
                summary: Some(huge.clone()),
                content: Some(huge),
                custom_fields: None,
            },
        )
        .unwrap();
        let call = ToolCall {
            call_id: "c1".into(),
            tool_id: ToolId::new("get_knowledge_entry"),
            arguments: json!({
                "project_id": project.id,
                "entry_id": entry.id
            }),
        };
        let decl = ToolDeclaration {
            id: ToolId::new("get_knowledge_entry"),
            name: "get_knowledge_entry".into(),
            description: "t".into(),
            parameters: json!({}),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        };
        let result = execute_safe_tool(&conn, &decl, &call).unwrap();
        assert_eq!(result.payload["truncated"], true);
        let bytes = serde_json::to_vec(&result.payload).unwrap();
        assert!(bytes.len() <= TOOL_RESULT_MAX_BYTES);
    }
}
