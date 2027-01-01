use std::fs;
use tempfile::tempdir;

use shilp_setup_lib::storage::{
    add_subproject_in_dir, create_missing_folders_in_dir, create_project_in_dir, get_state_from_dir,
    load_registry, project_status_in_dir, registry_path, remove_project_in_dir,
    rename_project_in_dir, save_profile_to_dir, sync_projects_in_dir,
};
use shilp_setup_lib::template::{folders_per_subproject, load_template};
use shilp_setup_lib::validation::{CreateProjectInput, SubProjectInput};

#[test]
fn profile_and_registry_persistence_and_bak_recovery() {
    let data_dir = tempdir().expect("data_dir");
    let workspace = tempdir().expect("workspace");

    // Empty initial state
    let initial = get_state_from_dir(data_dir.path()).expect("initial state");
    assert!(initial.profile.is_none());
    assert!(initial.projects.is_empty());

    // Save profile keeps spaces in user folder name
    let profile = save_profile_to_dir(
        data_dir.path(),
        "Rahul Sharma",
        &workspace.path().display().to_string(),
        Some(false),
        Some(false),
    )
    .expect("save profile");
    assert_eq!(profile.user_name, "Rahul Sharma");
    let expected_projects_root = workspace.path().join("Rahul Sharma").join("projects");
    assert!(expected_projects_root.is_dir());

    // Create first project
    let p1 = create_project_in_dir(
        data_dir.path(),
        CreateProjectInput {
            project_id: "2041".to_string(),
            name: "Marina Heights".to_string(),
            abv: "mrh".to_string(),
            sub_projects: vec![SubProjectInput {
                sub_id: "101".to_string(),
                name: "tower a".to_string(),
            }],
        },
    )
    .expect("create project 1");
    let per_sub = folders_per_subproject(&load_template().expect("template"));
    assert_eq!(p1.counts.verified, per_sub);

    // Create second project so registry.json.bak is populated with [p1]
    let p2 = create_project_in_dir(
        data_dir.path(),
        CreateProjectInput {
            project_id: "2042".to_string(),
            name: "Green Terrace".to_string(),
            abv: "GT".to_string(),
            sub_projects: vec![SubProjectInput {
                sub_id: "201".to_string(),
                name: "Wing One".to_string(),
            }],
        },
    )
    .expect("create project 2");
    assert_eq!(p2.counts.verified, per_sub);

    let reg_file = registry_path(data_dir.path());
    let bak_file = reg_file.with_file_name("registry.json.bak");
    assert!(reg_file.exists());
    assert!(bak_file.exists());

    // Corrupt registry.json -> must recover from registry.json.bak
    fs::write(&reg_file, b"{corrupt json").expect("corrupt registry");
    let recovered = load_registry(data_dir.path()).expect("recovers from bak");
    assert_eq!(recovered.projects.len(), 1);
    assert_eq!(recovered.projects[0].folder_name, "2041_MRH");

    // Corrupt both -> must fail without overwriting either file
    fs::write(&bak_file, b"also corrupt").expect("corrupt bak");
    let err = load_registry(data_dir.path()).expect_err("must error when both corrupt");
    assert!(err.message.contains("unreadable or corrupt"));
    assert_eq!(fs::read(&reg_file).expect("read reg"), b"{corrupt json");
    assert_eq!(fs::read(&bak_file).expect("read bak"), b"also corrupt");
}

