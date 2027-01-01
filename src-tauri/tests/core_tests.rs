use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::tempdir;
use unicode_normalization::UnicodeNormalization;

use shilp_setup_lib::fs_ops::{
    build_preview, check_subproject_status, create_and_verify_subprojects, PreviewNode,
};
use shilp_setup_lib::template::{count_template_nodes, folders_per_subproject, load_template};
use shilp_setup_lib::validation::{
    validate_abv, validate_project_input, validate_project_name, validate_single_subproject,
    validate_user_name, CreateProjectInput, SubProjectInput,
};

fn collect_preview_dirs(node: &PreviewNode, prefix: &Path, out: &mut BTreeSet<PathBuf>) {
    let cur = prefix.join(&node.name);
    out.insert(cur.clone());
    for child in &node.children {
        collect_preview_dirs(child, &cur, out);
    }
}

fn collect_disk_dirs(root: &Path, rel: &Path, out: &mut BTreeSet<PathBuf>) {
    for entry in fs::read_dir(root).expect("read_dir") {
        let entry = entry.expect("dir entry");
        if entry.file_type().expect("file_type").is_dir() {
            let next_rel = rel.join(entry.file_name());
            out.insert(next_rel.clone());
            collect_disk_dirs(&entry.path(), &next_rel, out);
        }
    }
}

#[test]
fn computed_folder_count_per_subproject() {
    let template = load_template().expect("template loads");
    let template_nodes = count_template_nodes(&template);
    let per_sub = folders_per_subproject(&template);

    assert_eq!(template_nodes, 97);
    assert_eq!(per_sub, 98);
}

#[test]
fn nfc_normalization_and_word_capitalization() {
    // Decomposed NFD "Café" ("Cafe\u{0301}") normalizes to NFC ("Caf\u{00e9}")
    let nfd_user = "Rahul\u{0020}Cafe\u{0301}";
    let validated_user = validate_user_name(nfd_user).expect("valid user name");
    assert_eq!(validated_user, "Rahul Cafe\u{0301}".nfc().collect::<String>());
    assert_eq!(validated_user.chars().count(), 10);

    let input = CreateProjectInput {
        project_id: "2041".to_string(),
        name: "Marina Heights".to_string(),
        abv: "mrh".to_string(),
        sub_projects: vec![
            SubProjectInput {
                sub_id: "101".to_string(),
                name: "  tower   a ".to_string(),
            },
            SubProjectInput {
                sub_id: "102".to_string(),
                name: "MEPF block".to_string(),
            },
        ],
    };

    let normalized = validate_project_input(&input, &[]).expect("valid project");
    assert_eq!(normalized.abv, "MRH");
    assert_eq!(normalized.folder_name, "2041_MRH");
    assert_eq!(normalized.sub_projects[0].display_name, "Tower A");
    assert_eq!(normalized.sub_projects[0].folder_name, "101_Tower_A");
    assert_eq!(normalized.sub_projects[1].folder_name, "102_MEPF_Block");
}

#[test]
fn case_insensitive_duplicates_blocked() {
    let existing_projects = vec!["2041_MRH".to_string()];
    let dup_project_input = CreateProjectInput {
        project_id: "2041".to_string(),
        name: "Another Name".to_string(),
        abv: "mrh".to_string(),
        sub_projects: vec![SubProjectInput {
            sub_id: "101".to_string(),
            name: "Tower A".to_string(),
        }],
    };
    let errs = validate_project_input(&dup_project_input, &existing_projects)
        .expect_err("case-insensitive duplicate project folder must fail");
    assert!(errs.iter().any(|e| e.field == "projectId"));

    let dup_sub_id_input = CreateProjectInput {
        project_id: "2042".to_string(),
        name: "Green Park".to_string(),
        abv: "GP".to_string(),
        sub_projects: vec![
            SubProjectInput {
                sub_id: "a-1".to_string(),
                name: "Block One".to_string(),
            },
            SubProjectInput {
                sub_id: "A-1".to_string(),
                name: "Block Two".to_string(),
            },
        ],
    };
    let sub_errs = validate_project_input(&dup_sub_id_input, &[])
        .expect_err("case-insensitive duplicate sub_id must fail");
    assert!(sub_errs
        .iter()
        .any(|e| e.field == "subProjects.1.subId" && e.message == "That ID is already used in this project."));

    let single_dup = validate_single_subproject(
        "t1",
        "tower a",
        &["T1".to_string()],
        &["T1_Tower_A".to_string()],
    )
    .expect_err("case-insensitive duplicate sub-project must fail");
    assert!(single_dup.iter().any(|e| e.field == "subId"));
}

