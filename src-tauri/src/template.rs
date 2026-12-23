use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use uuid::Uuid;

use crate::validation::{format_folder_words, normalize_nfc, validate_folder_segment};

const TEMPLATE_JSON: &str = include_str!("../resources/template.json");
const CUSTOM_TEMPLATE_FILE: &str = "custom_template.json";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TemplateNode {
    pub name: String,
    #[serde(default)]
    pub children: Vec<TemplateNode>,
}

fn normalize_node(node: TemplateNode) -> TemplateNode {
    TemplateNode {
        name: format_folder_words(&node.name),
        children: node.children.into_iter().map(normalize_node).collect(),
    }
}

pub fn load_template() -> Result<Vec<TemplateNode>, String> {
    let parsed: Vec<TemplateNode> = serde_json::from_str(TEMPLATE_JSON)
        .map_err(|err| format!("Failed to parse bundled template.json: {err}"))?;
    Ok(parsed.into_iter().map(normalize_node).collect())
}

pub fn load_template_for_data_dir(data_dir: &Path) -> Result<Vec<TemplateNode>, String> {
    let custom_path = data_dir.join(CUSTOM_TEMPLATE_FILE);
    if custom_path.is_file() {
        let text = fs::read_to_string(&custom_path)
            .map_err(|err| format!("Failed reading custom template: {err}"))?;
        let parsed: Vec<TemplateNode> = serde_json::from_str(&text)
            .map_err(|err| format!("Failed parsing custom template: {err}"))?;
        return Ok(parsed.into_iter().map(normalize_node).collect());
    }
    load_template()
}

fn validate_nodes(nodes: &[TemplateNode]) -> Result<(), String> {
    let mut seen_siblings: HashSet<String> = HashSet::new();
    for node in nodes {
        validate_folder_segment(&node.name)
            .map_err(|reason| format!("Invalid template folder '{}': {reason}", node.name))?;
        let normalized = format_folder_words(&node.name);
        if normalized.is_empty() {
            return Err(format!("Invalid template folder name: '{}'", node.name));
        }
        let key = normalize_nfc(&normalized).to_lowercase();
        if !seen_siblings.insert(key) {
            return Err(format!(
                "Duplicate sibling folder '{}' in template.",
                normalized
            ));
        }
        validate_nodes(&node.children)?;
    }
    Ok(())
}

fn write_file_atomic(target: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = target
        .parent()
        .ok_or_else(|| "Invalid template storage path.".to_string())?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    if target.is_file() {
        if let Ok(existing) = fs::read(target) {
            let bak = parent.join(format!("{CUSTOM_TEMPLATE_FILE}.bak"));
            let _ = fs::write(&bak, existing);
        }
    }
    let temp_path = parent.join(format!(".{CUSTOM_TEMPLATE_FILE}.tmp.{}", Uuid::new_v4()));
    let write_res = (|| -> std::io::Result<()> {
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        Ok(())
    })();
    if let Err(err) = write_res {
        let _ = fs::remove_file(&temp_path);
        return Err(err.to_string());
    }
    if let Err(err) = fs::rename(&temp_path, target) {
        let _ = fs::remove_file(&temp_path);
        return Err(err.to_string());
    }
    Ok(())
}

pub fn save_custom_template(data_dir: &Path, nodes: Vec<TemplateNode>) -> Result<Vec<TemplateNode>, String> {
    if nodes.is_empty() {
        return Err("Template must contain at least one folder.".to_string());
    }
    validate_nodes(&nodes)?;
    let normalized: Vec<TemplateNode> = nodes.into_iter().map(normalize_node).collect();
    let json = serde_json::to_vec_pretty(&normalized).map_err(|e| e.to_string())?;
    write_file_atomic(&data_dir.join(CUSTOM_TEMPLATE_FILE), &json)?;
    Ok(normalized)
}

pub fn reset_custom_template(data_dir: &Path) -> Result<Vec<TemplateNode>, String> {
    let custom_path = data_dir.join(CUSTOM_TEMPLATE_FILE);
    if custom_path.exists() {
        fs::remove_file(&custom_path).map_err(|e| e.to_string())?;
    }
    load_template()
}

pub fn count_template_nodes(nodes: &[TemplateNode]) -> usize {
    nodes
        .iter()
        .map(|node| 1 + count_template_nodes(&node.children))
        .sum()
}

pub fn folders_per_subproject(nodes: &[TemplateNode]) -> usize {
    // 1 for the sub-project root folder itself + all folders in the template.
    1 + count_template_nodes(nodes)
}

pub fn collect_relative_paths(nodes: &[TemplateNode]) -> Vec<PathBuf> {
    fn walk(nodes: &[TemplateNode], prefix: &PathBuf, out: &mut Vec<PathBuf>) {
        for node in nodes {
            let current = prefix.join(&node.name);
            out.push(current.clone());
            if !node.children.is_empty() {
                walk(&node.children, &current, out);
            }
        }
    }

    let mut out = Vec::with_capacity(count_template_nodes(nodes));
    walk(nodes, &PathBuf::new(), &mut out);
    out
}

pub fn collect_leaf_relative_paths(nodes: &[TemplateNode]) -> Vec<PathBuf> {
    fn walk(nodes: &[TemplateNode], prefix: &PathBuf, out: &mut Vec<PathBuf>) {
        for node in nodes {
            let current = prefix.join(&node.name);
            if node.children.is_empty() {
                out.push(current);
            } else {
                walk(&node.children, &current, out);
            }
        }
    }

    let mut out = Vec::new();
    walk(nodes, &PathBuf::new(), &mut out);
    out
}