#[test]
fn add_subproject_status_adopt_existing_and_remove_without_touching_disk() {
    let data_dir = tempdir().expect("data_dir");
    let workspace = tempdir().expect("workspace");

    save_profile_to_dir(
        data_dir.path(),
        "Rahul",
        &workspace.path().display().to_string(),
        Some(false),
        Some(false),
    )
    .expect("save profile");

    // Pre-create an existing project folder on disk -> create_project must block silent collision
    let pre_existing_file = workspace
        .path()
        .join("Rahul")
        .join("projects")
        .join("2041_MRH")
        .join("101_Tower_A")
        .join("01_PLN")
        .join("site.pln");
    fs::create_dir_all(pre_existing_file.parent().unwrap()).expect("precreate dir");
    fs::write(&pre_existing_file, b"keep-me").expect("precreate file");

    let dup_err = create_project_in_dir(
        data_dir.path(),
        CreateProjectInput {
            project_id: "2041".to_string(),
            name: "Marina Heights".to_string(),
            abv: "MRH".to_string(),
            sub_projects: vec![SubProjectInput {
                sub_id: "101".to_string(),
                name: "Tower A".to_string(),
            }],
        },
    )
    .expect_err("must reject colliding project folder on disk");
    assert!(dup_err.message.contains("already exists"));
    assert_eq!(fs::read(&pre_existing_file).expect("read"), b"keep-me");

    // Create a clean new project 2042_MRH
    let created = create_project_in_dir(
        data_dir.path(),
        CreateProjectInput {
            project_id: "2042".to_string(),
            name: "Marina Heights".to_string(),
            abv: "MRH".to_string(),
            sub_projects: vec![SubProjectInput {
                sub_id: "101".to_string(),
                name: "Tower A".to_string(),
            }],
        },
    )
    .expect("create clean project");
    let per_sub = folders_per_subproject(&load_template().expect("template"));
    assert_eq!(created.counts.verified, per_sub);

    // Add second sub-project later
    let added = add_subproject_in_dir(
        data_dir.path(),
        &created.project.uuid,
        "102",
        "tower b",
    )
    .expect("add subproject");
    assert_eq!(added.counts.verified, per_sub);
    assert_eq!(added.project.sub_projects.len(), 2);

    let status = project_status_in_dir(data_dir.path(), &created.project.uuid).expect("status");
    assert_eq!(status.total_expected, 2 * per_sub);
    assert_eq!(status.total_existing, 2 * per_sub);

    // Delete one leaf folder externally -> status reflects missing folder
    let scan_dir = workspace
        .path()
        .join("Rahul")
        .join("projects")
        .join("2042_MRH")
        .join("102_Tower_B")
        .join("05_Other")
        .join("07_Scans");
    fs::remove_dir(&scan_dir).expect("remove one leaf for status check");
    let status_after_delete =
        project_status_in_dir(data_dir.path(), &created.project.uuid).expect("status");
    assert_eq!(status_after_delete.total_expected, 2 * per_sub);
    assert_eq!(status_after_delete.total_existing, 2 * per_sub - 1);

    // remove_project removes from registry only and leaves all disk folders and files untouched
    let remaining =
        remove_project_in_dir(data_dir.path(), &created.project.uuid).expect("remove_project");
    assert!(remaining.is_empty());
    assert!(workspace
        .path()
        .join("Rahul")
        .join("projects")
        .join("2041_MRH")
        .join("101_Tower_A")
        .is_dir());
    assert_eq!(fs::read(&pre_existing_file).expect("read"), b"keep-me");
}

