//! Per-project default knowledge types (formerly global builtins).
//!
//! Seeded once when a project is created. Users may rename, edit schema, or delete them.

use rusqlite::{Connection, OptionalExtension};
use uuid::Uuid;

use crate::error::AppError;
use crate::models::KnowledgeType;
use crate::repositories::knowledge_type_repository;
use crate::time_util::utc_now_iso;

#[derive(Clone, Copy)]
struct DefaultTypeTemplate {
    name: &'static str,
    description: &'static str,
    schema: &'static str,
}

const DEFAULT_TYPE_TEMPLATES: &[DefaultTypeTemplate] = &[
    DefaultTypeTemplate {
        name: "Character",
        description: "A protagonist, supporting character, or other person.",
        schema: r#"{"fields":[{"key":"aliases","label":"Aliases","type":"text"},{"key":"age","label":"Age","type":"text"},{"key":"occupation","label":"Occupation","type":"text"},{"key":"affiliation","label":"Affiliation","type":"text"},{"key":"appearance","label":"Appearance","type":"textarea"},{"key":"personality","label":"Personality","type":"textarea"}]}"#,
    },
    DefaultTypeTemplate {
        name: "Location",
        description: "A city, region, building, or other place.",
        schema: r#"{"fields":[{"key":"region","label":"Region","type":"text"},{"key":"climate","label":"Climate","type":"text"},{"key":"scale","label":"Scale","type":"text"},{"key":"landmarks","label":"Landmarks","type":"textarea"},{"key":"atmosphere","label":"Atmosphere","type":"textarea"}]}"#,
    },
    DefaultTypeTemplate {
        name: "Event",
        description: "A historical or ongoing event.",
        schema: r#"{"fields":[{"key":"when","label":"When","type":"text"},{"key":"where","label":"Where","type":"text"},{"key":"participants","label":"Participants","type":"textarea"},{"key":"outcome","label":"Outcome","type":"textarea"},{"key":"ongoing","label":"Ongoing","type":"boolean"}]}"#,
    },
    DefaultTypeTemplate {
        name: "Object",
        description: "An important item or artifact.",
        schema: r#"{"fields":[{"key":"owner","label":"Owner","type":"text"},{"key":"origin","label":"Origin","type":"text"},{"key":"material","label":"Material","type":"text"},{"key":"powers","label":"Powers","type":"textarea"},{"key":"status","label":"Status","type":"text"}]}"#,
    },
    DefaultTypeTemplate {
        name: "Organization",
        description: "A faction, guild, institution, or other group.",
        schema: r#"{"fields":[{"key":"leader","label":"Leader","type":"text"},{"key":"headquarters","label":"Headquarters","type":"text"},{"key":"purpose","label":"Purpose","type":"textarea"},{"key":"members_note","label":"Members","type":"textarea"},{"key":"status","label":"Status","type":"text"}]}"#,
    },
    DefaultTypeTemplate {
        name: "World Rule",
        description: "A rule governing the fictional world.",
        schema: r#"{"fields":[{"key":"domain","label":"Domain","type":"text"},{"key":"severity","label":"Severity","type":"text"},{"key":"exceptions","label":"Exceptions","type":"textarea"},{"key":"consequences","label":"Consequences","type":"textarea"},{"key":"publicly_known","label":"Publicly known","type":"boolean"}]}"#,
    },
];

/// Insert the six default knowledge types for a newly created project.
/// Skips a template when the project already has a type with that name.
pub fn seed_default_types_for_project(
    connection: &Connection,
    project_id: &str,
) -> Result<Vec<KnowledgeType>, AppError> {
    let now = utc_now_iso();
    let mut created = Vec::with_capacity(DEFAULT_TYPE_TEMPLATES.len());
    for template in DEFAULT_TYPE_TEMPLATES {
        if type_name_exists(connection, project_id, template.name)? {
            continue;
        }
        let knowledge_type = KnowledgeType {
            id: Uuid::new_v4().to_string(),
            project_id: Some(project_id.to_string()),
            name: template.name.to_string(),
            description: template.description.to_string(),
            is_builtin: false,
            schema: template.schema.to_string(),
            created_at: now.clone(),
        };
        knowledge_type_repository::insert(connection, &knowledge_type)?;
        created.push(knowledge_type);
    }
    Ok(created)
}

fn type_name_exists(
    connection: &Connection,
    project_id: &str,
    name: &str,
) -> Result<bool, AppError> {
    let exists: bool = connection.query_row(
        "SELECT EXISTS(
            SELECT 1 FROM knowledge_types
            WHERE project_id = ?1 AND name = ?2
         )",
        rusqlite::params![project_id, name],
        |row| row.get(0),
    )?;
    Ok(exists)
}

/// One-shot migration: clone legacy global builtins into each project, remap entries, drop globals.
pub fn migrate_legacy_builtins_to_project_defaults(
    connection: &Connection,
) -> Result<(), AppError> {
    let mut project_ids: Vec<String> = Vec::new();
    {
        let mut stmt = connection.prepare("SELECT id FROM projects")?;
        let rows = stmt.query_map([], |row| row.get(0))?;
        for row in rows {
            project_ids.push(row?);
        }
    }

    let builtins: Vec<(String, String, String, String)> = {
        let mut stmt = connection.prepare(
            "SELECT id, name, description, schema FROM knowledge_types WHERE is_builtin = 1",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        out
    };

    if builtins.is_empty() {
        return Ok(());
    }

    let now = utc_now_iso();
    for project_id in &project_ids {
        for (old_id, name, description, schema) in &builtins {
            let target_id = if let Some(existing_id) =
                find_project_type_id_by_name(connection, project_id, name)?
            {
                existing_id
            } else {
                let new_id = Uuid::new_v4().to_string();
                knowledge_type_repository::insert(
                    connection,
                    &KnowledgeType {
                        id: new_id.clone(),
                        project_id: Some(project_id.clone()),
                        name: name.clone(),
                        description: description.clone(),
                        is_builtin: false,
                        schema: schema.clone(),
                        created_at: now.clone(),
                    },
                )?;
                new_id
            };

            connection.execute(
                "UPDATE knowledge_entries
                 SET type_id = ?1
                 WHERE project_id = ?2 AND type_id = ?3",
                rusqlite::params![target_id, project_id, old_id],
            )?;
        }
    }

    // Entries that somehow still point at globals (no owning project match) are blocked by FK
    // after delete — remapped above for all projects.
    connection.execute("DELETE FROM knowledge_types WHERE is_builtin = 1", [])?;
    connection.execute("DROP INDEX IF EXISTS idx_knowledge_types_builtin_name", [])?;
    Ok(())
}

fn find_project_type_id_by_name(
    connection: &Connection,
    project_id: &str,
    name: &str,
) -> Result<Option<String>, AppError> {
    connection
        .query_row(
            "SELECT id FROM knowledge_types
             WHERE project_id = ?1 AND name = ?2 AND is_builtin = 0
             LIMIT 1",
            rusqlite::params![project_id, name],
            |row| row.get(0),
        )
        .optional()
        .map_err(AppError::from)
}
