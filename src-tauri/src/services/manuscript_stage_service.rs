//! Project manuscript stages: snapshots, branches, switch, compare, chapter-pick merge (ADR-050).

use rusqlite::Connection;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{
    Chapter, DeleteManuscriptStageInput, ForkManuscriptBranchInput, MergeManuscriptStageInput,
    ManuscriptBranch, ManuscriptProjectState, ManuscriptStageSummary, ManuscriptTreeView,
    RenameManuscriptStageInput, SaveManuscriptStageInput, StageChapterCompareRow,
    StageChapterContentView, StageCompareResult, StageCompareStatus, StageMergeAction,
    SwitchManuscriptStageInput, Volume,
};
use crate::repositories::{
    chapter_repository, manuscript_stage_repository as repo, relationship_repository,
    volume_repository,
};
use crate::services::{project_guard, project_service};
use crate::time_util::utc_now_iso;

pub fn get_tree(connection: &Connection, project_id: &str) -> Result<ManuscriptTreeView, AppError> {
    project_guard::require_existing_project(connection, project_id)?;
    let state = repo::get_state(connection, project_id)?.unwrap_or(ManuscriptProjectState {
        project_id: project_id.to_string(),
        active_branch_id: None,
        based_on_stage_id: None,
    });
    // Opportunistic GC: empty inactive forks left after delete/fork-without-save.
    prune_empty_fork_branches(connection, project_id, &state)?;
    let all_branches = repo::list_branches(connection, project_id)?;
    let stage_rows = repo::list_stages(connection, project_id)?;
    let used_branch_ids: std::collections::HashSet<String> = stage_rows
        .iter()
        .map(|row| row.branch_id.clone())
        .collect();
    let branch_heads: std::collections::HashSet<String> = all_branches
        .iter()
        .filter_map(|b| b.head_stage_id.clone())
        .collect();
    let branch_names: std::collections::HashMap<String, String> = all_branches
        .iter()
        .map(|b| (b.id.clone(), b.name.clone()))
        .collect();
    // Legend: hide inactive empty fork shells. Keep the active branch even before
    // its first save so a fresh fork remains visible.
    let branches: Vec<ManuscriptBranch> = if stage_rows.is_empty() {
        Vec::new()
    } else {
        all_branches
            .into_iter()
            .filter(|branch| {
                used_branch_ids.contains(&branch.id)
                    || state.active_branch_id.as_deref() == Some(branch.id.as_str())
            })
            .collect()
    };

    let mut stages = Vec::with_capacity(stage_rows.len());
    for row in stage_rows {
        let child_count = repo::count_children(connection, &row.id)?;
        stages.push(ManuscriptStageSummary {
            id: row.id.clone(),
            project_id: row.project_id,
            parent_id: row.parent_id,
            merge_parent_id: row.merge_parent_id,
            branch_id: row.branch_id.clone(),
            branch_name: branch_names
                .get(&row.branch_id)
                .cloned()
                .unwrap_or_else(|| "—".to_string()),
            title: row.title,
            chapter_count: row.chapter_count,
            word_count: row.word_count,
            created_at: row.created_at,
            is_based_on: state.based_on_stage_id.as_deref() == Some(row.id.as_str()),
            is_branch_head: branch_heads.contains(&row.id),
            child_count,
        });
    }

    let stage_count = stages.len() as i64;
    Ok(ManuscriptTreeView {
        state,
        branches,
        stages,
        stage_limit: repo::STAGE_LIMIT_PER_PROJECT,
        stage_count,
    })
}

