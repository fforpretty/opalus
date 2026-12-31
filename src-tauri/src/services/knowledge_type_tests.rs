use rusqlite::Connection;

use crate::db;
use crate::error::AppError;
use crate::models::{
    CreateCustomKnowledgeTypeInput, CreateProjectInput, ProjectStatus,
    UpdateCustomKnowledgeTypeInput,
};
use crate::repositories::knowledge_type_repository;
use crate::services::{knowledge_type_service, project_service};
use crate::time_util::utc_now_iso;

fn setup() -> Connection {
    db::open_memory_migrated().expect("migrated db")
}

fn seed_project(connection: &Connection, name: &str) -> String {
    project_service::create_project(
        connection,
        CreateProjectInput {
            name: name.to_string(),
            description: None,
            status: Some(ProjectStatus::Active),
            writing_format: None,
        },
    )
    .expect("project")
    .id
}

fn schema_field_keys(schema: &str) -> Vec<String> {
    let parsed: serde_json::Value = serde_json::from_str(schema).expect("schema json");
    parsed["fields"]
        .as_array()
        .expect("fields array")
        .iter()
        .map(|field| field["key"].as_str().expect("key").to_string())
        .collect()
}

#[test]
fn create_project_seeds_six_editable_default_types() {
    let connection = setup();
    assert_eq!(
        knowledge_type_repository::count_builtins(&connection).expect("count"),
        0
    );

    let project_id = seed_project(&connection, "Novel");
    let types =
        knowledge_type_service::list_knowledge_types(&connection, &project_id).expect("list");
    assert_eq!(types.len(), 6);
    assert!(types.iter().all(|t| !t.is_builtin));
    assert!(types.iter().all(|t| t.project_id.as_deref() == Some(project_id.as_str())));

    let expected: &[(&str, &[&str])] = &[
        (
            "Character",
            &[
                "aliases",
                "age",
                "occupation",
                "affiliation",
                "appearance",
                "personality",
            ],
        ),
        (
            "Location",
            &["region", "climate", "scale", "landmarks", "atmosphere"],
        ),
        (
            "Event",
            &["when", "where", "participants", "outcome", "ongoing"],
        ),
        (
            "Object",
            &["owner", "origin", "material", "powers", "status"],
        ),
        (
            "Organization",
            &["leader", "headquarters", "purpose", "members_note", "status"],
        ),
        (
            "World Rule",
            &[
                "domain",
                "severity",
                "exceptions",
                "consequences",
                "publicly_known",
            ],
        ),
    ];

    for (name, keys) in expected {
        let row = types.iter().find(|t| t.name == *name).expect("type");
        assert_eq!(schema_field_keys(&row.schema), *keys);
    }
}

#[test]
fn different_projects_get_independent_default_types() {
    let connection = setup();
    let project_a = seed_project(&connection, "A");
    let project_b = seed_project(&connection, "B");

    knowledge_type_service::create_custom_knowledge_type(
        &connection,
        CreateCustomKnowledgeTypeInput {
            project_id: project_a.clone(),
            name: "Magic System".to_string(),
            description: Some("A only".to_string()),
            schema: None,
        },
    )
    .expect("custom a");

    let list_a =
        knowledge_type_service::list_knowledge_types(&connection, &project_a).expect("list a");
    let list_b =
        knowledge_type_service::list_knowledge_types(&connection, &project_b).expect("list b");

    assert_eq!(list_a.len(), 7);
    assert_eq!(list_b.len(), 6);
    assert!(list_a.iter().any(|t| t.name == "Magic System"));
    assert!(!list_b.iter().any(|t| t.name == "Magic System"));

    let char_a = list_a.iter().find(|t| t.name == "Character").unwrap().id.clone();
    let char_b = list_b.iter().find(|t| t.name == "Character").unwrap().id.clone();
    assert_ne!(char_a, char_b);
}

#[test]
fn default_types_can_be_updated_and_deleted() {
    let connection = setup();
    let project_id = seed_project(&connection, "Novel");
    let character_id =
        knowledge_type_service::require_type_id_by_name(&connection, &project_id, "Character")
            .expect("character");

    let updated = knowledge_type_service::update_custom_knowledge_type(
        &connection,
        UpdateCustomKnowledgeTypeInput {
            id: character_id.clone(),
            name: "Hero".to_string(),
            description: "renamed default".to_string(),
            schema: r#"{"fields":[{"key":"rank","label":"Rank","type":"text"}]}"#.to_string(),
        },
    )
    .expect("update default");
    assert_eq!(updated.name, "Hero");
    assert!(!updated.is_builtin);

    knowledge_type_service::delete_custom_knowledge_type(&connection, &character_id)
        .expect("delete default");
    assert!(
        knowledge_type_repository::get_by_id(&connection, &character_id)
            .expect("get")
            .is_none()
    );
}

