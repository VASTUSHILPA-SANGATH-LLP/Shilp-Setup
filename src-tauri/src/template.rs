use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::validation::format_folder_words;

const TEMPLATE_JSON: &str = include_str!("../resources/template.json");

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
