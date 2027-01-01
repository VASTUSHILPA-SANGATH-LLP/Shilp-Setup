use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use uuid::Uuid;

use crate::template::{
    collect_leaf_relative_paths, collect_relative_paths, count_template_nodes,
    folders_per_subproject, load_template, TemplateNode,
};
use crate::validation::{
    format_folder_words, format_project_folder_name, format_subproject_folder_name, normalize_nfc,
    sanitize_spaces, validate_folder_segment, CreateProjectInput,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PreviewNode {
    pub name: String,
    pub is_placeholder: bool,
    pub children: Vec<PreviewNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PreviewTree {
    pub root: PreviewNode,
    pub total_folders: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FsOpError {
    pub message: String,
    pub path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CreationCounts {
    pub expected: usize,
    pub verified: usize,
}

fn template_to_preview(nodes: &[TemplateNode]) -> Vec<PreviewNode> {
    nodes
        .iter()
        .map(|node| PreviewNode {
            name: node.name.clone(),
            is_placeholder: false,
            children: template_to_preview(&node.children),
        })
        .collect()
}

pub fn build_preview(input: &CreateProjectInput) -> Result<PreviewTree, String> {
    let template = load_template()?;
    Ok(build_preview_with_template(input, &template))
}

pub fn build_preview_with_template(input: &CreateProjectInput, template: &[TemplateNode]) -> PreviewTree {
    let per_sub = folders_per_subproject(template);

    let clean_id = sanitize_spaces(&input.project_id)
        .unwrap_or_else(|_| normalize_nfc(input.project_id.trim()));
    let clean_abv = sanitize_spaces(&input.abv)
        .unwrap_or_else(|_| normalize_nfc(input.abv.trim()))
        .to_uppercase();

    let id_missing = clean_id.is_empty();
    let abv_missing = clean_abv.is_empty();
    let id_part = if id_missing {
        "ID".to_string()
    } else {
        clean_id
    };
    let abv_part = if abv_missing {
        "ABV".to_string()
    } else {
        clean_abv
    };

    let (children, total_folders) = if input.sub_projects.is_empty() {
        (template_to_preview(template), count_template_nodes(template))
    } else {
        let mut sub_nodes = Vec::with_capacity(input.sub_projects.len());
        for sp in &input.sub_projects {
            let clean_sub_id = sanitize_spaces(&sp.sub_id)
                .unwrap_or_else(|_| normalize_nfc(sp.sub_id.trim()));
            let formatted_sub_name = format_folder_words(&sp.name);

            let sub_id_missing = clean_sub_id.is_empty();
            let sub_name_missing = formatted_sub_name.is_empty();

            let sub_id_part = if sub_id_missing {
                "SubID".to_string()
            } else {
                clean_sub_id
            };
            let sub_name_part = if sub_name_missing {
                "Sub_Name".to_string()
            } else {
                formatted_sub_name
            };

            sub_nodes.push(PreviewNode {
                name: format_subproject_folder_name(&sub_id_part, &sub_name_part),
                is_placeholder: sub_id_missing || sub_name_missing,
                children: template_to_preview(template),
            });
        }
        (sub_nodes, input.sub_projects.len() * per_sub)
    };

    PreviewTree {
        root: PreviewNode {
            name: format_project_folder_name(&id_part, &abv_part),
            is_placeholder: id_missing || abv_missing,
            children,
        },
        total_folders,
    }
}

pub fn user_projects_root(root_folder: &Path, user_name: &str) -> PathBuf {
    root_folder.join(normalize_nfc(user_name)).join("projects")
}

pub fn subproject_expected_paths(subproject_dir: &Path, template: &[TemplateNode]) -> Vec<PathBuf> {
    let mut paths = vec![subproject_dir.to_path_buf()];
    for rel in collect_relative_paths(template) {
        paths.push(subproject_dir.join(rel));
    }
    paths
}

pub fn verify_root_writable(projects_root: &Path) -> Result<(), FsOpError> {
    let meta = fs::metadata(projects_root).map_err(|err| FsOpError {
        message: format!("Root folder is unavailable: {err}"),
        path: Some(projects_root.display().to_string()),
    })?;
    if !meta.is_dir() {
        return Err(FsOpError {
            message: "Root location is not a folder.".to_string(),
            path: Some(projects_root.display().to_string()),
        });
    }

    let probe_path = projects_root.join(format!(".shilp_write_probe_{}", Uuid::new_v4()));
    let probe = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe_path);
    match probe {
        Ok(file) => {
            drop(file);
            let _ = fs::remove_file(&probe_path);
            Ok(())
        }
        Err(err) => Err(FsOpError {
            message: format!("Cannot write to the selected location: {err}"),
            path: Some(projects_root.display().to_string()),
        }),
    }
}

pub fn create_and_verify_subprojects(
    projects_root: &Path,
    project_folder_name: &str,
    subproject_folders: &[String],
) -> Result<CreationCounts, FsOpError> {
    let template = load_template().map_err(|msg| FsOpError {
        message: msg,
        path: None,
    })?;
    create_and_verify_subprojects_with_template(
        projects_root,
        project_folder_name,
        subproject_folders,
        &template,
    )
}

pub fn create_and_verify_subprojects_with_template(
    projects_root: &Path,
    project_folder_name: &str,
    subproject_folders: &[String],
    template: &[TemplateNode],
) -> Result<CreationCounts, FsOpError> {

    verify_root_writable(projects_root)?;

    let project_dir = projects_root.join(project_folder_name);
    fs::create_dir_all(&project_dir).map_err(|err| FsOpError {
        message: format!("Couldn't create project folder: {err}"),
        path: Some(project_dir.display().to_string()),
    })?;

    let leaf_rel_paths = collect_leaf_relative_paths(template);
    let mut all_expected: Vec<PathBuf> = if subproject_folders.is_empty() {
        Vec::with_capacity(folders_per_subproject(template))
    } else {
        Vec::with_capacity(subproject_folders.len() * folders_per_subproject(template))
    };

    if subproject_folders.is_empty() {
        for rel in &leaf_rel_paths {
            let full = project_dir.join(rel);
            fs::create_dir_all(&full).map_err(|err| FsOpError {
                message: format!("Couldn't create folder: {err}"),
                path: Some(full.display().to_string()),
            })?;
        }
        for rel in collect_relative_paths(template) {
            all_expected.push(project_dir.join(rel));
        }
    } else {
        for sub_folder in subproject_folders {
            let sub_dir = project_dir.join(sub_folder);
            fs::create_dir_all(&sub_dir).map_err(|err| FsOpError {
                message: format!("Couldn't create sub-project folder: {err}"),
                path: Some(sub_dir.display().to_string()),
            })?;

            for rel in &leaf_rel_paths {
                let full = sub_dir.join(rel);
                fs::create_dir_all(&full).map_err(|err| FsOpError {
                    message: format!("Couldn't create folder: {err}"),
                    path: Some(full.display().to_string()),
                })?;
            }

            all_expected.extend(subproject_expected_paths(&sub_dir, template));
        }
    }

    // Verify project root and every expected sub-project / template folder on disk.
    let project_ok = fs::metadata(&project_dir)
        .map(|m| m.is_dir())
        .unwrap_or(false);
    if !project_ok {
        return Err(FsOpError {
            message: "Project folder could not be verified on disk.".to_string(),
            path: Some(project_dir.display().to_string()),
        });
    }

    let mut verified = 0usize;
    for path in &all_expected {
        let is_dir = fs::metadata(path).map(|m| m.is_dir()).unwrap_or(false);
        if !is_dir {
            return Err(FsOpError {
                message: "Expected folder is missing after creation.".to_string(),
                path: Some(path.display().to_string()),
            });
        }
        verified += 1;
    }

    Ok(CreationCounts {
        expected: all_expected.len(),
        verified,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubprojectDiskCounts {
    pub expected: usize,
    pub existing: usize,
    pub extra: usize,
    pub missing: bool,
}

pub fn list_visible_subdirs(dir: &Path) -> std::io::Result<Vec<String>> {
    let entries = fs::read_dir(dir)?;
    let mut dirs = Vec::new();
    for entry_res in entries {
        let entry = match entry_res {
            Ok(e) => e,
            Err(_) => continue,
        };
        let raw_name = entry.file_name().to_string_lossy().into_owned();
        if raw_name.starts_with('.') {
            continue;
        }
        let is_dir = entry
            .file_type()
            .map(|ft| ft.is_dir() && !ft.is_symlink())
            .unwrap_or(false);
        if is_dir {
            dirs.push(normalize_nfc(&raw_name));
        }
    }
    dirs.sort_by_key(|a| a.to_lowercase());
    Ok(dirs)
}

fn rel_path_key(rel: &Path) -> String {
    rel.components()
        .map(|c| normalize_nfc(&c.as_os_str().to_string_lossy()).to_lowercase())
        .collect::<Vec<_>>()
        .join("/")
}

fn count_extra_dirs(dir: &Path, prefix: &Path, expected_rel: &HashSet<String>) -> usize {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return 0,
    };
    let mut extra = 0usize;
    for entry_res in entries {
        let entry = match entry_res {
            Ok(e) => e,
            Err(_) => continue,
        };
        let raw_name = entry.file_name().to_string_lossy().into_owned();
        if raw_name.starts_with('.') {
            continue;
        }
        let child_path = entry.path();
        let is_dir = entry
            .file_type()
            .map(|ft| ft.is_dir() && !ft.is_symlink())
            .unwrap_or(false);
        if !is_dir {
            continue;
        }
        let rel = prefix.join(&raw_name);
        if !expected_rel.contains(&rel_path_key(&rel)) {
            extra += 1;
        }
        extra += count_extra_dirs(&child_path, &rel, expected_rel);
    }
    extra
}

pub fn check_flat_project_status(
    project_dir: &Path,
    template: &[TemplateNode],
) -> SubprojectDiskCounts {
    let rel_paths = collect_relative_paths(template);
    let expected = rel_paths.len();

    let proj_exists = fs::metadata(project_dir).map(|m| m.is_dir()).unwrap_or(false);
    if !proj_exists {
        return SubprojectDiskCounts {
            expected,
            existing: 0,
            extra: 0,
            missing: true,
        };
    }

    let existing = rel_paths
        .iter()
        .filter(|rel| fs::metadata(project_dir.join(rel)).map(|m| m.is_dir()).unwrap_or(false))
        .count();

    let expected_rel: HashSet<String> = rel_paths
        .into_iter()
        .map(|rel| rel_path_key(&rel))
        .collect();
    let extra = count_extra_dirs(project_dir, Path::new(""), &expected_rel);

    SubprojectDiskCounts {
        expected,
        existing,
        extra,
        missing: false,
    }
}

pub fn check_subproject_status(
    project_dir: &Path,
    subproject_folder_name: &str,
    template: &[TemplateNode],
) -> SubprojectDiskCounts {
    let sub_dir = project_dir.join(subproject_folder_name);
    let expected_paths = subproject_expected_paths(&sub_dir, template);
    let expected = expected_paths.len();

    let sub_exists = fs::metadata(&sub_dir).map(|m| m.is_dir()).unwrap_or(false);
    if !sub_exists {
        return SubprojectDiskCounts {
            expected,
            existing: 0,
            extra: 0,
            missing: true,
        };
    }

    let existing = expected_paths
        .iter()
        .filter(|path| fs::metadata(path).map(|m| m.is_dir()).unwrap_or(false))
        .count();

    let expected_rel: HashSet<String> = collect_relative_paths(template)
        .into_iter()
        .map(|rel| rel_path_key(&rel))
        .collect();
    let extra = count_extra_dirs(&sub_dir, Path::new(""), &expected_rel);

    SubprojectDiskCounts {
        expected,
        existing,
        extra,
        missing: false,
    }
}

fn read_dir_children(dir: &Path, depth_remaining: usize) -> (Vec<PreviewNode>, usize) {
    if depth_remaining == 0 {
        return (Vec::new(), 0);
    }
    let Ok(names) = list_visible_subdirs(dir) else {
        return (Vec::new(), 0);
    };
    let mut nodes = Vec::with_capacity(names.len());
    let mut count = 0usize;
    for name in names {
        let child_dir = dir.join(&name);
        let (children, sub_count) = read_dir_children(&child_dir, depth_remaining - 1);
        count += 1 + sub_count;
        nodes.push(PreviewNode {
            name,
            is_placeholder: false,
            children,
        });
    }
    (nodes, count)
}

pub fn read_project_disk_tree(project_dir: &Path, folder_name: &str) -> Result<PreviewTree, FsOpError> {
    if !fs::metadata(project_dir).map(|m| m.is_dir()).unwrap_or(false) {
        return Err(FsOpError {
            message: "This project folder can't be found on disk.".to_string(),
            path: Some(project_dir.display().to_string()),
        });
    }
    let (children, total_folders) = read_dir_children(project_dir, 20);
    Ok(PreviewTree {
        root: PreviewNode {
            name: folder_name.to_string(),
            is_placeholder: false,
            children,
        },
        total_folders,
    })
}

pub fn rename_dir_safe(old_dir: &Path, new_dir: &Path) -> std::io::Result<()> {
    if old_dir == new_dir {
        return Ok(());
    }
    let case_only = old_dir.parent() == new_dir.parent()
        && old_dir
            .file_name()
            .and_then(|s| s.to_str())
            .zip(new_dir.file_name().and_then(|s| s.to_str()))
            .map(|(a, b)| a.eq_ignore_ascii_case(b) && a != b)
            .unwrap_or(false);

    if case_only {
        if let Some(parent) = old_dir.parent() {
            let tmp = parent.join(format!(".shilp_rename_tmp_{}", Uuid::new_v4()));
            fs::rename(old_dir, &tmp)?;
            if let Err(err) = fs::rename(&tmp, new_dir) {
                let _ = fs::rename(&tmp, old_dir);
                return Err(err);
            }
            return Ok(());
        }
    }
    fs::rename(old_dir, new_dir)
}

pub fn move_to_trash_or_delete(path: &Path) -> std::io::Result<()> {
    if !path.exists() {
        return Ok(());
    }
    #[cfg(not(test))]
    {
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            let escaped = path.to_string_lossy().replace('\'', "''");
            let script = format!(
                "Add-Type -AssemblyName Microsoft.VisualBasic; [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteDirectory('{escaped}', 'OnlyErrorDialogs', 'SendToRecycleBin')"
            );
            let status = std::process::Command::new("powershell")
                .args(["-NoProfile", "-NonInteractive", "-Command", &script])
                .creation_flags(CREATE_NO_WINDOW)
                .status();
            if let Ok(s) = status {
                if s.success() && !path.exists() {
                    return Ok(());
                }
            }
        }
        #[cfg(target_os = "macos")]
        {
            let escaped = path
                .to_string_lossy()
                .replace('\\', "\\\\")
                .replace('"', "\\\"");
            let script = format!(
                "tell application \"Finder\" to delete (POSIX file \"{escaped}\" as alias)"
            );
            let status = std::process::Command::new("osascript")
                .args(["-e", &script])
                .status();
            if let Ok(s) = status {
                if s.success() && !path.exists() {
                    return Ok(());
                }
            }
        }
    }
    fs::remove_dir_all(path)
}

fn validate_single_folder_segment(name: &str) -> Result<String, FsOpError> {
    validate_folder_segment(name).map_err(|message| FsOpError {
        message,
        path: None,
    })
}

fn safe_join_inside_project(project_dir: &Path, rel_path: &str) -> Result<PathBuf, FsOpError> {
    let mut cur = project_dir.to_path_buf();
    for part in rel_path.split(['/', '\\']).filter(|s| !s.is_empty()) {
        if part == "." || part == ".." || part.contains(':') {
            return Err(FsOpError {
                message: "Invalid folder path.".to_string(),
                path: None,
            });
        }
        cur.push(part);
    }
    Ok(cur)
}

pub fn rename_tree_folder_on_disk(
    project_dir: &Path,
    rel_path: &str,
    new_name: &str,
) -> Result<(), FsOpError> {
    let clean = validate_single_folder_segment(new_name)?;
    let target = safe_join_inside_project(project_dir, rel_path)?;
    if target == project_dir {
        return Err(FsOpError {
            message: "Use Project Edit to rename the project root folder.".to_string(),
            path: None,
        });
    }
    if !target.is_dir() {
        return Err(FsOpError {
            message: "Folder not found on disk.".to_string(),
            path: Some(target.display().to_string()),
        });
    }
    let parent = target.parent().ok_or_else(|| FsOpError {
        message: "Invalid folder parent.".to_string(),
        path: None,
    })?;
    let dest = parent.join(&clean);
    if target != dest {
        let same_ci = target
            .file_name()
            .and_then(|s| s.to_str())
            .map(|s| s.eq_ignore_ascii_case(&clean))
            .unwrap_or(false);
        if !same_ci && dest.exists() {
            return Err(FsOpError {
                message: format!("A folder named '{clean}' already exists here."),
                path: Some(dest.display().to_string()),
            });
        }
        rename_dir_safe(&target, &dest).map_err(|err| FsOpError {
            message: format!("Couldn't rename folder: {err}"),
            path: Some(target.display().to_string()),
        })?;
    }
    Ok(())
}

pub fn create_tree_folder_on_disk(
    project_dir: &Path,
    parent_rel_path: &str,
    folder_name: &str,
) -> Result<(), FsOpError> {
    let clean = validate_single_folder_segment(folder_name)?;
    let parent = safe_join_inside_project(project_dir, parent_rel_path)?;
    if !parent.is_dir() {
        return Err(FsOpError {
            message: "Parent folder not found on disk.".to_string(),
            path: Some(parent.display().to_string()),
        });
    }
    let dest = parent.join(&clean);
    if dest.exists() {
        return Err(FsOpError {
            message: format!("A folder named '{clean}' already exists here."),
            path: Some(dest.display().to_string()),
        });
    }
    fs::create_dir_all(&dest).map_err(|err| FsOpError {
        message: format!("Couldn't create folder: {err}"),
        path: Some(dest.display().to_string()),
    })
}

pub fn delete_tree_folder_on_disk(project_dir: &Path, rel_path: &str) -> Result<(), FsOpError> {
    let target = safe_join_inside_project(project_dir, rel_path)?;
    if target == project_dir {
        return Err(FsOpError {
            message: "Use Delete project to delete the entire project.".to_string(),
            path: None,
        });
    }
    if target.is_dir() {
        fs::remove_dir_all(&target).map_err(|err| FsOpError {
            message: format!("Couldn't delete folder: {err}"),
            path: Some(target.display().to_string()),
        })?;
    }
    Ok(())
}