pub fn save_stage(
    connection: &Connection,
    input: SaveManuscriptStageInput,
) -> Result<ManuscriptStageSummary, AppError> {
    project_guard::require_writable_project(connection, &input.project_id)?;
    let count = repo::count_stages(connection, &input.project_id)?;
    if count >= repo::STAGE_LIMIT_PER_PROJECT {
        return Err(AppError::Validation(format!(
            "stage limit reached ({})",
            repo::STAGE_LIMIT_PER_PROJECT
        )));
    }

    let now = utc_now_iso();
    let tx = connection.unchecked_transaction()?;

    let mut state = repo::get_state(&tx, &input.project_id)?.unwrap_or(ManuscriptProjectState {
        project_id: input.project_id.clone(),
        active_branch_id: None,
        based_on_stage_id: None,
    });

    let branch_id = if let Some(ref id) = state.active_branch_id {
        id.clone()
    } else {
        let primary = ensure_primary_branch(&tx, &input.project_id, &now)?;
        state.active_branch_id = Some(primary.id.clone());
        primary.id
    };

    let volumes = volume_repository::list_by_project(&tx, &input.project_id)?;
    let chapters = chapter_repository::list_full_by_project(&tx, &input.project_id)?;
    let word_count: i64 = chapters.iter().map(|c| c.word_count).sum();
    let title = normalize_title(input.title, &now);

    let stage_id = Uuid::new_v4().to_string();
    let stage = repo::StageRow {
        id: stage_id.clone(),
        project_id: input.project_id.clone(),
        parent_id: state.based_on_stage_id.clone(),
        merge_parent_id: None,
        branch_id: branch_id.clone(),
        title: title.clone(),
        chapter_count: chapters.len() as i64,
        word_count,
        created_at: now.clone(),
    };
    repo::insert_stage(&tx, &stage)?;
    for volume in &volumes {
        repo::insert_stage_volume(&tx, &stage_id, volume)?;
    }
    for chapter in &chapters {
        repo::insert_stage_chapter(&tx, &stage_id, chapter)?;
    }

    repo::set_branch_head(&tx, &branch_id, Some(&stage_id))?;
    state.based_on_stage_id = Some(stage_id.clone());
    repo::upsert_state(&tx, &state)?;
    tx.commit()?;

    let branch = repo::get_branch(connection, &branch_id)?
        .ok_or_else(|| AppError::NotFound(format!("branch not found: {branch_id}")))?;
    Ok(ManuscriptStageSummary {
        id: stage.id,
        project_id: stage.project_id,
        parent_id: stage.parent_id,
        merge_parent_id: stage.merge_parent_id,
        branch_id: stage.branch_id,
        branch_name: branch.name,
        title: stage.title,
        chapter_count: stage.chapter_count,
        word_count: stage.word_count,
        created_at: stage.created_at,
        is_based_on: true,
        is_branch_head: true,
        child_count: 0,
    })
}

pub fn rename_stage(
    connection: &Connection,
    input: RenameManuscriptStageInput,
) -> Result<ManuscriptStageSummary, AppError> {
    let stage = repo::get_stage(connection, &input.stage_id)?
        .ok_or_else(|| AppError::NotFound(format!("stage not found: {}", input.stage_id)))?;
    project_guard::require_writable_project(connection, &stage.project_id)?;
    let title = input.title.trim();
    if title.is_empty() {
        return Err(AppError::Validation("stage title is required".to_string()));
    }
    repo::update_stage_title(connection, &input.stage_id, title)?;
    tree_stage(connection, &input.stage_id)
}