#[test]
fn custom_knowledge_type_crud() {
    let connection = setup();
    let project_id = seed_project(&connection, "Novel");

    let created = knowledge_type_service::create_custom_knowledge_type(
        &connection,
        CreateCustomKnowledgeTypeInput {
            project_id: project_id.clone(),
            name: "  Deep Lore  ".to_string(),
            description: Some(" notes ".to_string()),
            schema: Some(
                r#"{"fields":[{"key":"depth","label":"Depth","type":"number"}]}"#.to_string(),
            ),
        },
    )
    .expect("create");
    assert_eq!(created.name, "Deep Lore");
    assert!(!created.is_builtin);
    assert_eq!(created.project_id.as_deref(), Some(project_id.as_str()));

    let updated = knowledge_type_service::update_custom_knowledge_type(
        &connection,
        UpdateCustomKnowledgeTypeInput {
            id: created.id.clone(),
            name: "Deep Lore".to_string(),
            description: "updated".to_string(),
            schema: "{}".to_string(),
        },
    )
    .expect("update");
    assert_eq!(updated.name, "Deep Lore");
    assert_eq!(updated.description, "updated");
    assert_eq!(updated.schema, "{}");
    assert_eq!(updated.project_id, created.project_id);

    let preview =
        knowledge_type_service::preview_delete_custom_knowledge_type(&connection, &created.id)
            .expect("preview");
    assert_eq!(preview.entry_count, 0);

    knowledge_type_service::delete_custom_knowledge_type(&connection, &created.id).expect("delete");
    assert!(
        knowledge_type_repository::get_by_id(&connection, &created.id)
            .expect("get")
            .is_none()
    );
}

#[test]
fn duplicate_custom_name_in_same_project_is_rejected() {
    let connection = setup();
    let project_id = seed_project(&connection, "Novel");

    // Character already seeded as a default — creating another fails.
    let err = knowledge_type_service::create_custom_knowledge_type(
        &connection,
        CreateCustomKnowledgeTypeInput {
            project_id: project_id.clone(),
            name: "Character".to_string(),
            description: None,
            schema: None,
        },
    )
    .expect_err("duplicate default name");
    assert!(matches!(err, AppError::Validation(_)));

    knowledge_type_service::create_custom_knowledge_type(
        &connection,
        CreateCustomKnowledgeTypeInput {
            project_id: project_id.clone(),
            name: "Faction".to_string(),
            description: None,
            schema: None,
        },
    )
    .expect("first");

    let err = knowledge_type_service::create_custom_knowledge_type(
        &connection,
        CreateCustomKnowledgeTypeInput {
            project_id,
            name: "Faction".to_string(),
            description: None,
            schema: None,
        },
    )
    .expect_err("duplicate");
    assert!(matches!(err, AppError::Validation(_)));
}

#[test]
fn archived_project_rejects_custom_type_writes() {
    let connection = setup();
    let project_id = seed_project(&connection, "Novel");
    let created = knowledge_type_service::create_custom_knowledge_type(
        &connection,
        CreateCustomKnowledgeTypeInput {
            project_id: project_id.clone(),
            name: "Faction".to_string(),
            description: None,
            schema: None,
        },
    )
    .expect("create");

    project_service::archive_project(&connection, &project_id).expect("archive");

    let create_err = knowledge_type_service::create_custom_knowledge_type(
        &connection,
        CreateCustomKnowledgeTypeInput {
            project_id: project_id.clone(),
            name: "Other".to_string(),
            description: None,
            schema: None,
        },
    )
    .expect_err("create on archived");
    assert!(matches!(create_err, AppError::Validation(_)));

    let update_err = knowledge_type_service::update_custom_knowledge_type(
        &connection,
        UpdateCustomKnowledgeTypeInput {
            id: created.id.clone(),
            name: "Renamed".to_string(),
            description: "".to_string(),
            schema: "{}".to_string(),
        },
    )
    .expect_err("update on archived");
    assert!(matches!(update_err, AppError::Validation(_)));

    let delete_err = knowledge_type_service::delete_custom_knowledge_type(&connection, &created.id)
        .expect_err("delete on archived");
    assert!(matches!(delete_err, AppError::Validation(_)));

    let list =
        knowledge_type_service::list_knowledge_types(&connection, &project_id).expect("list");
    assert!(list.iter().any(|item| item.id == created.id));
}

