use chrono::Utc;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use uuid::Uuid;

use crate::fs_ops::{
    check_flat_project_status, check_subproject_status, create_and_verify_subprojects_with_template,
    create_tree_folder_on_disk, delete_tree_folder_on_disk, list_visible_subdirs,
    move_to_trash_or_delete, read_project_disk_tree, rename_dir_safe, rename_tree_folder_on_disk,
    user_projects_root, verify_root_writable, CreationCounts, FsOpError, PreviewTree,
};
use crate::template::load_template_for_data_dir;
use crate::validation::{
    format_project_folder_name, format_subproject_folder_name, normalize_nfc,
    parse_project_folder_name, parse_subproject_folder_name, validate_abv, validate_id,
    validate_project_input, validate_project_name, validate_single_subproject,
    validate_subproject_name, validate_user_name, CreateProjectInput, FieldError,
};

pub const REGISTRY_VERSION: u32 = 1;

static REGISTRY_LOCK: Mutex<()> = Mutex::new(());

fn default_origin() -> String {
    "app".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub user_name: String,
    pub root_folder: String,
    pub created_at: String,
    #[serde(default)]
    pub direct_root: bool,
}

pub fn profile_projects_root(profile: &Profile) -> PathBuf {
    if profile.direct_root {
        PathBuf::from(&profile.root_folder)
    } else {
        user_projects_root(Path::new(&profile.root_folder), &profile.user_name)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SubProjectRecord {
    pub sub_id: String,
    pub name: String,
    pub folder_name: String,
    pub created_at: String,
    #[serde(default = "default_origin")]
    pub origin: String,
    #[serde(default)]
    pub last_seen_at: Option<String>,
    #[serde(default)]
    pub missing: bool,
    #[serde(default)]
    pub naming_warning: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectRecord {
    pub uuid: String,
    pub project_id: String,
    pub name: String,
    pub abv: String,
    pub folder_name: String,
    pub created_at: String,
    #[serde(default = "default_origin")]
    pub origin: String,
    #[serde(default)]
    pub last_seen_at: Option<String>,
    #[serde(default)]
    pub missing: bool,
    #[serde(default)]
    pub naming_warning: Option<String>,
    pub sub_projects: Vec<SubProjectRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Registry {
    pub version: u32,
    pub projects: Vec<ProjectRecord>,
}

impl Default for Registry {
    fn default() -> Self {
        Self {
            version: REGISTRY_VERSION,
            projects: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CommandError {
    pub message: String,
    pub path: Option<String>,
    pub field_errors: Vec<FieldError>,
}

impl CommandError {
    pub fn plain(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            path: None,
            field_errors: Vec::new(),
        }
    }

    pub fn with_path(message: impl Into<String>, path: Option<String>) -> Self {
        Self {
            message: message.into(),
            path,
            field_errors: Vec::new(),
        }
    }

    pub fn validation(message: impl Into<String>, field_errors: Vec<FieldError>) -> Self {
        Self {
            message: message.into(),
            path: None,
            field_errors,
        }
    }
}

impl From<FsOpError> for CommandError {
    fn from(err: FsOpError) -> Self {
        Self::with_path(err.message, err.path)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppState {
    pub profile: Option<Profile>,
    pub projects: Vec<ProjectRecord>,
    pub projects_root: Option<String>,
    pub root_unavailable: bool,
    pub sync_warning: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectResult {
    pub project: ProjectRecord,
    pub counts: CreationCounts,
    pub project_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AddSubprojectResult {
    pub project: ProjectRecord,
    pub added: SubProjectRecord,
    pub counts: CreationCounts,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SubProjectStatus {
    pub sub_id: String,
    pub name: String,
    pub folder_name: String,
    pub expected: usize,
    pub existing: usize,
    pub extra: usize,
    pub missing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectStatus {
    pub project_uuid: String,
    pub project_path: String,
    pub project_missing: bool,
    pub total_expected: usize,
    pub total_existing: usize,
    pub total_extra: usize,
    pub extra_folders: Vec<String>,
    pub sub_projects: Vec<SubProjectStatus>,
}

pub fn profile_path(data_dir: &Path) -> PathBuf {
    data_dir.join("profile.json")
}

pub fn registry_path(data_dir: &Path) -> PathBuf {
    data_dir.join("registry.json")
}

fn bak_path(path: &Path) -> PathBuf {
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "data.json".to_string());
    path.with_file_name(format!("{file_name}.bak"))
}

fn write_atomic_bytes(target: &Path, bytes: &[u8]) -> Result<(), CommandError> {
    let parent = target.parent().ok_or_else(|| {
        CommandError::with_path(
            "Invalid storage path.",
            Some(target.display().to_string()),
        )
    })?;
    fs::create_dir_all(parent).map_err(|err| {
        CommandError::with_path(
            format!("Couldn't prepare app data folder: {err}"),
            Some(parent.display().to_string()),
        )
    })?;

    let file_name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "data.json".to_string());
    let temp_path = parent.join(format!(".{file_name}.tmp.{}", Uuid::new_v4()));

    let write_res = (|| -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = fs::remove_file(&temp_path);
        return Err(CommandError::with_path(
            format!("Couldn't write data file: {err}"),
            Some(target.display().to_string()),
        ));
    }

    let mut last_err = None;
    for attempt in 0..4 {
        match fs::rename(&temp_path, target) {
            Ok(()) => {
                last_err = None;
                break;
            }
            Err(err) => {
                last_err = Some(err);
                if attempt < 3 {
                    std::thread::sleep(std::time::Duration::from_millis(40));
                }
            }
        }
    }
    if let Some(err) = last_err {
        let _ = fs::remove_file(&temp_path);
        return Err(CommandError::with_path(
            format!("Couldn't finalize data file: {err}"),
            Some(target.display().to_string()),
        ));
    }

    Ok(())
}

fn write_json_atomic<T: Serialize + DeserializeOwned>(
    target: &Path,
    value: &T,
    keep_backup: bool,
) -> Result<(), CommandError> {
    let json = serde_json::to_vec_pretty(value)
        .map_err(|err| CommandError::plain(format!("Couldn't serialize data: {err}")))?;

    if keep_backup && target.exists() {
        // Only refresh .bak if the existing target parses cleanly as T.
        if let Ok(existing_bytes) = fs::read(target) {
            if serde_json::from_slice::<T>(&existing_bytes).is_ok() {
                let backup = bak_path(target);
                write_atomic_bytes(&backup, &existing_bytes)?;
            }
        }
    }

    write_atomic_bytes(target, &json)
}

fn read_json_with_bak<T: DeserializeOwned>(
    target: &Path,
    label: &str,
) -> Result<Option<T>, CommandError> {
    let backup = bak_path(target);
    let primary_exists = target.exists();
    let backup_exists = backup.exists();

    if !primary_exists && !backup_exists {
        return Ok(None);
    }

    let mut primary_err: Option<String> = None;
    if primary_exists {
        match fs::read(target) {
            Ok(bytes) => match serde_json::from_slice::<T>(&bytes) {
                Ok(parsed) => return Ok(Some(parsed)),
                Err(err) => primary_err = Some(err.to_string()),
            },
            Err(err) => primary_err = Some(err.to_string()),
        }
    }

    if backup_exists {
        if let Ok(bytes) = fs::read(&backup) {
            if let Ok(parsed) = serde_json::from_slice::<T>(&bytes) {
                return Ok(Some(parsed));
            }
        }
        return Err(CommandError::with_path(
            format!(
                "Both {label} and its backup are unreadable or corrupt. Existing files were not overwritten."
            ),
            Some(target.display().to_string()),
        ));
    }

    Err(CommandError::with_path(
        format!(
            "{label} is corrupt ({}) and no backup was found. Existing files were not overwritten.",
            primary_err.unwrap_or_else(|| "unknown error".to_string())
        ),
        Some(target.display().to_string()),
    ))
}

pub fn load_profile(data_dir: &Path) -> Result<Option<Profile>, CommandError> {
    read_json_with_bak(&profile_path(data_dir), "profile.json")
}

pub fn load_registry(data_dir: &Path) -> Result<Registry, CommandError> {
    match read_json_with_bak::<Registry>(&registry_path(data_dir), "registry.json")? {
        Some(reg) => Ok(reg),
        None => Ok(Registry::default()),
    }
}

pub fn save_registry(data_dir: &Path, registry: &Registry) -> Result<(), CommandError> {
    write_json_atomic(&registry_path(data_dir), registry, true)
}

pub fn save_profile_to_dir(
    data_dir: &Path,
    user_name: &str,
    root_folder: &str,
    direct_root: Option<bool>,
    create_folder: Option<bool>,
) -> Result<Profile, CommandError> {
    let is_direct = direct_root.unwrap_or(true);
    let should_create = create_folder.unwrap_or(false);

    let trimmed_root = root_folder.trim();
    if trimmed_root.is_empty() {
        let msg = "Choose a named folder.".to_string();
        return Err(CommandError::validation(
            &msg,
            vec![FieldError {
                field: "rootFolder".to_string(),
                message: msg.clone(),
            }],
        ));
    }

    let root_path = Path::new(trimmed_root);
    let prev_root = load_profile(data_dir)
        .ok()
        .flatten()
        .map(|p| profile_projects_root(&p));

    let (clean_name, projects_dir) = if is_direct {
        if should_create {
            if root_path.exists() {
                return Err(CommandError::with_path(
                    "That folder already exists. Choose Select Folder instead.",
                    Some(root_path.display().to_string()),
                ));
            }
            fs::create_dir_all(root_path).map_err(|err| {
                CommandError::with_path(
                    format!("Couldn't create named folder: {err}"),
                    Some(root_path.display().to_string()),
                )
            })?;
        }
        verify_root_writable(root_path)?;
        let derived_name = if user_name.trim().is_empty() {
            root_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("Studio")
                .to_string()
        } else {
            validate_user_name(user_name).map_err(|msg| {
                CommandError::validation(
                    &msg,
                    vec![FieldError {
                        field: "userName".to_string(),
                        message: msg.clone(),
                    }],
                )
            })?
        };
        (derived_name, root_path.to_path_buf())
    } else {
        let clean_name = validate_user_name(user_name).map_err(|msg| {
            CommandError::validation(
                &msg,
                vec![FieldError {
                    field: "userName".to_string(),
                    message: msg.clone(),
                }],
            )
        })?;
        verify_root_writable(root_path)?;
        let projects_dir = user_projects_root(root_path, &clean_name);
        fs::create_dir_all(&projects_dir).map_err(|err| {
            CommandError::with_path(
                format!("Couldn't create projects folder: {err}"),
                Some(projects_dir.display().to_string()),
            )
        })?;
        verify_root_writable(&projects_dir)?;
        (clean_name, projects_dir)
    };

    let switched_workspace = prev_root
        .as_ref()
        .map(|old| old != &projects_dir)
        .unwrap_or(false);

    let profile = Profile {
        user_name: clean_name,
        root_folder: root_path.display().to_string(),
        created_at: Utc::now().to_rfc3339(),
        direct_root: is_direct,
    };

    write_json_atomic(&profile_path(data_dir), &profile, true)?;
    if switched_workspace {
        save_registry(data_dir, &Registry::default())?;
    }
    Ok(profile)
}

pub fn recreate_projects_root_in_dir(data_dir: &Path) -> Result<AppState, CommandError> {
    let profile = load_profile(data_dir)?
        .ok_or_else(|| CommandError::plain("Finish initial setup first."))?;
    let root = profile_projects_root(&profile);
    fs::create_dir_all(&root).map_err(|err| {
        CommandError::with_path(
            format!("Couldn't create named folder: {err}"),
            Some(root.display().to_string()),
        )
    })?;
    sync_projects_in_dir(data_dir)
}

fn sync_subprojects_for_project(
    project_dir: &Path,
    sub_projects: &mut Vec<SubProjectRecord>,
    template_top_level: &HashSet<String>,
    now: &str,
) -> bool {
    let disk_sub_dirs = match list_visible_subdirs(project_dir) {
        Ok(dirs) => dirs,
        Err(_) => return false,
    };

    // Flat project (no sub-projects): template folders sit directly in project_dir.
    if sub_projects.is_empty()
        && disk_sub_dirs
            .iter()
            .any(|d| template_top_level.contains(&normalize_nfc(d).to_lowercase()))
    {
        return false;
    }

    let mut changed = false;
    let mut matched_disk_subs: HashSet<String> = HashSet::new();
    let mut went_missing_indices: Vec<usize> = Vec::new();

    for (idx, sp) in sub_projects.iter_mut().enumerate() {
        let sp_lower = normalize_nfc(&sp.folder_name).to_lowercase();
        if let Some(actual_dir) = disk_sub_dirs
            .iter()
            .find(|d| normalize_nfc(d).to_lowercase() == sp_lower)
        {
            matched_disk_subs.insert(normalize_nfc(actual_dir).to_lowercase());
            if sp.folder_name != *actual_dir {
                sp.folder_name = actual_dir.clone();
                changed = true;
            }
            let expected_warn = if parse_subproject_folder_name(actual_dir).is_some() {
                None
            } else {
                Some("Folder doesn't follow SubID_Name format".to_string())
            };
            if sp.naming_warning != expected_warn {
                sp.naming_warning = expected_warn;
                changed = true;
            }
            if sp.missing {
                sp.missing = false;
                sp.last_seen_at = Some(now.to_string());
                changed = true;
            } else if sp.last_seen_at.is_none() {
                sp.last_seen_at = Some(now.to_string());
                changed = true;
            }
        } else if !sp.missing {
            went_missing_indices.push(idx);
        }
    }

    let mut unregistered_valid: Vec<(String, String, String, Option<String>)> = Vec::new();
    for dir_name in &disk_sub_dirs {
        let key = normalize_nfc(dir_name).to_lowercase();
        if matched_disk_subs.contains(&key) || template_top_level.contains(&key) {
            continue;
        }
        if let Some((sub_id, display_name)) = parse_subproject_folder_name(dir_name) {
            unregistered_valid.push((dir_name.clone(), sub_id, display_name, None));
        } else {
            unregistered_valid.push((
                dir_name.clone(),
                String::new(),
                dir_name.clone(),
                Some("Folder doesn't follow SubID_Name format".to_string()),
            ));
        }
    }

    let mut consumed_unreg: HashSet<usize> = HashSet::new();
    if went_missing_indices.len() == 1 && !sub_projects[went_missing_indices[0]].sub_id.is_empty() {
        let m_idx = went_missing_indices[0];
        let target_id_lower = normalize_nfc(&sub_projects[m_idx].sub_id).to_lowercase();
        let matching_unreg: Vec<usize> = unregistered_valid
            .iter()
            .enumerate()
            .filter(|(_, (_, uid, _, _))| !uid.is_empty() && normalize_nfc(uid).to_lowercase() == target_id_lower)
            .map(|(i, _)| i)
            .collect();
        if matching_unreg.len() == 1 {
            let u_idx = matching_unreg[0];
            let (new_folder, _, new_display_name, warn) = &unregistered_valid[u_idx];
            sub_projects[m_idx].folder_name = new_folder.clone();
            sub_projects[m_idx].name = new_display_name.clone();
            sub_projects[m_idx].missing = false;
            sub_projects[m_idx].naming_warning = warn.clone();
            sub_projects[m_idx].last_seen_at = Some(now.to_string());
            consumed_unreg.insert(u_idx);
            went_missing_indices.clear();
            changed = true;
        }
    }

    for m_idx in went_missing_indices {
        if !sub_projects[m_idx].missing {
            sub_projects[m_idx].missing = true;
            changed = true;
        }
    }

    for (u_idx, (folder_name, sub_id, display_name, naming_warning)) in
        unregistered_valid.into_iter().enumerate()
    {
        if consumed_unreg.contains(&u_idx) {
            continue;
        }
        sub_projects.push(SubProjectRecord {
            sub_id,
            name: display_name,
            folder_name,
            created_at: now.to_string(),
            origin: "disk".to_string(),
            last_seen_at: Some(now.to_string()),
            missing: false,
            naming_warning,
        });
        changed = true;
    }

    changed
}

pub fn sync_projects_in_dir(data_dir: &Path) -> Result<AppState, CommandError> {
    let _guard = REGISTRY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let profile = load_profile(data_dir)?;
    let mut registry = load_registry(data_dir)?;

    let Some(ref prof) = profile else {
        return Ok(AppState {
            profile: None,
            projects: registry.projects,
            projects_root: None,
            root_unavailable: false,
            sync_warning: None,
        });
    };

    let projects_root = profile_projects_root(prof);
    let projects_root_str = projects_root.display().to_string();

    let disk_proj_dirs = match list_visible_subdirs(&projects_root) {
        Ok(dirs) => dirs,
        Err(err) => {
            return Ok(AppState {
                profile,
                projects: registry.projects,
                projects_root: Some(projects_root_str),
                root_unavailable: true,
                sync_warning: Some(format!(
                    "Projects folder is currently unavailable ({err}). Existing project list was kept unchanged."
                )),
            });
        }
    };

    let now = Utc::now().to_rfc3339();
    let mut changed = false;
    let mut matched_disk_folders: HashSet<String> = HashSet::new();
    let mut went_missing_indices: Vec<usize> = Vec::new();

    for (idx, proj) in registry.projects.iter_mut().enumerate() {
        let proj_lower = normalize_nfc(&proj.folder_name).to_lowercase();
        if let Some(actual_dir) = disk_proj_dirs
            .iter()
            .find(|d| normalize_nfc(d).to_lowercase() == proj_lower)
        {
            matched_disk_folders.insert(normalize_nfc(actual_dir).to_lowercase());
            if proj.folder_name != *actual_dir {
                proj.folder_name = actual_dir.clone();
                changed = true;
            }
            let expected_warn = if parse_project_folder_name(actual_dir).is_some() {
                None
            } else {
                Some("Folder doesn't follow ID_ABV format".to_string())
            };
            if proj.naming_warning != expected_warn {
                proj.naming_warning = expected_warn;
                changed = true;
            }
            if proj.missing {
                proj.missing = false;
                proj.last_seen_at = Some(now.clone());
                changed = true;
            } else if proj.last_seen_at.is_none() {
                proj.last_seen_at = Some(now.clone());
                changed = true;
            }
        } else if !proj.missing {
            went_missing_indices.push(idx);
        }
    }

    let mut unregistered_valid: Vec<(String, String, String, Option<String>)> = Vec::new();
    for dir_name in &disk_proj_dirs {
        let key = normalize_nfc(dir_name).to_lowercase();
        if matched_disk_folders.contains(&key) {
            continue;
        }
        if let Some((project_id, abv)) = parse_project_folder_name(dir_name) {
            unregistered_valid.push((dir_name.clone(), project_id, abv, None));
        } else {
            unregistered_valid.push((
                dir_name.clone(),
                String::new(),
                String::new(),
                Some("Folder doesn't follow ID_ABV format".to_string()),
            ));
        }
    }

    let mut consumed_unreg: HashSet<usize> = HashSet::new();
    if went_missing_indices.len() == 1 && !registry.projects[went_missing_indices[0]].project_id.is_empty() {
        let m_idx = went_missing_indices[0];
        let target_id_lower = normalize_nfc(&registry.projects[m_idx].project_id).to_lowercase();
        let matching_unreg: Vec<usize> = unregistered_valid
            .iter()
            .enumerate()
            .filter(|(_, (_, uid, _, _))| !uid.is_empty() && normalize_nfc(uid).to_lowercase() == target_id_lower)
            .map(|(i, _)| i)
            .collect();
        if matching_unreg.len() == 1 {
            let u_idx = matching_unreg[0];
            let (new_folder, _, new_abv, warn) = &unregistered_valid[u_idx];
            let old_folder = registry.projects[m_idx].folder_name.clone();
            registry.projects[m_idx].folder_name = new_folder.clone();
            if registry.projects[m_idx].origin == "disk" && registry.projects[m_idx].name == old_folder {
                registry.projects[m_idx].name = new_folder.clone();
            }
            registry.projects[m_idx].abv = new_abv.clone();
            registry.projects[m_idx].missing = false;
            registry.projects[m_idx].naming_warning = warn.clone();
            registry.projects[m_idx].last_seen_at = Some(now.clone());
            consumed_unreg.insert(u_idx);
            went_missing_indices.clear();
            changed = true;
        }
    }

    for m_idx in went_missing_indices {
        if !registry.projects[m_idx].missing {
            registry.projects[m_idx].missing = true;
            changed = true;
        }
    }

    for (u_idx, (folder_name, project_id, abv, naming_warning)) in
        unregistered_valid.into_iter().enumerate()
    {
        if consumed_unreg.contains(&u_idx) {
            continue;
        }
        registry.projects.push(ProjectRecord {
            uuid: Uuid::new_v4().to_string(),
            project_id,
            name: folder_name.clone(),
            abv,
            folder_name,
            created_at: now.clone(),
            origin: "disk".to_string(),
            last_seen_at: Some(now.clone()),
            missing: false,
            naming_warning,
            sub_projects: Vec::new(),
        });
        changed = true;
    }

    let template_top_level: HashSet<String> = load_template_for_data_dir(data_dir)
        .unwrap_or_default()
        .into_iter()
        .map(|node| normalize_nfc(&node.name).to_lowercase())
        .collect();

    for proj in &mut registry.projects {
        if !proj.missing {
            let project_dir = projects_root.join(&proj.folder_name);
            if sync_subprojects_for_project(
                &project_dir,
                &mut proj.sub_projects,
                &template_top_level,
                &now,
            ) {
                changed = true;
            }
        }
    }

    if changed {
        save_registry(data_dir, &registry)?;
    }

    Ok(AppState {
        profile,
        projects: registry.projects,
        projects_root: Some(projects_root_str),
        root_unavailable: false,
        sync_warning: None,
    })
}

pub fn get_state_from_dir(data_dir: &Path) -> Result<AppState, CommandError> {
    sync_projects_in_dir(data_dir)
}

pub fn create_project_in_dir(
    data_dir: &Path,
    input: CreateProjectInput,
) -> Result<CreateProjectResult, CommandError> {
    let _guard = REGISTRY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let profile = load_profile(data_dir)?.ok_or_else(|| {
        CommandError::plain("Finish initial setup before creating a project.")
    })?;
    let mut registry = load_registry(data_dir)?;

    let existing_folders: Vec<String> = registry
        .projects
        .iter()
        .map(|p| p.folder_name.clone())
        .collect();

    let normalized = validate_project_input(&input, &existing_folders).map_err(|errs| {
        let first_msg = errs
            .first()
            .map(|e| e.message.clone())
            .unwrap_or_else(|| "Fix the highlighted fields.".to_string());
        CommandError::validation(first_msg, errs)
    })?;

    let projects_root = profile_projects_root(&profile);
    if !projects_root.exists() {
        fs::create_dir_all(&projects_root).map_err(|err| {
            CommandError::with_path(
                format!("Couldn't create projects root folder: {err}"),
                Some(projects_root.display().to_string()),
            )
        })?;
    }

    let project_disk_dir = projects_root.join(&normalized.folder_name);
    if project_disk_dir.exists() {
        let msg = "That project folder already exists on disk.".to_string();
        return Err(CommandError::validation(
            &msg,
            vec![FieldError {
                field: "projectId".to_string(),
                message: msg.clone(),
            }],
        ));
    }

    let template = load_template_for_data_dir(data_dir).map_err(CommandError::plain)?;
    let sub_folders: Vec<String> = normalized
        .sub_projects
        .iter()
        .map(|sp| sp.folder_name.clone())
        .collect();

    let counts = match create_and_verify_subprojects_with_template(
        &projects_root,
        &normalized.folder_name,
        &sub_folders,
        &template,
    ) {
        Ok(c) => c,
        Err(err) => {
            let _ = fs::remove_dir_all(&project_disk_dir);
            return Err(err.into());
        }
    };

    let now = Utc::now().to_rfc3339();
    let project = ProjectRecord {
        uuid: Uuid::new_v4().to_string(),
        project_id: normalized.project_id,
        name: normalized.name,
        abv: normalized.abv,
        folder_name: normalized.folder_name,
        created_at: now.clone(),
        origin: "app".to_string(),
        last_seen_at: Some(now.clone()),
        missing: false,
        naming_warning: None,
        sub_projects: normalized
            .sub_projects
            .into_iter()
            .map(|sp| SubProjectRecord {
                sub_id: sp.sub_id,
                name: sp.display_name,
                folder_name: sp.folder_name,
                created_at: now.clone(),
                origin: "app".to_string(),
                last_seen_at: Some(now.clone()),
                missing: false,
                naming_warning: None,
            })
            .collect(),
    };

    let project_path = projects_root
        .join(&project.folder_name)
        .display()
        .to_string();

    registry.projects.push(project.clone());
    if let Err(err) = save_registry(data_dir, &registry) {
        let _ = fs::remove_dir_all(&project_disk_dir);
        return Err(err);
    }

    Ok(CreateProjectResult {
        project,
        counts,
        project_path,
    })
}

pub fn add_subproject_in_dir(
    data_dir: &Path,
    project_uuid: &str,
    sub_id: &str,
    name: &str,
) -> Result<AddSubprojectResult, CommandError> {
    let _guard = REGISTRY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let profile = load_profile(data_dir)?.ok_or_else(|| {
        CommandError::plain("Finish initial setup before adding a sub-project.")
    })?;
    let mut registry = load_registry(data_dir)?;

    let idx = registry
        .projects
        .iter()
        .position(|p| p.uuid == project_uuid)
        .ok_or_else(|| CommandError::plain("Project not found in registry."))?;

    let existing_sub_ids: Vec<String> = registry.projects[idx]
        .sub_projects
        .iter()
        .map(|s| s.sub_id.clone())
        .collect();
    let existing_sub_folders: Vec<String> = registry.projects[idx]
        .sub_projects
        .iter()
        .map(|s| s.folder_name.clone())
        .collect();

    let normalized = validate_single_subproject(
        sub_id,
        name,
        &existing_sub_ids,
        &existing_sub_folders,
    )
    .map_err(|errs| {
        let first_msg = errs
            .first()
            .map(|e| e.message.clone())
            .unwrap_or_else(|| "Fix the highlighted fields.".to_string());
        CommandError::validation(first_msg, errs)
    })?;

    let projects_root = profile_projects_root(&profile);
    let template = load_template_for_data_dir(data_dir).map_err(CommandError::plain)?;
    let project_folder_name = registry.projects[idx].folder_name.clone();
    let target_sub_dir = projects_root
        .join(&project_folder_name)
        .join(&normalized.folder_name);
    if target_sub_dir.exists() {
        let msg = "That sub-project folder already exists on disk.".to_string();
        return Err(CommandError::validation(
            &msg,
            vec![FieldError {
                field: "name".to_string(),
                message: msg.clone(),
            }],
        ));
    }
    let counts = create_and_verify_subprojects_with_template(
        &projects_root,
        &project_folder_name,
        std::slice::from_ref(&normalized.folder_name),
        &template,
    )?;

    let now = Utc::now().to_rfc3339();
    let added = SubProjectRecord {
        sub_id: normalized.sub_id,
        name: normalized.display_name,
        folder_name: normalized.folder_name,
        created_at: now.clone(),
        origin: "app".to_string(),
        last_seen_at: Some(now.clone()),
        missing: false,
        naming_warning: None,
    };

    registry.projects[idx].missing = false;
    registry.projects[idx].last_seen_at = Some(now);
    registry.projects[idx].sub_projects.push(added.clone());
    let updated_project = registry.projects[idx].clone();
    save_registry(data_dir, &registry)?;

    Ok(AddSubprojectResult {
        project: updated_project,
        added,
        counts,
    })
}

pub fn rename_project_in_dir(
    data_dir: &Path,
    project_uuid: &str,
    new_name: &str,
    new_project_id: Option<&str>,
    new_abv: Option<&str>,
) -> Result<ProjectRecord, CommandError> {
    let _guard = REGISTRY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let clean_name = validate_project_name(new_name).map_err(|msg| {
        CommandError::validation(
            &msg,
            vec![FieldError {
                field: "name".to_string(),
                message: msg.clone(),
            }],
        )
    })?;

    let clean_id_opt = match new_project_id {
        Some(raw_id) => Some(
            validate_id(raw_id, "Enter a project ID.").map_err(|msg| {
                CommandError::validation(
                    &msg.clone(),
                    vec![FieldError {
                        field: "projectId".to_string(),
                        message: msg,
                    }],
                )
            })?,
        ),
        None => None,
    };

    let clean_abv_opt = match new_abv {
        Some(raw_abv) => Some(
            validate_abv(raw_abv).map_err(|msg| {
                CommandError::validation(
                    &msg.clone(),
                    vec![FieldError {
                        field: "abv".to_string(),
                        message: msg,
                    }],
                )
            })?,
        ),
        None => None,
    };

    let profile = load_profile(data_dir)?
        .ok_or_else(|| CommandError::plain("Profile is not configured yet."))?;
    let root = profile_projects_root(&profile);
    let mut registry = load_registry(data_dir)?;
    let idx = registry
        .projects
        .iter()
        .position(|p| p.uuid == project_uuid)
        .ok_or_else(|| CommandError::plain("Project not found in registry."))?;

    let folder_fields_edited = clean_id_opt.is_some() || clean_abv_opt.is_some();
    let target_id = clean_id_opt.unwrap_or_else(|| registry.projects[idx].project_id.clone());
    let target_abv = clean_abv_opt.unwrap_or_else(|| registry.projects[idx].abv.clone());
    let old_folder = registry.projects[idx].folder_name.clone();

    // Only compute and rename folder on disk when ID or Abbreviation was edited
    // AND both parts are non-empty (so loose folders aren't renamed to `_`, `2041_`, or `_MRH`).
    let new_folder = if folder_fields_edited && !target_id.is_empty() && !target_abv.is_empty() {
        format_project_folder_name(&target_id, &target_abv)
    } else {
        old_folder.clone()
    };

    if old_folder != new_folder {
        let new_lower = normalize_nfc(&new_folder).to_lowercase();
        let old_lower = normalize_nfc(&old_folder).to_lowercase();
        if new_lower != old_lower {
            let dup_reg = registry
                .projects
                .iter()
                .enumerate()
                .any(|(i, p)| i != idx && normalize_nfc(&p.folder_name).to_lowercase() == new_lower);
            let new_dir = root.join(&new_folder);
            if dup_reg || new_dir.exists() {
                let msg = format!("A project folder named '{new_folder}' already exists.");
                let field = if new_abv.is_some() && new_project_id.is_none() {
                    "abv"
                } else {
                    "projectId"
                };
                return Err(CommandError::validation(
                    &msg.clone(),
                    vec![FieldError {
                        field: field.to_string(),
                        message: msg,
                    }],
                ));
            }
        }

        let old_dir = root.join(&old_folder);
        let new_dir = root.join(&new_folder);
        if old_dir.is_dir() {
            rename_dir_safe(&old_dir, &new_dir).map_err(|err| {
                CommandError::with_path(
                    format!("Couldn't rename project folder: {err}"),
                    Some(old_dir.to_string_lossy().to_string()),
                )
            })?;
        }
    }

    registry.projects[idx].project_id = target_id;
    registry.projects[idx].abv = target_abv;
    registry.projects[idx].naming_warning = if parse_project_folder_name(&new_folder).is_some() {
        None
    } else {
        Some("Folder doesn't follow ID_ABV format".to_string())
    };
    registry.projects[idx].folder_name = new_folder;
    registry.projects[idx].name = clean_name;
    let updated = registry.projects[idx].clone();
    save_registry(data_dir, &registry)?;
    Ok(updated)
}

pub fn change_project_id_in_dir(
    data_dir: &Path,
    project_uuid: &str,
    new_project_id: &str,
) -> Result<ProjectRecord, CommandError> {
    let _guard = REGISTRY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let clean_id = validate_id(new_project_id, "Enter a project ID.").map_err(|msg| {
        CommandError::validation(
            &msg.clone(),
            vec![FieldError {
                field: "projectId".to_string(),
                message: msg,
            }],
        )
    })?;

    let profile = load_profile(data_dir)?
        .ok_or_else(|| CommandError::plain("Profile is not configured yet."))?;
    let root = profile_projects_root(&profile);
    let mut registry = load_registry(data_dir)?;

    let idx = registry
        .projects
        .iter()
        .position(|p| p.uuid == project_uuid)
        .ok_or_else(|| CommandError::plain("Project not found in registry."))?;

    let old_folder = registry.projects[idx].folder_name.clone();
    let abv = registry.projects[idx].abv.clone();
    let new_folder = format_project_folder_name(&clean_id, &abv);

    if old_folder != new_folder {
        let new_lower = normalize_nfc(&new_folder).to_lowercase();
        let old_lower = normalize_nfc(&old_folder).to_lowercase();

        if new_lower != old_lower {
            let dup_reg = registry
                .projects
                .iter()
                .enumerate()
                .any(|(i, p)| i != idx && normalize_nfc(&p.folder_name).to_lowercase() == new_lower);
            let new_dir = root.join(&new_folder);
            if dup_reg || new_dir.exists() {
                let msg = format!("A project folder named '{new_folder}' already exists.");
                return Err(CommandError::validation(
                    &msg.clone(),
                    vec![FieldError {
                        field: "projectId".to_string(),
                        message: msg,
                    }],
                ));
            }
        }

        let old_dir = root.join(&old_folder);
        let new_dir = root.join(&new_folder);
        if old_dir.is_dir() {
            rename_dir_safe(&old_dir, &new_dir).map_err(|err| {
                CommandError::with_path(
                    format!("Couldn't rename project folder: {err}"),
                    Some(old_dir.to_string_lossy().to_string()),
                )
            })?;
        }
    }

    registry.projects[idx].project_id = clean_id;
    registry.projects[idx].folder_name = new_folder.clone();
    if registry.projects[idx].origin == "disk" && registry.projects[idx].name == old_folder {
        registry.projects[idx].name = new_folder;
    }

    let updated = registry.projects[idx].clone();
    save_registry(data_dir, &registry)?;
    Ok(updated)
}

pub fn rename_subproject_in_dir(
    data_dir: &Path,
    project_uuid: &str,
    sub_folder_name: &str,
    new_name: &str,
    new_sub_id: Option<&str>,
) -> Result<ProjectRecord, CommandError> {
    let _guard = REGISTRY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (display_name, folder_part) = validate_subproject_name(new_name).map_err(|msg| {
        CommandError::validation(
            &msg,
            vec![FieldError {
                field: "name".to_string(),
                message: msg.clone(),
            }],
        )
    })?;

    let clean_sub_id_opt = match new_sub_id {
        Some(raw_id) => Some(
            validate_id(raw_id, "Enter a sub-project ID.").map_err(|msg| {
                CommandError::validation(
                    &msg.clone(),
                    vec![FieldError {
                        field: "subId".to_string(),
                        message: msg,
                    }],
                )
            })?,
        ),
        None => None,
    };

    let profile = load_profile(data_dir)?
        .ok_or_else(|| CommandError::plain("Profile is not configured yet."))?;
    let root = profile_projects_root(&profile);
    let mut registry = load_registry(data_dir)?;
    let p_idx = registry
        .projects
        .iter()
        .position(|p| p.uuid == project_uuid)
        .ok_or_else(|| CommandError::plain("Project not found in registry."))?;

    let target_lower = normalize_nfc(sub_folder_name).to_lowercase();
    let sp_idx = registry.projects[p_idx]
        .sub_projects
        .iter()
        .position(|sp| normalize_nfc(&sp.folder_name).to_lowercase() == target_lower)
        .ok_or_else(|| CommandError::plain("Sub-project not found in registry."))?;

    let old_folder = registry.projects[p_idx].sub_projects[sp_idx].folder_name.clone();
    let sub_id = clean_sub_id_opt
        .unwrap_or_else(|| registry.projects[p_idx].sub_projects[sp_idx].sub_id.clone());
    let new_folder = if sub_id.is_empty() {
        folder_part.clone()
    } else {
        format_subproject_folder_name(&sub_id, &folder_part)
    };

    if !sub_id.is_empty() {
        let sub_id_lower = normalize_nfc(&sub_id).to_lowercase();
        let dup_id = registry.projects[p_idx]
            .sub_projects
            .iter()
            .enumerate()
            .any(|(i, sp)| {
                i != sp_idx
                    && !sp.sub_id.is_empty()
                    && normalize_nfc(&sp.sub_id).to_lowercase() == sub_id_lower
            });
        if dup_id {
            let msg = format!("Sub-project ID '{sub_id}' is already used in this project.");
            return Err(CommandError::validation(
                &msg.clone(),
                vec![FieldError {
                    field: "subId".to_string(),
                    message: msg,
                }],
            ));
        }
    }

    if old_folder != new_folder {
        let project_dir = root.join(&registry.projects[p_idx].folder_name);
        let old_dir = project_dir.join(&old_folder);
        let new_dir = project_dir.join(&new_folder);

        let old_lower = normalize_nfc(&old_folder).to_lowercase();
        let new_lower = normalize_nfc(&new_folder).to_lowercase();
        if old_lower != new_lower && new_dir.exists() {
            let msg = format!("A folder named '{new_folder}' already exists.");
            return Err(CommandError::validation(
                &msg.clone(),
                vec![FieldError {
                    field: "name".to_string(),
                    message: msg,
                }],
            ));
        }

        if old_dir.is_dir() {
            rename_dir_safe(&old_dir, &new_dir).map_err(|err| {
                CommandError::with_path(
                    format!("Couldn't rename sub-project folder: {err}"),
                    Some(old_dir.to_string_lossy().to_string()),
                )
            })?;
        }
    }

    registry.projects[p_idx].sub_projects[sp_idx].sub_id = sub_id;
    registry.projects[p_idx].sub_projects[sp_idx].name = display_name;
    registry.projects[p_idx].sub_projects[sp_idx].naming_warning =
        if parse_subproject_folder_name(&new_folder).is_some() {
            None
        } else {
            Some("Folder doesn't follow SubID_Name format".to_string())
        };
    registry.projects[p_idx].sub_projects[sp_idx].folder_name = new_folder;
    let updated = registry.projects[p_idx].clone();
    save_registry(data_dir, &registry)?;
    Ok(updated)
}

fn build_project_status(
    data_dir: &Path,
    project: &ProjectRecord,
    projects_root: &Path,
) -> Result<ProjectStatus, CommandError> {
    let template = load_template_for_data_dir(data_dir).map_err(CommandError::plain)?;
    let project_dir = projects_root.join(&project.folder_name);
    let project_exists = fs::metadata(&project_dir).map(|m| m.is_dir()).unwrap_or(false);

    let mut total_expected = 0usize;
    let mut total_existing = 0usize;
    let mut total_extra = 0usize;
    let mut sub_statuses = Vec::with_capacity(project.sub_projects.len());

    let mut extra_folders = Vec::new();
    if project.sub_projects.is_empty() {
        let counts = check_flat_project_status(&project_dir, &template);
        total_expected = counts.expected;
        total_existing = counts.existing;
        total_extra = counts.extra;
    } else {
        for sp in &project.sub_projects {
            let counts = check_subproject_status(&project_dir, &sp.folder_name, &template);
            total_expected += counts.expected;
            total_existing += counts.existing;
            total_extra += counts.extra;
            sub_statuses.push(SubProjectStatus {
                sub_id: sp.sub_id.clone(),
                name: sp.name.clone(),
                folder_name: sp.folder_name.clone(),
                expected: counts.expected,
                existing: counts.existing,
                extra: counts.extra,
                missing: !project_exists || sp.missing || counts.missing,
            });
        }

        if project_exists {
            if let Ok(disk_dirs) = list_visible_subdirs(&project_dir) {
                let registered_subs: HashSet<String> = project
                    .sub_projects
                    .iter()
                    .map(|sp| normalize_nfc(&sp.folder_name).to_lowercase())
                    .collect();
                for dir_name in disk_dirs {
                    let key = normalize_nfc(&dir_name).to_lowercase();
                    if !registered_subs.contains(&key) {
                        extra_folders.push(dir_name);
                    }
                }
            }
        }
        total_extra += extra_folders.len();
    }

    Ok(ProjectStatus {
        project_uuid: project.uuid.clone(),
        project_path: project_dir.display().to_string(),
        project_missing: project.missing || !project_exists,
        total_expected,
        total_existing,
        total_extra,
        extra_folders,
        sub_projects: sub_statuses,
    })
}

pub fn create_missing_folders_in_dir(
    data_dir: &Path,
    project_uuid: &str,
) -> Result<ProjectStatus, CommandError> {
    let _guard = REGISTRY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let profile = load_profile(data_dir)?.ok_or_else(|| {
        CommandError::plain("Finish initial setup before creating missing folders.")
    })?;
    let mut registry = load_registry(data_dir)?;
    let idx = registry
        .projects
        .iter()
        .position(|p| p.uuid == project_uuid)
        .ok_or_else(|| CommandError::plain("Project not found in registry."))?;

    let projects_root = profile_projects_root(&profile);
    let project_dir = projects_root.join(&registry.projects[idx].folder_name);
    if !fs::metadata(&project_dir).map(|m| m.is_dir()).unwrap_or(false) {
        return Err(CommandError::with_path(
            "This project folder can't be found on disk.",
            Some(project_dir.display().to_string()),
        ));
    }

    let existing_subs: Vec<String> = registry.projects[idx]
        .sub_projects
        .iter()
        .filter(|sp| {
            !sp.missing
                && fs::metadata(project_dir.join(&sp.folder_name))
                    .map(|m| m.is_dir())
                    .unwrap_or(false)
        })
        .map(|sp| sp.folder_name.clone())
        .collect();

    if !registry.projects[idx].sub_projects.is_empty() && existing_subs.is_empty() {
        return Err(CommandError::with_path(
            "No existing sub-project folders found to repair.",
            Some(project_dir.display().to_string()),
        ));
    }

    let template = load_template_for_data_dir(data_dir).map_err(CommandError::plain)?;
    let project_folder_name = registry.projects[idx].folder_name.clone();
    create_and_verify_subprojects_with_template(&projects_root, &project_folder_name, &existing_subs, &template)?;

    let now = Utc::now().to_rfc3339();
    registry.projects[idx].last_seen_at = Some(now.clone());
    for sp in &mut registry.projects[idx].sub_projects {
        if existing_subs.iter().any(|f| f == &sp.folder_name) {
            sp.last_seen_at = Some(now.clone());
        }
    }
    let project_snapshot = registry.projects[idx].clone();
    save_registry(data_dir, &registry)?;

    build_project_status(data_dir, &project_snapshot, &projects_root)
}

pub fn project_status_in_dir(
    data_dir: &Path,
    project_uuid: &str,
) -> Result<ProjectStatus, CommandError> {
    let profile = load_profile(data_dir)?.ok_or_else(|| {
        CommandError::plain("Finish initial setup before checking project status.")
    })?;
    let registry = load_registry(data_dir)?;
    let project = registry
        .projects
        .iter()
        .find(|p| p.uuid == project_uuid)
        .ok_or_else(|| CommandError::plain("Project not found in registry."))?;

    let projects_root = profile_projects_root(&profile);
    build_project_status(data_dir, project, &projects_root)
}

pub fn project_tree_in_dir(
    data_dir: &Path,
    project_uuid: &str,
) -> Result<PreviewTree, CommandError> {
    let profile = load_profile(data_dir)?.ok_or_else(|| {
        CommandError::plain("Finish initial setup before viewing folder tree.")
    })?;
    let registry = load_registry(data_dir)?;
    let project = registry
        .projects
        .iter()
        .find(|p| p.uuid == project_uuid)
        .ok_or_else(|| CommandError::plain("Project not found in registry."))?;

    let projects_root = profile_projects_root(&profile);
    let project_dir = projects_root.join(&project.folder_name);
    read_project_disk_tree(&project_dir, &project.folder_name).map_err(CommandError::from)
}

pub fn remove_project_in_dir(
    data_dir: &Path,
    project_uuid: &str,
) -> Result<Vec<ProjectRecord>, CommandError> {
    let _guard = REGISTRY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut registry = load_registry(data_dir)?;
    let orig_len = registry.projects.len();
    registry.projects.retain(|p| p.uuid != project_uuid);
    if registry.projects.len() == orig_len {
        return Err(CommandError::plain("Project not found in registry."));
    }
    save_registry(data_dir, &registry)?;
    Ok(registry.projects)
}

pub fn delete_project_in_dir(
    data_dir: &Path,
    project_uuid: &str,
) -> Result<Vec<ProjectRecord>, CommandError> {
    let _guard = REGISTRY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let profile = load_profile(data_dir)?
        .ok_or_else(|| CommandError::plain("Profile is not configured yet."))?;
    let root = profile_projects_root(&profile);
    let mut registry = load_registry(data_dir)?;
    let idx = registry
        .projects
        .iter()
        .position(|p| p.uuid == project_uuid)
        .ok_or_else(|| CommandError::plain("Project not found in registry."))?;

    let folder_name = registry.projects[idx].folder_name.clone();
    if folder_name.contains('/') || folder_name.contains('\\') || folder_name == ".." {
        return Err(CommandError::plain("Invalid project folder name."));
    }

    let proj_dir = root.join(&folder_name);
    if proj_dir.is_dir() {
        move_to_trash_or_delete(&proj_dir).map_err(|err| {
            CommandError::with_path(
                format!("Couldn't move project folder to Trash: {err}"),
                Some(proj_dir.to_string_lossy().to_string()),
            )
        })?;
    }

    registry.projects.remove(idx);
    save_registry(data_dir, &registry)?;
    Ok(registry.projects)
}

pub fn delete_subproject_in_dir(
    data_dir: &Path,
    project_uuid: &str,
    sub_folder_name: &str,
) -> Result<ProjectRecord, CommandError> {
    let _guard = REGISTRY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let profile = load_profile(data_dir)?
        .ok_or_else(|| CommandError::plain("Profile is not configured yet."))?;
    let root = profile_projects_root(&profile);
    let mut registry = load_registry(data_dir)?;

    let p_idx = registry
        .projects
        .iter()
        .position(|p| p.uuid == project_uuid)
        .ok_or_else(|| CommandError::plain("Project not found in registry."))?;

    let target_lower = normalize_nfc(sub_folder_name).to_lowercase();
    let sp_idx = registry.projects[p_idx]
        .sub_projects
        .iter()
        .position(|sp| normalize_nfc(&sp.folder_name).to_lowercase() == target_lower)
        .ok_or_else(|| CommandError::plain("Sub-project not found in registry."))?;

    let actual_sub_folder = registry.projects[p_idx].sub_projects[sp_idx].folder_name.clone();
    if actual_sub_folder.contains('/')
        || actual_sub_folder.contains('\\')
        || actual_sub_folder == ".."
    {
        return Err(CommandError::plain("Invalid sub-project folder name."));
    }

    let sub_dir = root
        .join(&registry.projects[p_idx].folder_name)
        .join(&actual_sub_folder);
    if sub_dir.is_dir() {
        move_to_trash_or_delete(&sub_dir).map_err(|err| {
            CommandError::with_path(
                format!("Couldn't move sub-project folder to Trash: {err}"),
                Some(sub_dir.to_string_lossy().to_string()),
            )
        })?;
    }

    registry.projects[p_idx].sub_projects.remove(sp_idx);
    let updated = registry.projects[p_idx].clone();
    save_registry(data_dir, &registry)?;
    Ok(updated)
}

pub fn recreate_project_folders_in_dir(
    data_dir: &Path,
    project_uuid: &str,
) -> Result<ProjectRecord, CommandError> {
    let _guard = REGISTRY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let profile = load_profile(data_dir)?
        .ok_or_else(|| CommandError::plain("Finish initial setup first."))?;
    let root = profile_projects_root(&profile);
    let template = load_template_for_data_dir(data_dir).map_err(CommandError::plain)?;
    let mut registry = load_registry(data_dir)?;

    let idx = registry
        .projects
        .iter()
        .position(|p| p.uuid == project_uuid)
        .ok_or_else(|| CommandError::plain("Project not found in registry."))?;

    let project_folder = registry.projects[idx].folder_name.clone();
    let sub_folders: Vec<String> = registry.projects[idx]
        .sub_projects
        .iter()
        .map(|s| s.folder_name.clone())
        .collect();

    create_and_verify_subprojects_with_template(&root, &project_folder, &sub_folders, &template)?;

    let now = Utc::now().to_rfc3339();
    registry.projects[idx].missing = false;
    registry.projects[idx].last_seen_at = Some(now.clone());
    for sp in &mut registry.projects[idx].sub_projects {
        sp.missing = false;
        sp.last_seen_at = Some(now.clone());
    }
    let updated = registry.projects[idx].clone();
    save_registry(data_dir, &registry)?;
    Ok(updated)
}

pub fn recreate_subproject_folders_in_dir(
    data_dir: &Path,
    project_uuid: &str,
    sub_folder_name: &str,
) -> Result<ProjectRecord, CommandError> {
    let _guard = REGISTRY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let profile = load_profile(data_dir)?
        .ok_or_else(|| CommandError::plain("Finish initial setup first."))?;
    let root = profile_projects_root(&profile);
    let template = load_template_for_data_dir(data_dir).map_err(CommandError::plain)?;
    let mut registry = load_registry(data_dir)?;

    let p_idx = registry
        .projects
        .iter()
        .position(|p| p.uuid == project_uuid)
        .ok_or_else(|| CommandError::plain("Project not found in registry."))?;

    let target_lower = normalize_nfc(sub_folder_name).to_lowercase();
    let sp_idx = registry.projects[p_idx]
        .sub_projects
        .iter()
        .position(|sp| normalize_nfc(&sp.folder_name).to_lowercase() == target_lower)
        .ok_or_else(|| CommandError::plain("Sub-project not found in registry."))?;

    let project_folder = registry.projects[p_idx].folder_name.clone();
    let sub_folder = registry.projects[p_idx].sub_projects[sp_idx].folder_name.clone();
    create_and_verify_subprojects_with_template(
        &root,
        &project_folder,
        std::slice::from_ref(&sub_folder),
        &template,
    )?;

    let now = Utc::now().to_rfc3339();
    registry.projects[p_idx].missing = false;
    registry.projects[p_idx].last_seen_at = Some(now.clone());
    registry.projects[p_idx].sub_projects[sp_idx].missing = false;
    registry.projects[p_idx].sub_projects[sp_idx].last_seen_at = Some(now);
    let updated = registry.projects[p_idx].clone();
    save_registry(data_dir, &registry)?;
    Ok(updated)
}

pub fn rename_tree_folder_in_dir(
    data_dir: &Path,
    project_uuid: &str,
    rel_path: &str,
    new_name: &str,
) -> Result<PreviewTree, CommandError> {
    let _guard = REGISTRY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let profile = load_profile(data_dir)?
        .ok_or_else(|| CommandError::plain("Finish initial setup first."))?;
    let root = profile_projects_root(&profile);
    let registry = load_registry(data_dir)?;
    let project = registry
        .projects
        .iter()
        .find(|p| p.uuid == project_uuid)
        .ok_or_else(|| CommandError::plain("Project not found in registry."))?;
    let project_dir = root.join(&project.folder_name);
    rename_tree_folder_on_disk(&project_dir, rel_path, new_name)?;
    read_project_disk_tree(&project_dir, &project.folder_name).map_err(CommandError::from)
}

pub fn create_tree_folder_in_dir(
    data_dir: &Path,
    project_uuid: &str,
    parent_rel_path: &str,
    folder_name: &str,
) -> Result<PreviewTree, CommandError> {
    let _guard = REGISTRY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let profile = load_profile(data_dir)?
        .ok_or_else(|| CommandError::plain("Finish initial setup first."))?;
    let root = profile_projects_root(&profile);
    let registry = load_registry(data_dir)?;
    let project = registry
        .projects
        .iter()
        .find(|p| p.uuid == project_uuid)
        .ok_or_else(|| CommandError::plain("Project not found in registry."))?;
    let project_dir = root.join(&project.folder_name);
    create_tree_folder_on_disk(&project_dir, parent_rel_path, folder_name)?;
    read_project_disk_tree(&project_dir, &project.folder_name).map_err(CommandError::from)
}

pub fn delete_tree_folder_in_dir(
    data_dir: &Path,
    project_uuid: &str,
    rel_path: &str,
) -> Result<PreviewTree, CommandError> {
    let _guard = REGISTRY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let profile = load_profile(data_dir)?
        .ok_or_else(|| CommandError::plain("Finish initial setup first."))?;
    let root = profile_projects_root(&profile);
    let registry = load_registry(data_dir)?;
    let project = registry
        .projects
        .iter()
        .find(|p| p.uuid == project_uuid)
        .ok_or_else(|| CommandError::plain("Project not found in registry."))?;
    let project_dir = root.join(&project.folder_name);
    delete_tree_folder_on_disk(&project_dir, rel_path)?;
    read_project_disk_tree(&project_dir, &project.folder_name).map_err(CommandError::from)
}