pub fn switch_to_stage(
    connection: &Connection,
    input: SwitchManuscriptStageInput,
) -> Result<ManuscriptTreeView, AppError> {
    project_guard::require_writable_project(connection, &input.project_id)?;
    let stage = repo::get_stage(connection, &input.stage_id)?
        .ok_or_else(|| AppError::NotFound(format!("stage not found: {}", input.stage_id)))?;
    if stage.project_id != input.project_id {
        return Err(AppError::Validation(
            "stage does not belong to this project".to_string(),
        ));
    }

    let volumes = repo::list_stage_volumes(connection, &input.stage_id)?;
    let chapters = repo::list_stage_chapters(connection, &input.stage_id)?;
    let now = utc_now_iso();

    let tx = connection.unchecked_transaction()?;
    relationship_repository::delete_chapter_links_for_project(&tx, &input.project_id)?;
    tx.execute(
        "DELETE FROM chapters WHERE project_id = ?1",
        [&input.project_id],
    )?;
    tx.execute(
        "DELETE FROM volumes WHERE project_id = ?1",
        [&input.project_id],
    )?;

    for volume in &volumes {
        volume_repository::insert(
            &tx,
            &Volume {
                id: volume.volume_id.clone(),
                project_id: input.project_id.clone(),
                title: volume.title.clone(),
                description: volume.description.clone(),
                matter: volume.matter,
                sort_order: volume.sort_order,
                created_at: now.clone(),
                updated_at: now.clone(),
            },
        )?;
    }

    // Parents before children: insert roots first by sorting parent_id nulls first,
    // then iterate until all inserted (handles nesting).
    let mut remaining = chapters;
    let mut guard = 0;
    while !remaining.is_empty() {
        guard += 1;
        if guard > 10_000 {
            return Err(AppError::Validation(
                "chapter parent cycle in stage snapshot".to_string(),
            ));
        }
        let before = remaining.len();
        let mut next = Vec::new();
        for ch in remaining {
            let parent_ok = match &ch.parent_id {
                None => true,
                Some(pid) => chapter_repository::get_by_id(&tx, pid)?.is_some(),
            };
            if !parent_ok {
                next.push(ch);
                continue;
            }
            chapter_repository::insert(
                &tx,
                &Chapter {
                    id: ch.chapter_id.clone(),
                    project_id: input.project_id.clone(),
                    volume_id: ch.volume_id.clone(),
                    parent_id: ch.parent_id.clone(),
                    title: ch.title.clone(),
                    content: ch.content.clone(),
                    sort_order: ch.sort_order,
                    status: ch.status.clone(),
                    role: ch.role,
                    word_count: ch.word_count,
                    created_at: ch.created_at.clone(),
                    updated_at: ch.updated_at.clone(),
                },
            )?;
        }
        if next.len() == before {
            return Err(AppError::Validation(
                "unresolvable chapter parents in stage snapshot".to_string(),
            ));
        }
        remaining = next;
    }

    let mut state = repo::get_state(&tx, &input.project_id)?.unwrap_or(ManuscriptProjectState {
        project_id: input.project_id.clone(),
        active_branch_id: None,
        based_on_stage_id: None,
    });
    state.active_branch_id = Some(stage.branch_id.clone());
    state.based_on_stage_id = Some(stage.id.clone());
    prune_empty_fork_branches(&tx, &input.project_id, &state)?;
    repo::upsert_state(&tx, &state)?;
    tx.commit()?;

    get_tree(connection, &input.project_id)
}

pub fn delete_stage(
    connection: &Connection,
    input: DeleteManuscriptStageInput,
) -> Result<ManuscriptTreeView, AppError> {
    let stage = repo::get_stage(connection, &input.stage_id)?
        .ok_or_else(|| AppError::NotFound(format!("stage not found: {}", input.stage_id)))?;
    project_guard::require_writable_project(connection, &stage.project_id)?;

    let children = repo::count_children(connection, &input.stage_id)?;
    if children > 0 && !input.recursive {
        return Err(AppError::Validation(
            "stage has descendants; confirm recursive delete".to_string(),
        ));
    }

    let project_id = stage.project_id.clone();
    let tx = connection.unchecked_transaction()?;

    let mut state = repo::get_state(&tx, &project_id)?.unwrap_or(ManuscriptProjectState {
        project_id: project_id.clone(),
        active_branch_id: None,
        based_on_stage_id: None,
    });

    let mut to_delete = vec![input.stage_id.clone()];
    if input.recursive {
        to_delete.extend(repo::list_descendant_ids(&tx, &input.stage_id)?);
    }

    // Delete deepest first so parent FK CASCADE is safe; CASCADE on parent_id already
    // deletes children when deleting a parent — delete only the root when recursive.
    if input.recursive {
        repo::delete_stage(&tx, &input.stage_id)?;
    } else {
        for id in &to_delete {
            repo::delete_stage(&tx, id)?;
        }
    }

    // Repair branch heads that pointed at deleted stages.
    let branches = repo::list_branches(&tx, &project_id)?;
    for branch in &branches {
        if let Some(ref head) = branch.head_stage_id {
            if to_delete.iter().any(|id| id == head) || repo::get_stage(&tx, head)?.is_none()
            {
                let stages = repo::list_stages(&tx, &project_id)?;
                let new_head = stages
                    .iter()
                    .rev()
                    .find(|s| s.branch_id == branch.id)
                    .map(|s| s.id.clone());
                repo::set_branch_head(&tx, &branch.id, new_head.as_deref())?;
            }
        }
    }

    if let Some(ref based_on) = state.based_on_stage_id.clone() {
        let gone = to_delete.contains(based_on) || repo::get_stage(&tx, based_on)?.is_none();
        if gone {
            state.based_on_stage_id = None;
        }
    }

    // If the active branch lost all stages, fall back to primary before pruning.
    if let Some(ref active_id) = state.active_branch_id.clone() {
        let owned = repo::count_stages_for_branch(&tx, active_id)?;
        if owned == 0 {
            let primary = repo::list_branches(&tx, &project_id)?
                .into_iter()
                .find(|branch| branch.is_primary);
            state.active_branch_id = primary.map(|branch| branch.id);
        }
    }

    prune_empty_fork_branches(&tx, &project_id, &state)?;
    repo::upsert_state(&tx, &state)?;

    tx.commit()?;
    get_tree(connection, &project_id)
}