#[test]
fn invalid_characters_and_bounds_rejected() {
    assert!(validate_user_name(".hidden").is_err());
    assert!(validate_user_name("bad:name").is_err());
    assert!(validate_user_name("bad/name").is_err());
    assert!(validate_user_name("line\nbreak").is_err());

    assert!(validate_abv("A").is_err());
    assert!(validate_abv("ABCDEFGHI").is_err());
    assert!(validate_abv("AB!1").is_err());
    assert!(validate_abv(".AB").is_err());
    assert!(validate_abv("AB.").is_err());
    assert_eq!(validate_abv("ab-1").unwrap(), "AB-1");
    assert_eq!(validate_abv("ab_1").unwrap(), "AB_1");
    assert_eq!(validate_abv("a.b").unwrap(), "A.B");

    let bad_input = CreateProjectInput {
        project_id: "bad id!".to_string(),
        name: "".to_string(),
        abv: "M1".to_string(),
        sub_projects: vec![SubProjectInput {
            sub_id: "101".to_string(),
            name: "Tower*A".to_string(),
        }],
    };
    let errs = validate_project_input(&bad_input, &[]).expect_err("invalid inputs must fail");
    assert!(errs.iter().any(|e| e.field == "name"));
    assert!(errs.iter().any(|e| e.field == "projectId"));
    assert!(errs.iter().any(|e| e.field == "subProjects.0.name"));
}

#[test]
fn creating_twice_is_idempotent_and_preserves_files() {
    let dir = tempdir().expect("tempdir");
    let projects_root = dir.path();

    let sub_folders = vec!["101_Tower_A".to_string(), "102_Tower_B".to_string()];
    let first = create_and_verify_subprojects(projects_root, "2041_MRH", &sub_folders)
        .expect("first creation succeeds");

    let template = load_template().expect("template loads");
    let expected_total = 2 * folders_per_subproject(&template);
    assert_eq!(first.expected, expected_total);
    assert_eq!(first.verified, expected_total);

    // Put a marker file inside an existing folder and verify 04_GFC is empty.
    let marker_file = projects_root
        .join("2041_MRH")
        .join("101_Tower_A")
        .join("01_PLN")
        .join("existing.pln");
    fs::write(&marker_file, b"do-not-overwrite").expect("write marker");

    let gfc_dir = projects_root
        .join("2041_MRH")
        .join("101_Tower_A")
        .join("02_Documentation")
        .join("04_GFC");
    assert_eq!(fs::read_dir(&gfc_dir).expect("read 04_GFC").count(), 0);

    // Second creation must succeed cleanly and preserve the existing file.
    let second = create_and_verify_subprojects(projects_root, "2041_MRH", &sub_folders)
        .expect("second creation is idempotent");
    assert_eq!(second, first);
    assert_eq!(
        fs::read(&marker_file).expect("marker preserved"),
        b"do-not-overwrite"
    );

    let per_sub = folders_per_subproject(&template);
    let counts =
        check_subproject_status(&projects_root.join("2041_MRH"), "101_Tower_A", &template);
    assert_eq!(counts.expected, per_sub);
    assert_eq!(counts.existing, per_sub);
    assert_eq!(counts.extra, 0);
    assert!(!counts.missing);
}

#[test]
fn project_name_word_capitalization_rule() {
    assert_eq!(validate_project_name("marina heights").unwrap(), "Marina Heights");
    assert_eq!(validate_project_name("MEPF block").unwrap(), "MEPF Block");
    assert_eq!(validate_project_name("  2nd phase  iT park ").unwrap(), "2nd Phase IT Park");
}

#[test]
fn preview_tree_and_created_tree_are_identical() {
    let dir = tempdir().expect("tempdir");
    let projects_root = dir.path();

    let input = CreateProjectInput {
        project_id: "2041".to_string(),
        name: "Marina Heights".to_string(),
        abv: "mrh".to_string(),
        sub_projects: vec![
            SubProjectInput {
                sub_id: "101".to_string(),
                name: "tower a".to_string(),
            },
            SubProjectInput {
                sub_id: "102".to_string(),
                name: "tower b".to_string(),
            },
        ],
    };

    let preview = build_preview(&input).expect("preview builds");
    let normalized = validate_project_input(&input, &[]).expect("validates");
    let sub_folders: Vec<String> = normalized
        .sub_projects
        .iter()
        .map(|s| s.folder_name.clone())
        .collect();

    let counts = create_and_verify_subprojects(projects_root, &normalized.folder_name, &sub_folders)
        .expect("creates project folders");
    assert_eq!(preview.total_folders, counts.verified);

    let mut preview_dirs = BTreeSet::new();
    collect_preview_dirs(&preview.root, Path::new(""), &mut preview_dirs);

    let mut disk_dirs = BTreeSet::new();
    let project_path = projects_root.join(&normalized.folder_name);
    disk_dirs.insert(PathBuf::from(&normalized.folder_name));
    collect_disk_dirs(&project_path, Path::new(&normalized.folder_name), &mut disk_dirs);

    assert_eq!(preview_dirs, disk_dirs);
    assert!(preview_dirs.contains(&PathBuf::from("2041_MRH/101_Tower_A/03_Correspondence/01_Minutes_Of_Meeting")));
}
