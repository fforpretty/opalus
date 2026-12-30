use rusqlite::Connection;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{
    CreateCustomKnowledgeTypeInput, KnowledgeType, KnowledgeTypeDeletePreview,
    UpdateCustomKnowledgeTypeInput,
};
use crate::repositories::knowledge_type_repository;
use crate::services::knowledge_field_json;
use crate::services::project_guard;
use crate::time_util::utc_now_iso;

pub fn list_knowledge_types(
    connection: &Connection,
    project_id: &str,
) -> Result<Vec<KnowledgeType>, AppError> {
    project_guard::require_existing_project(connection, project_id)?;
    knowledge_type_repository::list_for_project(connection, project_id)
}

/// Resolve a project type id by exact display name (e.g. `"Character"`).
pub fn require_type_id_by_name(
    connection: &Connection,
    project_id: &str,
    name: &str,
) -> Result<String, AppError> {
    let types = list_knowledge_types(connection, project_id)?;
    types
        .into_iter()
        .find(|t| t.name == name)
        .map(|t| t.id)
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "knowledge type named '{name}' not found in project"
            ))
        })
}

pub fn create_custom_knowledge_type(
    connection: &Connection,
    input: CreateCustomKnowledgeTypeInput,
) -> Result<KnowledgeType, AppError> {
    project_guard::require_writable_project(connection, &input.project_id)?;
    let name = normalize_name(&input.name)?;
    let description = input.description.unwrap_or_default().trim().to_string();
    let schema = knowledge_field_json::normalize_schema(input.schema.as_deref())?;

    let knowledge_type = KnowledgeType {
        id: Uuid::new_v4().to_string(),
        project_id: Some(input.project_id),
        name,
        description,
        is_builtin: false,
        schema,
        created_at: utc_now_iso(),
    };

    let tx = connection.unchecked_transaction()?;
    knowledge_type_repository::insert(&tx, &knowledge_type).map_err(map_unique_name_error)?;
    tx.commit()?;
    Ok(knowledge_type)
}

pub fn update_custom_knowledge_type(
    connection: &Connection,
    input: UpdateCustomKnowledgeTypeInput,
) -> Result<KnowledgeType, AppError> {
    let existing = require_project_type(connection, &input.id)?;

    let project_id = existing.project_id.clone().ok_or_else(|| {
        AppError::Internal("knowledge type missing project_id".to_string())
    })?;
    project_guard::require_writable_project(connection, &project_id)?;

    let knowledge_type = KnowledgeType {
        name: normalize_name(&input.name)?,
        description: input.description.trim().to_string(),
        schema: knowledge_field_json::normalize_schema(Some(&input.schema))?,
        // Keep identity / ownership immutable.
        ..existing
    };

    let tx = connection.unchecked_transaction()?;
    knowledge_type_repository::update(&tx, &knowledge_type).map_err(map_unique_name_error)?;
    tx.commit()?;
    Ok(knowledge_type)
}

pub fn preview_delete_custom_knowledge_type(
    connection: &Connection,
    id: &str,
) -> Result<KnowledgeTypeDeletePreview, AppError> {
    let existing = require_project_type(connection, id)?;
    let project_id = existing.project_id.as_deref().ok_or_else(|| {
        AppError::Internal("knowledge type missing project_id".to_string())
    })?;
    project_guard::require_existing_project(connection, project_id)?;
    Ok(KnowledgeTypeDeletePreview {
        entry_count: knowledge_type_repository::count_entries_for_type(connection, id)?,
    })
}

/// Delete a custom knowledge type. Entries must already be gone — never cascade.
pub fn delete_custom_knowledge_type(connection: &Connection, id: &str) -> Result<(), AppError> {
    delete_custom_knowledge_type_inner(connection, id, false)
}

/// Undo path for `create_knowledge_type`: refuse with `UNDO_CONFLICT` if entries remain.
pub fn delete_custom_knowledge_type_if_unused(
    connection: &Connection,
    id: &str,
) -> Result<(), AppError> {
    delete_custom_knowledge_type_inner(connection, id, true)
}

fn delete_custom_knowledge_type_inner(
    connection: &Connection,
    id: &str,
    for_undo: bool,
) -> Result<(), AppError> {
    let existing = require_project_type(connection, id)?;
    let project_id = existing.project_id.as_deref().ok_or_else(|| {
        AppError::Internal("knowledge type missing project_id".to_string())
    })?;
    project_guard::require_writable_project(connection, project_id)?;

    let tx = connection.unchecked_transaction()?;
    let still_there = require_project_type(&tx, id)?;
    let project_id = still_there.project_id.as_deref().ok_or_else(|| {
        AppError::Internal("knowledge type missing project_id".to_string())
    })?;
    project_guard::require_writable_project(&tx, project_id)?;

    let entry_count = knowledge_type_repository::count_entries_for_type(&tx, id)?;
    if entry_count > 0 {
        return Err(AppError::Validation(if for_undo {
            format!(
                "UNDO_CONFLICT:knowledge type still has {entry_count} knowledge entry(ies); not deleting"
            )
        } else {
            format!(
                "knowledge type still has {entry_count} knowledge entry(ies); delete them first"
            )
        }));
    }

    knowledge_type_repository::delete(&tx, id)?;
    tx.commit()?;
    Ok(())
}

fn require_project_type(connection: &Connection, id: &str) -> Result<KnowledgeType, AppError> {
    let existing = knowledge_type_repository::get_by_id(connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("knowledge type not found: {id}")))?;
    if existing.project_id.is_none() {
        return Err(AppError::Validation(
            "knowledge type is not project-scoped".to_string(),
        ));
    }
    Ok(existing)
}

fn normalize_name(name: &str) -> Result<String, AppError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(
            "knowledge type name is required".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

fn map_unique_name_error(error: AppError) -> AppError {
    match error {
        AppError::Database(message)
            if message.contains("idx_knowledge_types_project_name")
                || message.contains("UNIQUE constraint failed") =>
        {
            AppError::Validation(
                "a knowledge type with this name already exists in the project".to_string(),
            )
        }
        other => other,
    }
}
