use rusqlite::Connection;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{
    CreateKnowledgeEntryInput, KnowledgeEntry, KnowledgeEntryDeletePreview, KnowledgeEntrySummary,
    KnowledgeType, LibraryKnowledgeEntry, ListLibraryKnowledgeEntriesInput, Tag,
    UpdateKnowledgeEntryInput,
};
use crate::repositories::{
    knowledge_entry_repository, knowledge_type_repository, relationship_repository, tag_repository,
};
use crate::services::knowledge_field_json;
use crate::services::project_guard;
use crate::time_util::utc_now_iso;

pub fn list_knowledge_entries(
    connection: &Connection,
    project_id: &str,
    type_id: Option<&str>,
    tag_id: Option<&str>,
) -> Result<Vec<KnowledgeEntrySummary>, AppError> {
    project_guard::require_existing_project(connection, project_id)?;
    if let Some(type_id) = type_id {
        resolve_usable_type(connection, project_id, type_id)?;
    }
    if let Some(tag_id) = tag_id {
        resolve_project_tag(connection, project_id, tag_id)?;
    }
    knowledge_entry_repository::list_by_project(connection, project_id, type_id, tag_id)
}

/// Cross-project Library catalog (ADR-036). Read-only; no writes.
pub fn list_library_knowledge_entries(
    connection: &Connection,
    input: ListLibraryKnowledgeEntriesInput,
) -> Result<Vec<LibraryKnowledgeEntry>, AppError> {
    let project_id = input
        .project_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if let Some(project_id) = project_id {
        project_guard::require_existing_project(connection, project_id)?;
    }
    let type_name = input
        .type_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let query = input
        .query
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    knowledge_entry_repository::list_library(connection, project_id, type_name, query)
}

pub fn list_library_type_names(connection: &Connection) -> Result<Vec<String>, AppError> {
    knowledge_entry_repository::list_library_type_names(connection)
}

pub fn get_knowledge_entry(connection: &Connection, id: &str) -> Result<KnowledgeEntry, AppError> {
    let entry = knowledge_entry_repository::get_by_id(connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("knowledge entry not found: {id}")))?;
    project_guard::require_existing_project(connection, &entry.project_id)?;
    Ok(entry)
}

/// UI "摘要" edits `content` and derives list-card `summary` from it.
/// Agent tools historically filled `summary` / `custom_fields` and left `content`
/// empty — coalesce so the detail body is never blank when either text field is set.
fn coalesce_summary_and_content(summary: String, content: String) -> (String, String) {
    let summary = summary.trim().to_string();
    let content = content.trim().to_string();
    if !content.is_empty() {
        let preview = if summary.is_empty() {
            summary_preview_from_content(&content)
        } else {
            summary
        };
        return (preview, content);
    }
    if !summary.is_empty() {
        return (summary_preview_from_content(&summary), summary);
    }
    (String::new(), String::new())
}

fn summary_preview_from_content(content: &str) -> String {
    let trimmed: String = content.split_whitespace().collect::<Vec<_>>().join(" ");
    if trimmed.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() > 120 {
        format!("{}…", chars.into_iter().take(120).collect::<String>())
    } else {
        trimmed
    }
}

pub fn create_knowledge_entry(
    connection: &Connection,
    input: CreateKnowledgeEntryInput,
) -> Result<KnowledgeEntry, AppError> {
    project_guard::require_writable_project(connection, &input.project_id)?;
    resolve_usable_type(connection, &input.project_id, &input.type_id)?;

    let name = normalize_name(&input.name)?;
    let (summary, content) = coalesce_summary_and_content(
        input.summary.unwrap_or_default(),
        input.content.unwrap_or_default(),
    );
    let custom_fields =
        knowledge_field_json::normalize_custom_fields(input.custom_fields.as_deref())?;
    let now = utc_now_iso();

    let entry = KnowledgeEntry {
        id: Uuid::new_v4().to_string(),
        project_id: input.project_id,
        type_id: input.type_id,
        name,
        summary,
        content,
        custom_fields,
        created_at: now.clone(),
        updated_at: now,
    };

    let tx = connection.unchecked_transaction()?;
    // Re-check type usability inside the transaction.
    resolve_usable_type(&tx, &entry.project_id, &entry.type_id)?;
    knowledge_entry_repository::insert(&tx, &entry)?;
    tx.commit()?;
    Ok(entry)
}

