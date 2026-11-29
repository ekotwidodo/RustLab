//! RustLab desktop application entry point.
//! Registers shared `AppState` and all modular Tauri IPC commands.

// Suppress Windows console window in both debug and release GUI launches
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod agent;
mod analysis;
mod commands;
mod converter;
mod crawler;
mod dataframe;
mod expr;
mod formats;
mod loader;
mod project;
mod state;
mod transform;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_ml;

use commands::advanced::{
    detect_anomalies_cmd, detect_duplicates_cmd, get_startup_file_cmd,
    load_embedded_project_data_cmd, merge_dataset_cmd, pick_second_dataset_dialog,
    replay_transforms_cmd, run_stats_cmd,
};
use commands::data::{
    apply_transform_cmd, ask_data_agent, export_data_dialog, export_table_dialog, get_chart_data,
    get_correlation, get_dataset_meta, get_summary, query_table, reset_dataset, run_crosstab_cmd,
    run_groupby_cmd, run_pivot_cmd, undo_transform,
};
use commands::extra_v2::{
    edit_cell_cmd, export_report_html_dialog, join_table_to_map_cmd, run_kmeans_cmd, run_sql_cmd,
    run_timeseries_cmd,
};
use commands::files::{cancel_load, load_file_path, load_sample_dataset, open_file_dialog};
use commands::ide::{list_dir_entries, pick_folder_dialog, read_script_file, run_script_cmd, save_script_file};
use commands::ml_cmd::{run_engineering_cmd, run_logreg_cmd, run_pareto_cmd, run_pca_cmd};
use commands::project_cmd::{
    close_project_cmd, convert_file_dialog_cmd, create_blank_project_dialog, exit_app_cmd,
    load_project_path, open_project_dialog, pick_convert_input_dialog, save_project_cmd,
};
use commands::workflow_cmd::{
    check_crawl_engines_cmd, open_workflow_dialog_cmd, run_crawl_cmd, save_workflow_dialog_cmd,
};
use state::AppState;
use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .manage(AppState::new())
        .setup(|app| {
            // Ensure main window is strictly centered after native DPI initialization
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.center();
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            cancel_load,
            open_file_dialog,
            load_file_path,
            load_sample_dataset,
            get_dataset_meta,
            query_table,
            get_summary,
            run_groupby_cmd,
            run_pivot_cmd,
            run_crosstab_cmd,
            get_correlation,
            get_chart_data,
            apply_transform_cmd,
            undo_transform,
            reset_dataset,
            export_data_dialog,
            export_table_dialog,
            pick_convert_input_dialog,
            convert_file_dialog_cmd,
            create_blank_project_dialog,
            save_project_cmd,
            open_project_dialog,
            load_project_path,
            close_project_cmd,
            exit_app_cmd,
            ask_data_agent,
            run_stats_cmd,
            detect_anomalies_cmd,
            detect_duplicates_cmd,
            pick_second_dataset_dialog,
            merge_dataset_cmd,
            load_embedded_project_data_cmd,
            replay_transforms_cmd,
            get_startup_file_cmd,
            run_timeseries_cmd,
            run_kmeans_cmd,
            run_sql_cmd,
            edit_cell_cmd,
            export_report_html_dialog,
            join_table_to_map_cmd,
            pick_folder_dialog,
            list_dir_entries,
            read_script_file,
            save_script_file,
            run_script_cmd,
            run_engineering_cmd,
            run_pareto_cmd,
            run_logreg_cmd,
            run_pca_cmd,
            check_crawl_engines_cmd,
            run_crawl_cmd,
            save_workflow_dialog_cmd,
            open_workflow_dialog_cmd,
        ])
        .run(tauri::generate_context!())
        .expect("error while running RustLab");
}