#[test]
fn disk_sync_discover_extra_missing_rename_and_root_guard() {
    let data_dir = tempdir().expect("data_dir");
    let workspace = tempdir().expect("workspace");

    save_profile_to_dir(
        data_dir.path(),
        "Rahul",
        &workspace.path().display().to_string(),
        Some(false),
        Some(false),
    )
    .expect("save profile");

    let projects_root = workspace.path().join("Rahul").join("projects");

    // 1. Create a standard project via the app
    let created = create_project_in_dir(
        data_dir.path(),
        CreateProjectInput {
            project_id: "2041".to_string(),
            name: "marina heights".to_string(),
            abv: "MRH".to_string(),
            sub_projects: vec![SubProjectInput {
                sub_id: "101".to_string(),
                name: "tower a".to_string(),
            }],
        },
    )
    .expect("create project");
    assert_eq!(created.project.name, "Marina Heights");
    assert_eq!(created.project.origin, "app");
    let original_created_at = created.project.created_at.clone();

    // 2. Manual project folder 2050_XYZ + ignored file + non-matching folder
    fs::create_dir_all(projects_root.join("2050_XYZ")).expect("manual proj");
    fs::create_dir_all(projects_root.join("Notes")).expect("non-matching dir");
    fs::create_dir_all(projects_root.join(".hidden_dir")).expect("hidden dir");
    fs::write(projects_root.join(".DS_Store"), b"x").expect("hidden file");
    fs::write(projects_root.join("readme.txt"), b"x").expect("plain file");

    let synced_1 = sync_projects_in_dir(data_dir.path()).expect("sync 1");
    assert!(!synced_1.root_unavailable);
    // 2041_MRH + 2050_XYZ + loose folder Notes (with naming warning)
    assert_eq!(synced_1.projects.len(), 3);
    let loose_notes = synced_1
        .projects
        .iter()
        .find(|p| p.folder_name == "Notes")
        .expect("discovered loose Notes");
    assert!(loose_notes.naming_warning.is_some());
    let discovered = synced_1
        .projects
        .iter()
        .find(|p| p.folder_name == "2050_XYZ")
        .expect("discovered 2050_XYZ");
    assert_eq!(discovered.origin, "disk");
    assert_eq!(discovered.name, "2050_XYZ");
    assert_eq!(discovered.project_id, "2050");
    assert_eq!(discovered.abv, "XYZ");
    assert!(!discovered.missing);

    // Rename discovered project display name without touching disk folder
    let renamed_proj = rename_project_in_dir(
        data_dir.path(),
        &discovered.uuid,
        "civic center",
        None,
        None,
    )
        .expect("rename");
    assert_eq!(renamed_proj.name, "Civic Center");
    assert_eq!(renamed_proj.folder_name, "2050_XYZ");
    assert!(projects_root.join("2050_XYZ").is_dir());

    // 3. Manual sub-project 104_tower_d inside 2041_MRH + 3 extra non-template folders inside 101_Tower_A
    let proj_2041_dir = projects_root.join("2041_MRH");
    fs::create_dir_all(proj_2041_dir.join("104_tower_d")).expect("manual sub");
    let sub_101_dir = proj_2041_dir.join("101_Tower_A");
    fs::create_dir_all(sub_101_dir.join("Extra_One")).expect("extra 1");
    fs::create_dir_all(sub_101_dir.join("Extra_Two")).expect("extra 2");
    fs::create_dir_all(sub_101_dir.join("01_PLN").join("Extra_Nested")).expect("extra 3");

    let synced_2 = sync_projects_in_dir(data_dir.path()).expect("sync 2");
    let p_2041 = synced_2
        .projects
        .iter()
        .find(|p| p.uuid == created.project.uuid)
        .expect("p_2041");
    let disc_sub = p_2041
        .sub_projects
        .iter()
        .find(|s| s.folder_name == "104_tower_d")
        .expect("104_tower_d discovered");
    assert_eq!(disc_sub.sub_id, "104");
    assert_eq!(disc_sub.name, "Tower D");
    assert_eq!(disc_sub.origin, "disk");

    let per_sub = folders_per_subproject(&load_template().expect("template"));
    let status_extra = project_status_in_dir(data_dir.path(), &created.project.uuid).expect("status");
    assert_eq!(status_extra.total_extra, 3);
    assert_eq!(status_extra.sub_projects[0].existing, per_sub);
    assert_eq!(status_extra.sub_projects[0].extra, 3);

    // 4. Delete template folder & repair cleanly without disturbing extra folders
    let scan_dir = sub_101_dir.join("05_Other").join("07_Scans");
    fs::remove_dir(&scan_dir).expect("delete template leaf");
    let status_missing_leaf =
        project_status_in_dir(data_dir.path(), &created.project.uuid).expect("status missing leaf");
    assert_eq!(status_missing_leaf.sub_projects[0].existing, per_sub - 1);
    let repaired = create_missing_folders_in_dir(data_dir.path(), &created.project.uuid)
        .expect("repair missing folders");
    assert_eq!(repaired.sub_projects[0].existing, per_sub);
    assert!(sub_101_dir.join("Extra_One").is_dir());

    // 5. Folder rename detection: 2041_MRH -> 2041_MRX keeps saved name & createdAt
    fs::rename(&proj_2041_dir, projects_root.join("2041_MRX")).expect("rename folder on disk");
    let synced_3 = sync_projects_in_dir(data_dir.path()).expect("sync 3");
    let p_2041_renamed = synced_3
        .projects
        .iter()
        .find(|p| p.uuid == created.project.uuid)
        .expect("p_2041 remains by uuid");
    assert_eq!(p_2041_renamed.folder_name, "2041_MRX");
    assert_eq!(p_2041_renamed.abv, "MRX");
    assert_eq!(p_2041_renamed.name, "Marina Heights");
    assert_eq!(p_2041_renamed.created_at, original_created_at);
    assert!(!p_2041_renamed.missing);

    // 6. Missing project stays in registry with missing=true; unavailable root does not lose list
    fs::remove_dir_all(projects_root.join("2050_XYZ")).expect("delete 2050_XYZ");
    let synced_4 = sync_projects_in_dir(data_dir.path()).expect("sync 4");
    let p_2050_missing = synced_4
        .projects
        .iter()
        .find(|p| p.uuid == discovered.uuid)
        .expect("2050 stays in registry");
    assert!(p_2050_missing.missing);

    // Move entire projects_root aside so it is unreadable -> existing registry preserved cleanly
    fs::rename(&projects_root, workspace.path().join("Rahul").join("projects_off"))
        .expect("unmount root");
    let unavailable = sync_projects_in_dir(data_dir.path()).expect("sync unavailable");
    assert!(unavailable.root_unavailable);
    assert!(unavailable.sync_warning.is_some());
    assert_eq!(unavailable.projects.len(), 3);
    let still_ok = unavailable
        .projects
        .iter()
        .find(|p| p.uuid == created.project.uuid)
        .expect("2041 still present");
    assert!(!still_ok.missing);
}

