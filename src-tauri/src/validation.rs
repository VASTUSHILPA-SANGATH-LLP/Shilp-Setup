use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use unicode_normalization::UnicodeNormalization;

const DISALLOWED_FOLDER_CHARS: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
const WINDOWS_RESERVED_NAMES: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

fn is_windows_reserved_name(s: &str) -> bool {
    let base = s.split('.').next().unwrap_or(s).trim().to_ascii_uppercase();
    WINDOWS_RESERVED_NAMES.contains(&base.as_str())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FieldError {
    pub field: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubProjectInput {
    pub sub_id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectInput {
    pub project_id: String,
    pub name: String,
    pub abv: String,
    pub sub_projects: Vec<SubProjectInput>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedSubProject {
    pub sub_id: String,
    pub display_name: String,
    pub folder_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedProject {
    pub project_id: String,
    pub name: String,
    pub abv: String,
    pub folder_name: String,
    pub sub_projects: Vec<NormalizedSubProject>,
}

pub fn normalize_nfc(input: &str) -> String {
    input.nfc().collect()
}

pub fn sanitize_spaces(raw: &str) -> Result<String, String> {
    let nfc = normalize_nfc(raw);
    if nfc.chars().any(|c| c.is_control()) {
        return Err("Contains invalid characters.".to_string());
    }
    let collapsed = nfc
        .trim()
        .split(' ')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    Ok(collapsed)
}

fn check_disallowed_folder_chars(s: &str) -> Result<(), String> {
    if s == "." || s == ".." || s.starts_with('.') || s.ends_with('.') {
        return Err("Cannot start or end with a dot.".to_string());
    }
    if s.chars().any(|c| DISALLOWED_FOLDER_CHARS.contains(&c)) {
        return Err("Cannot contain / \\ : * ? \" < > |.".to_string());
    }
    if is_windows_reserved_name(s) {
        return Err("That name is reserved by Windows.".to_string());
    }
    Ok(())
}

pub fn validate_folder_segment(raw: &str) -> Result<String, String> {
    let clean = sanitize_spaces(raw)?;
    if clean.is_empty() {
        return Err("Folder name cannot be empty.".to_string());
    }
    if clean.chars().count() > 80 {
        return Err("Use 80 characters or fewer.".to_string());
    }
    check_disallowed_folder_chars(&clean)?;
    Ok(clean)
}

pub fn capitalize_word(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => {
            let mut out = first.to_uppercase().collect::<String>();
            out.push_str(chars.as_str());
            out
        }
    }
}

pub fn format_folder_words(raw: &str) -> String {
    let nfc = normalize_nfc(raw);
    nfc.trim()
        .split(|c| c == ' ' || c == '_')
        .filter(|part| !part.is_empty())
        .map(capitalize_word)
        .collect::<Vec<_>>()
        .join("_")
}

pub fn format_display_words(raw: &str) -> String {
    let nfc = normalize_nfc(raw);
    nfc.trim()
        .split(|c| c == ' ' || c == '_')
        .filter(|part| !part.is_empty())
        .map(capitalize_word)
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn validate_user_name(raw: &str) -> Result<String, String> {
    let clean = sanitize_spaces(raw)?;
    if clean.is_empty() {
        return Err("Enter your name.".to_string());
    }
    if clean.chars().count() > 40 {
        return Err("Use 40 characters or fewer.".to_string());
    }
    check_disallowed_folder_chars(&clean)?;
    Ok(clean)
}

pub fn validate_project_name(raw: &str) -> Result<String, String> {
    let clean = sanitize_spaces(raw)?;
    if clean.is_empty() {
        return Err("Enter a project name.".to_string());
    }
    if clean.chars().count() > 80 {
        return Err("Use 80 characters or fewer.".to_string());
    }
    Ok(format_display_words(&clean))
}

pub fn validate_abv(raw: &str) -> Result<String, String> {
    let clean = sanitize_spaces(raw)?;
    if clean.is_empty() {
        return Err("Enter an abbreviation.".to_string());
    }
    let upper = clean.to_uppercase();
    if upper.starts_with('.') || upper.ends_with('.') {
        return Err("Cannot start or end with a dot.".to_string());
    }
    if !upper
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return Err("Use letters, digits, -, _, or . only.".to_string());
    }
    let len = upper.chars().count();
    if !(2..=8).contains(&len) {
        return Err("Use 2 to 8 characters.".to_string());
    }
    if is_windows_reserved_name(&upper) {
        return Err("That abbreviation is reserved by Windows.".to_string());
    }
    Ok(upper)
}

pub fn validate_id(raw: &str, empty_msg: &str) -> Result<String, String> {
    let clean = sanitize_spaces(raw)?;
    if clean.is_empty() {
        return Err(empty_msg.to_string());
    }
    if !clean.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err("Use letters, digits, and hyphens only.".to_string());
    }
    if clean.chars().count() > 12 {
        return Err("Use 12 characters or fewer.".to_string());
    }
    if is_windows_reserved_name(&clean) {
        return Err("That ID is reserved by Windows.".to_string());
    }
    Ok(clean)
}

pub fn validate_subproject_name(raw: &str) -> Result<(String, String), String> {
    let clean = sanitize_spaces(raw)?;
    if clean.is_empty() {
        return Err("Enter a sub-project name.".to_string());
    }
    if clean.chars().count() > 60 {
        return Err("Use 60 characters or fewer.".to_string());
    }
    check_disallowed_folder_chars(&clean)?;
    let display = format_display_words(&clean);
    let folder_seg = format_folder_words(&clean);
    if folder_seg.is_empty() {
        return Err("Enter a sub-project name.".to_string());
    }
    Ok((display, folder_seg))
}

pub fn format_project_folder_name(project_id: &str, abv: &str) -> String {
    format!("{}_{}", normalize_nfc(project_id), normalize_nfc(abv))
}

pub fn format_subproject_folder_name(sub_id: &str, folder_name_part: &str) -> String {
    format!(
        "{}_{}",
        normalize_nfc(sub_id),
        format_folder_words(folder_name_part)
    )
}

fn is_valid_id_segment(segment: &str) -> bool {
    let len = segment.chars().count();
    (1..=12).contains(&len)
        && segment
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-')
}

pub fn parse_project_folder_name(folder_name: &str) -> Option<(String, String)> {
    let nfc = normalize_nfc(folder_name);
    let (id_part, abv_part) = nfc.split_once('_')?;
    if !is_valid_id_segment(id_part) {
        return None;
    }
    let abv_len = abv_part.chars().count();
    if !(2..=8).contains(&abv_len)
        || abv_part.starts_with('.')
        || abv_part.ends_with('.')
        || !abv_part
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return None;
    }
    Some((id_part.to_string(), abv_part.to_uppercase()))
}

pub fn parse_subproject_folder_name(folder_name: &str) -> Option<(String, String)> {
    let nfc = normalize_nfc(folder_name);
    let (sub_id_part, rest) = nfc.split_once('_')?;
    if !is_valid_id_segment(sub_id_part) {
        return None;
    }
    if rest.trim().is_empty() || check_disallowed_folder_chars(rest.trim()).is_err() {
        return None;
    }
    let display = format_display_words(rest);
    if display.is_empty() {
        return None;
    }
    Some((sub_id_part.to_string(), display))
}

pub fn validate_project_input(
    input: &CreateProjectInput,
    existing_project_folders: &[String],
) -> Result<NormalizedProject, Vec<FieldError>> {
    let mut errors = Vec::new();

    let name = match validate_project_name(&input.name) {
        Ok(v) => v,
        Err(message) => {
            errors.push(FieldError {
                field: "name".to_string(),
                message,
            });
            String::new()
        }
    };

    let project_id = match validate_id(&input.project_id, "Enter a project ID.") {
        Ok(v) => v,
        Err(message) => {
            errors.push(FieldError {
                field: "projectId".to_string(),
                message,
            });
            String::new()
        }
    };

    let abv = match validate_abv(&input.abv) {
        Ok(v) => v,
        Err(message) => {
            errors.push(FieldError {
                field: "abv".to_string(),
                message,
            });
            String::new()
        }
    };

    let folder_name = if !project_id.is_empty() && !abv.is_empty() {
        let candidate = format_project_folder_name(&project_id, &abv);
        let candidate_lower = candidate.to_lowercase();
        if existing_project_folders
            .iter()
            .any(|existing| normalize_nfc(existing).to_lowercase() == candidate_lower)
        {
            errors.push(FieldError {
                field: "projectId".to_string(),
                message: "That project folder already exists.".to_string(),
            });
        }
        candidate
    } else {
        String::new()
    };

    let mut seen_sub_ids: HashSet<String> = HashSet::new();
    let mut seen_sub_folders: HashSet<String> = HashSet::new();
    let mut sub_projects = Vec::with_capacity(input.sub_projects.len());

    for (idx, sp) in input.sub_projects.iter().enumerate() {
        let id_res = validate_id(&sp.sub_id, "Enter a sub-project ID.");
        let name_res = validate_subproject_name(&sp.name);

        let valid_id = match id_res {
            Ok(v) => {
                let lower = v.to_lowercase();
                if !seen_sub_ids.insert(lower) {
                    errors.push(FieldError {
                        field: format!("subProjects.{idx}.subId"),
                        message: "That ID is already used in this project.".to_string(),
                    });
                }
                Some(v)
            }
            Err(message) => {
                errors.push(FieldError {
                    field: format!("subProjects.{idx}.subId"),
                    message,
                });
                None
            }
        };

        let valid_name = match name_res {
            Ok(v) => Some(v),
            Err(message) => {
                errors.push(FieldError {
                    field: format!("subProjects.{idx}.name"),
                    message,
                });
                None
            }
        };

        if let (Some(sub_id), Some((display_name, folder_seg))) = (valid_id, valid_name) {
            let sub_folder = format_subproject_folder_name(&sub_id, &folder_seg);
            let sub_folder_lower = sub_folder.to_lowercase();
            if !seen_sub_folders.insert(sub_folder_lower) {
                errors.push(FieldError {
                    field: format!("subProjects.{idx}.name"),
                    message: "That sub-project folder is already used in this project.".to_string(),
                });
            }
            sub_projects.push(NormalizedSubProject {
                sub_id,
                display_name,
                folder_name: sub_folder,
            });
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(NormalizedProject {
        project_id,
        name,
        abv,
        folder_name,
        sub_projects,
    })
}

pub fn validate_single_subproject(
    sub_id_raw: &str,
    name_raw: &str,
    existing_sub_ids: &[String],
    existing_sub_folders: &[String],
) -> Result<NormalizedSubProject, Vec<FieldError>> {
    let mut errors = Vec::new();

    let sub_id = match validate_id(sub_id_raw, "Enter a sub-project ID.") {
        Ok(v) => {
            let lower = v.to_lowercase();
            if existing_sub_ids
                .iter()
                .any(|existing| normalize_nfc(existing).to_lowercase() == lower)
            {
                errors.push(FieldError {
                    field: "subId".to_string(),
                    message: "That ID is already used in this project.".to_string(),
                });
            }
            Some(v)
        }
        Err(message) => {
            errors.push(FieldError {
                field: "subId".to_string(),
                message,
            });
            None
        }
    };

    let valid_name = match validate_subproject_name(name_raw) {
        Ok(v) => Some(v),
        Err(message) => {
            errors.push(FieldError {
                field: "name".to_string(),
                message,
            });
            None
        }
    };

    if let (Some(sub_id), Some((display_name, folder_seg))) = (sub_id, valid_name) {
        let sub_folder = format_subproject_folder_name(&sub_id, &folder_seg);
        let sub_folder_lower = sub_folder.to_lowercase();
        if existing_sub_folders
            .iter()
            .any(|existing| normalize_nfc(existing).to_lowercase() == sub_folder_lower)
        {
            errors.push(FieldError {
                field: "name".to_string(),
                message: "That sub-project folder is already used in this project.".to_string(),
            });
        }
        if errors.is_empty() {
            return Ok(NormalizedSubProject {
                sub_id,
                display_name,
                folder_name: sub_folder,
            });
        }
    }

    Err(errors)
}