pub fn fork_branch(
    connection: &Connection,
    input: ForkManuscriptBranchInput,
) -> Result<ManuscriptBranch, AppError> {
    project_guard::require_writable_project(connection, &input.project_id)?;
    let stage = repo::get_stage(connection, &input.from_stage_id)?
        .ok_or_else(|| AppError::NotFound(format!("stage not found: {}", input.from_stage_id)))?;
    if stage.project_id != input.project_id {
        return Err(AppError::Validation(
            "stage does not belong to this project".to_string(),
        ));
    }
    let name = input.name.trim();
    if name.is_empty() {
        return Err(AppError::Validation("branch name is required".to_string()));
    }

    let now = utc_now_iso();
    let branch = ManuscriptBranch {
        id: Uuid::new_v4().to_string(),
        project_id: input.project_id.clone(),
        name: name.to_string(),
        head_stage_id: Some(stage.id.clone()),
        is_primary: false,
        created_at: now,
    };

    let tx = connection.unchecked_transaction()?;
    repo::insert_branch(&tx, &branch)?;
    if input.switch_to_branch {
        let mut state =
            repo::get_state(&tx, &input.project_id)?.unwrap_or(ManuscriptProjectState {
                project_id: input.project_id.clone(),
                active_branch_id: None,
                based_on_stage_id: None,
            });
        state.active_branch_id = Some(branch.id.clone());
        state.based_on_stage_id = Some(stage.id.clone());
        repo::upsert_state(&tx, &state)?;
    }
    tx.commit()?;
    Ok(branch)
}

pub fn compare_stage(
    connection: &Connection,
    project_id: &str,
    stage_id: &str,
) -> Result<StageCompareResult, AppError> {
    project_guard::require_existing_project(connection, project_id)?;
    let stage = repo::get_stage(connection, stage_id)?
        .ok_or_else(|| AppError::NotFound(format!("stage not found: {stage_id}")))?;
    if stage.project_id != project_id {
        return Err(AppError::Validation(
            "stage does not belong to this project".to_string(),
        ));
    }

    let working = chapter_repository::list_full_by_project(connection, project_id)?;
    let staged = repo::list_stage_chapters(connection, stage_id)?;
    let mut working_map: std::collections::HashMap<String, &Chapter> = working
        .iter()
        .map(|c| (c.id.clone(), c))
        .collect();
    let mut rows = Vec::new();

    for sc in &staged {
        match working_map.remove(&sc.chapter_id) {
            Some(wc) => {
                let same = wc.title == sc.title && wc.content == sc.content;
                rows.push(StageChapterCompareRow {
                    chapter_id: sc.chapter_id.clone(),
                    title: wc.title.clone(),
                    working_title: Some(wc.title.clone()),
                    stage_title: Some(sc.title.clone()),
                    status: if same {
                        StageCompareStatus::Same
                    } else {
                        StageCompareStatus::Different
                    },
                    working_word_count: wc.word_count,
                    stage_word_count: sc.word_count,
                });
            }
            None => {
                rows.push(StageChapterCompareRow {
                    chapter_id: sc.chapter_id.clone(),
                    title: sc.title.clone(),
                    working_title: None,
                    stage_title: Some(sc.title.clone()),
                    status: StageCompareStatus::OnlyStage,
                    working_word_count: 0,
                    stage_word_count: sc.word_count,
                });
            }
        }
    }
    for (_, wc) in working_map {
        rows.push(StageChapterCompareRow {
            chapter_id: wc.id.clone(),
            title: wc.title.clone(),
            working_title: Some(wc.title.clone()),
            stage_title: None,
            status: StageCompareStatus::OnlyWorking,
            working_word_count: wc.word_count,
            stage_word_count: 0,
        });
    }
    rows.sort_by(|a, b| a.title.cmp(&b.title));
    Ok(StageCompareResult {
        stage_id: stage_id.to_string(),
        rows,
    })
}

