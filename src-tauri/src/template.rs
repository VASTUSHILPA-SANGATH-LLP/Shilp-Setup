use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::validation::format_folder_words;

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
    for node in nodes {
        let trimmed = node.name.trim();
        if trimmed.is_empty()
            || trimmed == "."
            || trimmed == ".."
            || trimmed.contains('/')
            || trimmed.contains('\\')
        {
            return Err(format!("Invalid template folder name: '{}'", node.name));
        }
        validate_nodes(&node.children)?;
    }
    Ok(())
}

pub fn save_custom_template(data_dir: &Path, nodes: Vec<TemplateNode>) -> Result<Vec<TemplateNode>, String> {
    validate_nodes(&nodes)?;
    let normalized: Vec<TemplateNode> = nodes.into_iter().map(normalize_node).collect();
    fs::create_dir_all(data_dir).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(&normalized).map_err(|e| e.to_string())?;
    fs::write(data_dir.join(CUSTOM_TEMPLATE_FILE), json).map_err(|e| e.to_string())?;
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
