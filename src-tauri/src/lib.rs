pub mod commands;
pub mod fs_ops;
pub mod storage;
pub mod template;
pub mod validation;
pub mod watcher;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    use tauri::Emitter;

    tauri::Builder::default()
        .manage(watcher::WatcherManager::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            #[cfg(target_os = "macos")]
            {
                use tauri::Manager;
                use window_vibrancy::{apply_vibrancy, NSVisualEffectMaterial};
                if let Some(window) = app.get_webview_window("main") {
                    let _ = apply_vibrancy(&window, NSVisualEffectMaterial::Sidebar, None, None);
                }
            }
            watcher::sync_watcher_from_profile(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::Focused(true) = event {
                let _ = window.emit("projects-synced", ());
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::sync_projects,
            commands::save_profile,
            commands::recreate_projects_root,
            commands::build_preview,
            commands::create_project,
            commands::add_subproject,
            commands::rename_project,
            commands::change_project_id,
            commands::rename_subproject,
            commands::create_missing_folders,
            commands::project_status,
            commands::get_project_tree,
            commands::remove_project,
            commands::delete_project,
            commands::delete_subproject,
            commands::recreate_project_folders,
            commands::recreate_subproject_folders,
            commands::rename_tree_folder,
            commands::create_tree_folder,
            commands::delete_tree_folder,
            commands::get_template_nodes,
            commands::save_custom_template_cmd,
            commands::reset_custom_template_cmd,
            commands::reveal_in_finder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