#[test]
fn cannot_mutate_another_projects_custom_type_via_wrong_project_context() {
    let connection = setup();
    let project_a = seed_project(&connection, "A");
    let project_b = seed_project(&connection, "B");

    let type_a = knowledge_type_service::create_custom_knowledge_type(
        &connection,
        CreateCustomKnowledgeTypeInput {
            project_id: project_a,
            name: "Secret".to_string(),
            description: None,
            schema: None,
        },
    )
    .expect("type a");

    let list_b =
        knowledge_type_service::list_knowledge_types(&connection, &project_b).expect("list b");
    assert!(!list_b.iter().any(|item| item.id == type_a.id));

    knowledge_type_service::create_custom_knowledge_type(
        &connection,
        CreateCustomKnowledgeTypeInput {
            project_id: project_b,
            name: "Secret".to_string(),
            description: None,
            schema: None,
        },
    )
    .expect("same name other project");
}

#[test]
fn delete_if_unused_conflicts_when_entries_remain() {
    let connection = setup();
    let project_id = seed_project(&connection, "Novel");
    let custom = knowledge_type_service::create_custom_knowledge_type(
        &connection,
        CreateCustomKnowledgeTypeInput {
            project_id: project_id.clone(),
            name: "Spell".to_string(),
            description: None,
            schema: None,
        },
    )
    .expect("type");

    let now = utc_now_iso();
    connection
        .execute(
            "INSERT INTO knowledge_entries (
                id, project_id, type_id, name, summary, content, custom_fields, created_at, updated_at
             ) VALUES (?1, ?2, ?3, 'Fireball', '', '', '{}', ?4, ?4)",
            rusqlite::params!["entry-1", project_id, custom.id, now],
        )
        .expect("seed entry");

    let err = knowledge_type_service::delete_custom_knowledge_type_if_unused(
        &connection,
        &custom.id,
    )
    .expect_err("blocked");
    assert!(matches!(err, AppError::Validation(msg) if msg.starts_with("UNDO_CONFLICT:")));
    assert!(
        knowledge_type_service::list_knowledge_types(&connection, &project_id)
            .expect("list")
            .iter()
            .any(|item| item.id == custom.id)
    );
}

#[test]
fn delete_refuses_while_entries_remain() {
    let connection = setup();
    let project_id = seed_project(&connection, "Novel");
    let custom = knowledge_type_service::create_custom_knowledge_type(
        &connection,
        CreateCustomKnowledgeTypeInput {
            project_id: project_id.clone(),
            name: "Spell".to_string(),
            description: None,
            schema: None,
        },
    )
    .expect("type");

    let now = utc_now_iso();
    connection
        .execute(
            "INSERT INTO knowledge_entries (
                id, project_id, type_id, name, summary, content, custom_fields, created_at, updated_at
             ) VALUES (?1, ?2, ?3, 'Fireball', '', '', '{}', ?4, ?4)",
            rusqlite::params!["entry-1", project_id, custom.id, now],
        )
        .expect("seed entry");

    let preview =
        knowledge_type_service::preview_delete_custom_knowledge_type(&connection, &custom.id)
            .expect("preview");
    assert_eq!(preview.entry_count, 1);

    let err = knowledge_type_service::delete_custom_knowledge_type(&connection, &custom.id)
        .expect_err("blocked while entries remain");
    assert!(matches!(err, AppError::Validation(msg) if msg.contains("delete them first")));
    assert!(
        knowledge_type_service::list_knowledge_types(&connection, &project_id)
            .expect("list")
            .iter()
            .any(|item| item.id == custom.id)
    );
    let remaining: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM knowledge_entries WHERE id = 'entry-1'",
            [],
            |row| row.get(0),
        )
        .expect("count");
    assert_eq!(remaining, 1);
}

#[test]
fn empty_name_is_rejected() {
    let connection = setup();
    let project_id = seed_project(&connection, "Novel");
    let err = knowledge_type_service::create_custom_knowledge_type(
        &connection,
        CreateCustomKnowledgeTypeInput {
            project_id,
            name: "   ".to_string(),
            description: None,
            schema: None,
        },
    )
    .expect_err("empty name");
    assert!(matches!(err, AppError::Validation(_)));
}

#[test]
fn create_rejects_invalid_schema_json_as_validation() {
    let connection = setup();
    let project_id = seed_project(&connection, "Novel");
    let err = knowledge_type_service::create_custom_knowledge_type(
        &connection,
        CreateCustomKnowledgeTypeInput {
            project_id,
            name: "Broken".to_string(),
            description: None,
            schema: Some("not-json".to_string()),
        },
    )
    .expect_err("bad schema");
    assert!(matches!(err, AppError::Validation(_)));
}