pub fn get_chapter_contents(
    connection: &Connection,
    project_id: &str,
    stage_id: &str,
    chapter_id: &str,
) -> Result<StageChapterContentView, AppError> {
    project_guard::require_existing_project(connection, project_id)?;
    let working = chapter_repository::get_by_id(connection, chapter_id)?;
    if let Some(ref ch) = working {
        if ch.project_id != project_id {
            return Err(AppError::Validation(
                "chapter does not belong to this project".to_string(),
            ));
        }
    }
    let staged = repo::get_stage_chapter(connection, stage_id, chapter_id)?;
    let title = working
        .as_ref()
        .map(|c| c.title.clone())
        .or_else(|| staged.as_ref().map(|c| c.title.clone()))
        .unwrap_or_else(|| chapter_id.to_string());
    Ok(StageChapterContentView {
        chapter_id: chapter_id.to_string(),
        title,
        working_content: working.map(|c| c.content),
        stage_content: staged.map(|c| c.content),
    })
}

pub fn merge_from_stage(
    connection: &Connection,
    input: MergeManuscriptStageInput,
) -> Result<ManuscriptTreeView, AppError> {
    project_guard::require_writable_project(connection, &input.project_id)?;
    let source = repo::get_stage(connection, &input.source_stage_id)?
        .ok_or_else(|| {
            AppError::NotFound(format!("stage not found: {}", input.source_stage_id))
        })?;
    if source.project_id != input.project_id {
        return Err(AppError::Validation(
            "stage does not belong to this project".to_string(),
        ));
    }

    let now = utc_now_iso();
    let staged_chapters = repo::list_stage_chapters(connection, &input.source_stage_id)?;
    let staged_map: std::collections::HashMap<_, _> = staged_chapters
        .iter()
        .map(|c| (c.chapter_id.clone(), c))
        .collect();
    let staged_volumes = repo::list_stage_volumes(connection, &input.source_stage_id)?;

    let tx = connection.unchecked_transaction()?;

    for decision in &input.decisions {
        match decision.action {
            StageMergeAction::KeepWorking => {}
            StageMergeAction::TakeSource => {
                let Some(sc) = staged_map.get(&decision.chapter_id) else {
                    continue;
                };
                if let Some(mut existing) =
                    chapter_repository::get_by_id(&tx, &decision.chapter_id)?
                {
                    existing.title = sc.title.clone();
                    existing.content = sc.content.clone();
                    existing.word_count = sc.word_count;
                    existing.updated_at = now.clone();
                    chapter_repository::update_title_and_parent(&tx, &existing)?;
                    chapter_repository::update_content(
                        &tx,
                        &existing.id,
                        &existing.content,
                        existing.word_count,
                        &existing.updated_at,
                    )?;
                }
            }
            StageMergeAction::KeepBoth => {
                let Some(sc) = staged_map.get(&decision.chapter_id) else {
                    continue;
                };
                // Ensure volume exists if needed.
                if let Some(ref vid) = sc.volume_id {
                    if volume_repository::get_by_id(&tx, vid)?.is_none() {
                        if let Some(sv) = staged_volumes.iter().find(|v| &v.volume_id == vid) {
                            volume_repository::insert(
                                &tx,
                                &Volume {
                                    id: sv.volume_id.clone(),
                                    project_id: input.project_id.clone(),
                                    title: sv.title.clone(),
                                    description: sv.description.clone(),
                                    matter: sv.matter,
                                    sort_order: sv.sort_order,
                                    created_at: now.clone(),
                                    updated_at: now.clone(),
                                },
                            )?;
                        }
                    }
                }
                let copy_id = Uuid::new_v4().to_string();
                chapter_repository::insert(
                    &tx,
                    &Chapter {
                        id: copy_id,
                        project_id: input.project_id.clone(),
                        volume_id: sc.volume_id.clone(),
                        parent_id: None,
                        title: format!("{} (from stage)", sc.title),
                        content: sc.content.clone(),
                        sort_order: chapter_repository::next_sort_order(
                            &tx,
                            sc.volume_id.as_deref(),
                            None,
                        )?,
                        status: sc.status.clone(),
                        role: None,
                        word_count: sc.word_count,
                        created_at: now.clone(),
                        updated_at: now.clone(),
                    },
                )?;
            }
        }
    }

    for chapter_id in &input.append_chapter_ids {
        let Some(sc) = staged_map.get(chapter_id) else {
            continue;
        };
        if chapter_repository::get_by_id(&tx, chapter_id)?.is_some() {
            continue;
        }
        if let Some(ref vid) = sc.volume_id {
            if volume_repository::get_by_id(&tx, vid)?.is_none() {
                if let Some(sv) = staged_volumes.iter().find(|v| &v.volume_id == vid) {
                    volume_repository::insert(
                        &tx,
                        &Volume {
                            id: sv.volume_id.clone(),
                            project_id: input.project_id.clone(),
                            title: sv.title.clone(),
                            description: sv.description.clone(),
                            matter: sv.matter,
                            sort_order: sv.sort_order,
                            created_at: now.clone(),
                            updated_at: now.clone(),
                        },
                    )?;
                }
            }
        }
        chapter_repository::insert(
            &tx,
            &Chapter {
                id: sc.chapter_id.clone(),
                project_id: input.project_id.clone(),
                volume_id: sc.volume_id.clone(),
                parent_id: None,
                title: sc.title.clone(),
                content: sc.content.clone(),
                sort_order: chapter_repository::next_sort_order(
                    &tx,
                    sc.volume_id.as_deref(),
                    None,
                )?,
                status: sc.status.clone(),
                role: sc.role,
                word_count: sc.word_count,
                created_at: sc.created_at.clone(),
                updated_at: now.clone(),
            },
        )?;
    }

    // Auto-save merge stage with dual parents.
    let mut state = repo::get_state(&tx, &input.project_id)?.unwrap_or(ManuscriptProjectState {
        project_id: input.project_id.clone(),
        active_branch_id: None,
        based_on_stage_id: None,
    });
    let branch_id = if let Some(ref id) = state.active_branch_id {
        id.clone()
    } else {
        let primary = ensure_primary_branch(&tx, &input.project_id, &now)?;
        state.active_branch_id = Some(primary.id.clone());
        primary.id
    };

    let count = repo::count_stages(&tx, &input.project_id)?;
    if count >= repo::STAGE_LIMIT_PER_PROJECT {
        return Err(AppError::Validation(format!(
            "stage limit reached ({})",
            repo::STAGE_LIMIT_PER_PROJECT
        )));
    }

    let volumes = volume_repository::list_by_project(&tx, &input.project_id)?;
    let chapters = chapter_repository::list_full_by_project(&tx, &input.project_id)?;
    let word_count: i64 = chapters.iter().map(|c| c.word_count).sum();
    let stage_id = Uuid::new_v4().to_string();
    let title = normalize_title(input.title, &now);
    let merge_stage = repo::StageRow {
        id: stage_id.clone(),
        project_id: input.project_id.clone(),
        parent_id: state.based_on_stage_id.clone(),
        merge_parent_id: Some(source.id.clone()),
        branch_id: branch_id.clone(),
        title,
        chapter_count: chapters.len() as i64,
        word_count,
        created_at: now.clone(),
    };
    repo::insert_stage(&tx, &merge_stage)?;
    for volume in &volumes {
        repo::insert_stage_volume(&tx, &stage_id, volume)?;
    }
    for chapter in &chapters {
        repo::insert_stage_chapter(&tx, &stage_id, chapter)?;
    }
    repo::set_branch_head(&tx, &branch_id, Some(&stage_id))?;
    state.based_on_stage_id = Some(stage_id);
    repo::upsert_state(&tx, &state)?;
    tx.commit()?;

    get_tree(connection, &input.project_id)
}