#[test]
fn loose_folder_rename_never_corrupts_disk_folder_and_workspace_switch_resets_registry() {
    let data_dir = tempdir().expect("temp data_dir");
    let ws1 = tempdir().expect("ws1");
    let ws2 = tempdir().expect("ws2");

    save_profile_to_dir(
        data_dir.path(),
        "",
        &ws1.path().display().to_string(),
        Some(true),
        Some(false),
    )
    .expect("save direct root");

    // Create a loose non-ID_ABV folder on disk
    let loose_dir = ws1.path().join("StudioProjects");
    fs::create_dir_all(&loose_dir).expect("mkdir loose");

    let synced = sync_projects_in_dir(data_dir.path()).expect("sync loose");
    assert_eq!(synced.projects.len(), 1);
    let loose = &synced.projects[0];
    assert_eq!(loose.folder_name, "StudioProjects");
    assert!(loose.naming_warning.is_some());

    // 1. Renaming display name only must NOT touch disk folder (previously renamed to "_")
    let renamed = rename_project_in_dir(data_dir.path(), &loose.uuid, "Studio Archive", None, None)
        .expect("rename display name");
    assert_eq!(renamed.name, "Studio Archive");
    assert_eq!(renamed.folder_name, "StudioProjects");
    assert!(loose_dir.is_dir());

    // 2. Setting only projectId when abv is empty must NOT rename disk folder to "2041_"
    let with_id = rename_project_in_dir(
        data_dir.path(),
        &loose.uuid,
        "Studio Archive",
        Some("2041"),
        None,
    )
    .expect("set projectId");
    assert_eq!(with_id.project_id, "2041");
    assert_eq!(with_id.folder_name, "StudioProjects");
    assert!(loose_dir.is_dir());

    // 3. Setting abv now completes ID_ABV and renames cleanly to 2041_ARC
    let complete = rename_project_in_dir(
        data_dir.path(),
        &loose.uuid,
        "Studio Archive",
        None,
        Some("ARC"),
    )
    .expect("set abv");
    assert_eq!(complete.folder_name, "2041_ARC");
    assert!(complete.naming_warning.is_none());
    assert!(ws1.path().join("2041_ARC").is_dir());
    assert!(!loose_dir.exists());

    // 4. Switching Named Folder to ws2 resets registry so ws1 projects don't appear missing
    save_profile_to_dir(
        data_dir.path(),
        "",
        &ws2.path().display().to_string(),
        Some(true),
        Some(false),
    )
    .expect("switch workspace");
    let after_switch = sync_projects_in_dir(data_dir.path()).expect("sync ws2");
    assert!(after_switch.projects.is_empty());
}

#[test]
fn custom_template_rejects_invalid_and_duplicate_nodes_and_drives_preview() {
    use shilp_setup_lib::fs_ops::build_preview_with_template;
    use shilp_setup_lib::template::{
        load_template_for_data_dir, save_custom_template, TemplateNode,
    };

    let data_dir = tempdir().expect("temp data_dir");

    // Empty template rejected
    assert!(save_custom_template(data_dir.path(), vec![]).is_err());

    // Windows-illegal char rejected
    assert!(save_custom_template(
        data_dir.path(),
        vec![TemplateNode {
            name: "01:Renders?".to_string(),
            children: vec![],
        }],
    )
    .is_err());

    // Duplicate siblings after normalization rejected ("my renders" vs "My_Renders")
    assert!(save_custom_template(
        data_dir.path(),
        vec![
            TemplateNode {
                name: "my renders".to_string(),
                children: vec![],
            },
            TemplateNode {
                name: "My_Renders".to_string(),
                children: vec![],
            },
        ],
    )
    .is_err());

    // Valid custom template persists and feeds build_preview_with_template
    let saved = save_custom_template(
        data_dir.path(),
        vec![TemplateNode {
            name: "01_Models".to_string(),
            children: vec![TemplateNode {
                name: "BIM".to_string(),
                children: vec![],
            }],
        }],
    )
    .expect("save custom template");
    assert_eq!(saved.len(), 1);

    let loaded = load_template_for_data_dir(data_dir.path()).expect("load custom");
    let preview_input = CreateProjectInput {
        project_id: "2041".to_string(),
        name: "Marina Heights".to_string(),
        abv: "MRH".to_string(),
        sub_projects: vec![
            SubProjectInput {
                sub_id: "101".to_string(),
                name: "Tower A".to_string(),
            },
            SubProjectInput {
                sub_id: "102".to_string(),
                name: "Tower B".to_string(),
            },
        ],
    };
    let preview = build_preview_with_template(&preview_input, &loaded);
    // 2 subprojects * (1 subproject root + 2 template nodes) = 6 folders
    assert_eq!(preview.total_folders, 6);
    assert_eq!(preview.root.children[0].children[0].name, "01_Models");
}
