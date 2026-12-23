use std::path::PathBuf;
use std::time::Duration;
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

use crate::fs_ops::{build_preview_with_template, PreviewTree};
use crate::storage::{
    add_subproject_in_dir, create_missing_folders_in_dir, create_project_in_dir,
    delete_project_in_dir, delete_subproject_in_dir, get_state_from_dir, project_status_in_dir,
    project_tree_in_dir, recreate_project_folders_in_dir, recreate_projects_root_in_dir,
    recreate_subproject_folders_in_dir, rename_project_in_dir, rename_subproject_in_dir,
    save_profile_to_dir, AddSubprojectResult, AppState, CommandError, CreateProjectResult, Profile,
    ProjectRecord, ProjectStatus,
};
use crate::template::{
    load_template_for_data_dir, reset_custom_template, save_custom_template, TemplateNode,
};
use crate::validation::CreateProjectInput;
use crate::watcher::{suppress_watcher_for, sync_watcher_from_profile};

const SELF_MUTATION_SUPPRESS: Duration = Duration::from_millis(800);

fn resolve_data_dir(app: &AppHandle) -> Result<PathBuf, CommandError> {
    app.path()
        .app_data_dir()
        .map_err(|err| CommandError::plain(format!("Couldn't resolve app data directory: {err}")))
}

async fn run_blocking<T, F>(work: F) -> Result<T, CommandError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, CommandError> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|err| CommandError::plain(format!("Background task failed: {err}")))?
}

#[tauri::command]
pub async fn get_state(app: AppHandle) -> Result<AppState, CommandError> {
    let data_dir = resolve_data_dir(&app)?;
    let app_for_watch = app.clone();
    let state = run_blocking(move || get_state_from_dir(&data_dir)).await?;
    sync_watcher_from_profile(&app_for_watch);
    Ok(state)
}

#[tauri::command]
pub async fn save_profile(
    app: AppHandle,
    user_name: String,
    root_folder: String,
    direct_root: Option<bool>,
    create_folder: Option<bool>,
) -> Result<Profile, CommandError> {
    let data_dir = resolve_data_dir(&app)?;
    let app_for_watch = app.clone();
    suppress_watcher_for(SELF_MUTATION_SUPPRESS);
    let profile = run_blocking(move || {
        save_profile_to_dir(&data_dir, &user_name, &root_folder, direct_root, create_folder)
    })
    .await?;
    sync_watcher_from_profile(&app_for_watch);
    Ok(profile)
}

#[tauri::command]
pub async fn recreate_projects_root(app: AppHandle) -> Result<AppState, CommandError> {
    let data_dir = resolve_data_dir(&app)?;
    let app_for_watch = app.clone();
    suppress_watcher_for(SELF_MUTATION_SUPPRESS);
    let state = run_blocking(move || recreate_projects_root_in_dir(&data_dir)).await?;
    sync_watcher_from_profile(&app_for_watch);
    Ok(state)
}

#[tauri::command]
pub async fn build_preview(
    app: AppHandle,
    input: CreateProjectInput,
) -> Result<PreviewTree, CommandError> {
    let data_dir = resolve_data_dir(&app)?;
    run_blocking(move || {
        let template = load_template_for_data_dir(&data_dir).map_err(CommandError::plain)?;
        Ok(build_preview_with_template(&input, &template))
    })
    .await
}

#[tauri::command]
pub async fn create_project(
    app: AppHandle,
    input: CreateProjectInput,
) -> Result<CreateProjectResult, CommandError> {
    let data_dir = resolve_data_dir(&app)?;
    suppress_watcher_for(SELF_MUTATION_SUPPRESS);
    run_blocking(move || create_project_in_dir(&data_dir, input)).await
}

#[tauri::command]
pub async fn add_subproject(
    app: AppHandle,
    project_uuid: String,
    sub_id: String,
    name: String,
) -> Result<AddSubprojectResult, CommandError> {
    let data_dir = resolve_data_dir(&app)?;
    suppress_watcher_for(SELF_MUTATION_SUPPRESS);
    run_blocking(move || add_subproject_in_dir(&data_dir, &project_uuid, &sub_id, &name)).await
}

#[tauri::command]
pub async fn project_status(
    app: AppHandle,
    project_uuid: String,
) -> Result<ProjectStatus, CommandError> {
    let data_dir = resolve_data_dir(&app)?;
    run_blocking(move || project_status_in_dir(&data_dir, &project_uuid)).await
}

#[tauri::command]
pub async fn get_project_tree(
    app: AppHandle,
    project_uuid: String,
) -> Result<PreviewTree, CommandError> {
    let data_dir = resolve_data_dir(&app)?;
    run_blocking(move || project_tree_in_dir(&data_dir, &project_uuid)).await
}