/// Remove inactive non-primary branches that no longer own any stages.
/// Keeps an empty active fork so a fresh branch remains usable until switch/save.
fn prune_empty_fork_branches(
    connection: &Connection,
    project_id: &str,
    state: &ManuscriptProjectState,
) -> Result<(), AppError> {
    let branches = repo::list_branches(connection, project_id)?;
    for branch in &branches {
        if branch.is_primary {
            continue;
        }
        if state.active_branch_id.as_deref() == Some(branch.id.as_str()) {
            continue;
        }
        let owned = repo::count_stages_for_branch(connection, &branch.id)?;
        if owned > 0 {
            continue;
        }
        repo::set_branch_head(connection, &branch.id, None)?;
        repo::delete_branch(connection, &branch.id)?;
    }
    Ok(())
}

fn ensure_primary_branch(
    connection: &Connection,
    project_id: &str,
    now: &str,
) -> Result<ManuscriptBranch, AppError> {
    let existing = repo::list_branches(connection, project_id)?;
    if let Some(primary) = existing.into_iter().find(|b| b.is_primary) {
        return Ok(primary);
    }
    let branch = ManuscriptBranch {
        id: Uuid::new_v4().to_string(),
        project_id: project_id.to_string(),
        name: "Main".to_string(),
        head_stage_id: None,
        is_primary: true,
        created_at: now.to_string(),
    };
    repo::insert_branch(connection, &branch)?;
    Ok(branch)
}