pub fn update_knowledge_entry(
    connection: &Connection,
    input: UpdateKnowledgeEntryInput,
) -> Result<KnowledgeEntry, AppError> {
    let existing = knowledge_entry_repository::get_by_id(connection, &input.id)?
        .ok_or_else(|| AppError::NotFound(format!("knowledge entry not found: {}", input.id)))?;
    project_guard::require_writable_project(connection, &existing.project_id)?;

    let (summary, content) =
        coalesce_summary_and_content(input.summary, input.content);
    let entry = KnowledgeEntry {
        name: normalize_name(&input.name)?,
        summary,
        content,
        custom_fields: knowledge_field_json::normalize_custom_fields(Some(&input.custom_fields))?,
        updated_at: utc_now_iso(),
        // project_id and type_id stay immutable.
        ..existing
    };

    let tx = connection.unchecked_transaction()?;
    knowledge_entry_repository::update(&tx, &entry)?;
    tx.commit()?;
    Ok(entry)
}

pub fn preview_delete_knowledge_entry(
    connection: &Connection,
    id: &str,
) -> Result<KnowledgeEntryDeletePreview, AppError> {
    let entry = knowledge_entry_repository::get_by_id(connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("knowledge entry not found: {id}")))?;
    project_guard::require_existing_project(connection, &entry.project_id)?;
    Ok(KnowledgeEntryDeletePreview {
        name: entry.name,
        relationship_count: relationship_repository::count_for_knowledge_entry(connection, id)?,
    })
}

pub fn delete_knowledge_entry(connection: &Connection, id: &str) -> Result<(), AppError> {
    let existing = knowledge_entry_repository::get_by_id(connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("knowledge entry not found: {id}")))?;
    project_guard::require_writable_project(connection, &existing.project_id)?;

    let tx = connection.unchecked_transaction()?;
    let still_there = knowledge_entry_repository::get_by_id(&tx, id)?
        .ok_or_else(|| AppError::NotFound(format!("knowledge entry not found: {id}")))?;
    project_guard::require_writable_project(&tx, &still_there.project_id)?;
    // Polymorphic relationship endpoints have no FK CASCADE; clean them in-tx.
    let _ = relationship_repository::count_for_knowledge_entry(&tx, id)?;
    relationship_repository::delete_for_knowledge_entry(&tx, id)?;
    knowledge_entry_repository::delete(&tx, id)?;
    tx.commit()?;
    Ok(())
}

pub(crate) fn resolve_usable_type(
    connection: &Connection,
    project_id: &str,
    type_id: &str,
) -> Result<KnowledgeType, AppError> {
    let knowledge_type = knowledge_type_repository::get_by_id(connection, type_id)?.ok_or_else(
        || {
            let hint = match knowledge_type_repository::list_for_project(connection, project_id) {
                Ok(types) if !types.is_empty() => {
                    let pairs: Vec<String> = types
                        .iter()
                        .take(12)
                        .map(|t| format!("{}={}", t.name, t.id))
                        .collect();
                    format!(
                        "; call list_knowledge_types — available: {}",
                        pairs.join(", ")
                    )
                }
                _ => "; call list_knowledge_types for valid type UUIDs".to_string(),
            };
            AppError::NotFound(format!("knowledge type not found: {type_id}{hint}"))
        },
    )?;

    match knowledge_type.project_id.as_deref() {
        Some(owner) if owner == project_id => Ok(knowledge_type),
        _ => Err(AppError::Validation(
            "knowledge type does not belong to this project".to_string(),
        )),
    }
}

pub(crate) fn resolve_project_tag(
    connection: &Connection,
    project_id: &str,
    tag_id: &str,
) -> Result<Tag, AppError> {
    let tag = tag_repository::get_by_id(connection, tag_id)?
        .ok_or_else(|| AppError::NotFound(format!("tag not found: {tag_id}")))?;
    if tag.project_id != project_id {
        return Err(AppError::Validation(
            "tag does not belong to this project".to_string(),
        ));
    }
    Ok(tag)
}

fn normalize_name(name: &str) -> Result<String, AppError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(
            "knowledge entry name is required".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}