#[tauri::command]
pub async fn rename_project(
    app: AppHandle,
    project_uuid: String,
    name: String,
    project_id: Option<String>,
    abv: Option<String>,
) -> Result<ProjectRecord, CommandError> {
    let data_dir = resolve_data_dir(&app)?;
    suppress_watcher_for(SELF_MUTATION_SUPPRESS);
    run_blocking(move || {
        rename_project_in_dir(
            &data_dir,
            &project_uuid,
            &name,
            project_id.as_deref(),
            abv.as_deref(),
        )
    })
    .await
}

#[tauri::command]
pub async fn rename_subproject(
    app: AppHandle,
    project_uuid: String,
    sub_folder_name: String,
    name: String,
    sub_id: Option<String>,
) -> Result<ProjectRecord, CommandError> {
    let data_dir = resolve_data_dir(&app)?;
    suppress_watcher_for(SELF_MUTATION_SUPPRESS);
    run_blocking(move || {
        rename_subproject_in_dir(
            &data_dir,
            &project_uuid,
            &sub_folder_name,
            &name,
            sub_id.as_deref(),
        )
    })
    .await
}

#[tauri::command]
pub async fn create_missing_folders(
    app: AppHandle,
    project_uuid: String,
) -> Result<ProjectStatus, CommandError> {
    let data_dir = resolve_data_dir(&app)?;
    suppress_watcher_for(SELF_MUTATION_SUPPRESS);
    run_blocking(move || create_missing_folders_in_dir(&data_dir, &project_uuid)).await
}

#[tauri::command]
pub async fn delete_project(
    app: AppHandle,
    project_uuid: String,
) -> Result<Vec<ProjectRecord>, CommandError> {
    let data_dir = resolve_data_dir(&app)?;
    suppress_watcher_for(SELF_MUTATION_SUPPRESS);
    run_blocking(move || delete_project_in_dir(&data_dir, &project_uuid)).await
}

#[tauri::command]
pub async fn delete_subproject(
    app: AppHandle,
    project_uuid: String,
    sub_folder_name: String,
) -> Result<ProjectRecord, CommandError> {
    let data_dir = resolve_data_dir(&app)?;
    suppress_watcher_for(SELF_MUTATION_SUPPRESS);
    run_blocking(move || delete_subproject_in_dir(&data_dir, &project_uuid, &sub_folder_name)).await
}

#[tauri::command]
pub async fn recreate_project_folders(
    app: AppHandle,
    project_uuid: String,
) -> Result<ProjectRecord, CommandError> {
    let data_dir = resolve_data_dir(&app)?;
    suppress_watcher_for(SELF_MUTATION_SUPPRESS);
    run_blocking(move || recreate_project_folders_in_dir(&data_dir, &project_uuid)).await
}

#[tauri::command]
pub async fn recreate_subproject_folders(
    app: AppHandle,
    project_uuid: String,
    sub_folder_name: String,
) -> Result<ProjectRecord, CommandError> {
    let data_dir = resolve_data_dir(&app)?;
    suppress_watcher_for(SELF_MUTATION_SUPPRESS);
    run_blocking(move || {
        recreate_subproject_folders_in_dir(&data_dir, &project_uuid, &sub_folder_name)
    })
    .await
}

#[tauri::command]
pub async fn get_template_nodes(app: AppHandle) -> Result<Vec<TemplateNode>, CommandError> {
    let data_dir = resolve_data_dir(&app)?;
    run_blocking(move || load_template_for_data_dir(&data_dir).map_err(CommandError::plain)).await
}

#[tauri::command]
pub async fn save_custom_template_cmd(
    app: AppHandle,
    nodes: Vec<TemplateNode>,
) -> Result<Vec<TemplateNode>, CommandError> {
    let data_dir = resolve_data_dir(&app)?;
    run_blocking(move || save_custom_template(&data_dir, nodes).map_err(CommandError::plain)).await
}

#[tauri::command]
pub async fn reset_custom_template_cmd(app: AppHandle) -> Result<Vec<TemplateNode>, CommandError> {
    let data_dir = resolve_data_dir(&app)?;
    run_blocking(move || reset_custom_template(&data_dir).map_err(CommandError::plain)).await
}

#[tauri::command]
pub async fn reveal_in_finder(app: AppHandle, path: String) -> Result<(), CommandError> {
    run_blocking(move || {
        app.opener()
            .reveal_item_in_dir(&path)
            .map_err(|err| CommandError::with_path(format!("Couldn't open folder: {err}"), Some(path)))
    })
    .await
}