fn normalize_title(title: Option<String>, now: &str) -> String {
    title
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| {
            // Prefer a short local-looking stamp over a full ISO-Z string in the rail.
            let short = now.get(..16).unwrap_or(now).replace('T', " ");
            format!("Stage · {short}")
        })
}

fn tree_stage(
    connection: &Connection,
    stage_id: &str,
) -> Result<ManuscriptStageSummary, AppError> {
    let stage = repo::get_stage(connection, stage_id)?
        .ok_or_else(|| AppError::NotFound(format!("stage not found: {stage_id}")))?;
    let branch = repo::get_branch(connection, &stage.branch_id)?
        .ok_or_else(|| AppError::NotFound(format!("branch not found: {}", stage.branch_id)))?;
    let state = repo::get_state(connection, &stage.project_id)?;
    let child_count = repo::count_children(connection, stage_id)?;
    Ok(ManuscriptStageSummary {
        id: stage.id.clone(),
        project_id: stage.project_id,
        parent_id: stage.parent_id,
        merge_parent_id: stage.merge_parent_id,
        branch_id: stage.branch_id,
        branch_name: branch.name,
        title: stage.title,
        chapter_count: stage.chapter_count,
        word_count: stage.word_count,
        created_at: stage.created_at,
        is_based_on: state
            .as_ref()
            .and_then(|s| s.based_on_stage_id.as_deref())
            == Some(stage_id),
        is_branch_head: branch.head_stage_id.as_deref() == Some(stage_id),
        child_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::models::{
        CreateChapterInput, CreateProjectInput, CreateVolumeInput, ProjectStatus, WritingFormat,
    };
    use crate::services::{chapter_service, volume_service};

    fn setup() -> (Connection, String) {
        let conn = db::open_memory_migrated().expect("db");
        let project = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "Stage Demo".into(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: Some(WritingFormat::WebSerial),
            },
        )
        .unwrap();
        let volume = volume_service::create_volume(
            &conn,
            CreateVolumeInput {
                project_id: project.id.clone(),
                title: "Arc".into(),
                description: None,
            },
        )
        .unwrap();
        chapter_service::create_chapter(
            &conn,
            CreateChapterInput {
                project_id: project.id.clone(),
                volume_id: Some(volume.id),
                parent_id: None,
                title: "One".into(),
                role: None,
            },
        )
        .unwrap();
        (conn, project.id)
    }

    #[test]
    fn save_list_switch_roundtrip() {
        let (conn, project_id) = setup();
        let saved = save_stage(
            &conn,
            SaveManuscriptStageInput {
                project_id: project_id.clone(),
                title: Some("Draft 1".into()),
            },
        )
        .unwrap();
        assert_eq!(saved.title, "Draft 1");
        assert!(saved.is_based_on);

        let tree = get_tree(&conn, &project_id).unwrap();
        assert_eq!(tree.stage_count, 1);
        assert_eq!(tree.branches.len(), 1);

        // Edit working chapter title then switch back.
        let chapters = chapter_service::list_chapters(&conn, &project_id).unwrap();
        chapter_service::update_chapter(
            &conn,
            crate::models::UpdateChapterInput {
                id: chapters[0].id.clone(),
                title: "Changed".into(),
                parent_id: None,
            },
        )
        .unwrap();

        switch_to_stage(
            &conn,
            SwitchManuscriptStageInput {
                project_id: project_id.clone(),
                stage_id: saved.id.clone(),
            },
        )
        .unwrap();
        let restored = chapter_service::list_chapters(&conn, &project_id).unwrap();
        assert_eq!(restored[0].title, "One");
    }

    #[test]
    fn fork_creates_branch() {
        let (conn, project_id) = setup();
        let saved = save_stage(
            &conn,
            SaveManuscriptStageInput {
                project_id: project_id.clone(),
                title: None,
            },
        )
        .unwrap();
        let branch = fork_branch(
            &conn,
            ForkManuscriptBranchInput {
                project_id: project_id.clone(),
                from_stage_id: saved.id,
                name: "Ending A".into(),
                switch_to_branch: true,
            },
        )
        .unwrap();
        assert_eq!(branch.name, "Ending A");
        let tree = get_tree(&conn, &project_id).unwrap();
        assert_eq!(tree.branches.len(), 2);
        assert_eq!(tree.state.active_branch_id.as_deref(), Some(branch.id.as_str()));
    }

    #[test]
    fn delete_prunes_empty_inactive_fork_legend() {
        let (conn, project_id) = setup();
        let saved = save_stage(
            &conn,
            SaveManuscriptStageInput {
                project_id: project_id.clone(),
                title: Some("Keep".into()),
            },
        )
        .unwrap();
        let orphan = fork_branch(
            &conn,
            ForkManuscriptBranchInput {
                project_id: project_id.clone(),
                from_stage_id: saved.id.clone(),
                name: "153".into(),
                switch_to_branch: false,
            },
        )
        .unwrap();
        // Empty inactive fork is GC'd when the tree is loaded.
        let tree = get_tree(&conn, &project_id).unwrap();
        assert_eq!(tree.branches.len(), 1);
        assert!(!tree.branches.iter().any(|b| b.id == orphan.id));
        assert_eq!(repo::list_branches(&conn, &project_id).unwrap().len(), 1);

        let second = save_stage(
            &conn,
            SaveManuscriptStageInput {
                project_id: project_id.clone(),
                title: Some("Gone".into()),
            },
        )
        .unwrap();
        let shell = fork_branch(
            &conn,
            ForkManuscriptBranchInput {
                project_id: project_id.clone(),
                from_stage_id: second.id.clone(),
                name: "13515".into(),
                switch_to_branch: false,
            },
        )
        .unwrap();
        assert!(repo::get_branch(&conn, &shell.id).unwrap().is_some());
        delete_stage(
            &conn,
            DeleteManuscriptStageInput {
                stage_id: second.id,
                recursive: false,
            },
        )
        .unwrap();
        let after = get_tree(&conn, &project_id).unwrap();
        assert_eq!(after.stage_count, 1);
        assert_eq!(after.branches.len(), 1);
        assert_eq!(after.branches[0].name, "Main");
        assert_eq!(repo::list_branches(&conn, &project_id).unwrap().len(), 1);
        assert!(repo::get_branch(&conn, &shell.id).unwrap().is_none());
    }

    #[test]
    fn web_serial_stage_has_no_front_volumes() {
        let (conn, project_id) = setup();
        let saved = save_stage(
            &conn,
            SaveManuscriptStageInput {
                project_id: project_id.clone(),
                title: Some("S".into()),
            },
        )
        .unwrap();
        let volumes = repo::list_stage_volumes(&conn, &saved.id).unwrap();
        assert!(volumes.iter().all(|v| v.matter == crate::models::VolumeMatter::Body));
    }
}
