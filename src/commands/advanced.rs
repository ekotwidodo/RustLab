//! Tauri IPC commands for Inferential Statistics, Anomaly/Duplicate QA, Multi-Dataset Merge,
//! Portable `.rlab` data loading, transform recipe replay, and OS file-association startup args.

use crate::analysis::{
    detect_anomalies, detect_duplicates, run_inferential_stats, AnomalyRequest, AnomalyResult,
    DuplicateRequest, DuplicateResult, StatsRequest, StatsResult,
};
use crate::commands::files::LoadedFileResponse;
use crate::dataframe::{DatasetMeta, FilterCondition};
use crate::loader::{load_file_streaming, LoadOptions};
use crate::project::decode_df_portable;
use crate::state::AppState;
use crate::transform::{apply_transform, merge_dataframes, MergeRequest, TransformRequest, TransformResult};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use tauri::State;

#[derive(Debug, Clone, Serialize)]
pub struct SecondFileMeta {
    pub path: String,
    pub name: String,
    pub headers: Vec<String>,
    pub row_count: usize,
}

#[tauri::command]
pub async fn run_stats_cmd(
    req: StatsRequest, search: Option<String>, filters: Vec<FilterCondition>, filter_logic: Option<String>, state: State<'_, AppState>,
) -> Result<StatsResult, String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    tauri::async_runtime::spawn_blocking(move || {
        let idx = df.filter_indices(search.as_deref(), &filters, filter_logic.as_deref());
        run_inferential_stats(&df, &idx, &req)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn detect_anomalies_cmd(
    req: AnomalyRequest, search: Option<String>, filters: Vec<FilterCondition>, filter_logic: Option<String>, state: State<'_, AppState>,
) -> Result<AnomalyResult, String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    tauri::async_runtime::spawn_blocking(move || {
        let idx = df.filter_indices(search.as_deref(), &filters, filter_logic.as_deref());
        detect_anomalies(&df, &idx, &req)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn detect_duplicates_cmd(
    req: DuplicateRequest, search: Option<String>, filters: Vec<FilterCondition>, filter_logic: Option<String>, state: State<'_, AppState>,
) -> Result<DuplicateResult, String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    tauri::async_runtime::spawn_blocking(move || {
        let idx = df.filter_indices(search.as_deref(), &filters, filter_logic.as_deref());
        detect_duplicates(&df, &idx, &req)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn pick_second_dataset_dialog() -> Result<Option<SecondFileMeta>, String> {
    let picked = tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new()
            .set_title("Pilih File Dataset Kedua untuk Join / Append — RustLab")
            .add_filter("Tabular Data", &["csv", "tsv", "txt", "xlsx", "xls", "xlsb", "ods", "json", "jsonl", "ndjson"])
            .pick_file()
    }).await.map_err(|e| e.to_string())?;
    let Some(path) = picked else { return Ok(None); };

    let meta = tauri::async_runtime::spawn_blocking(move || {
        let df = load_file_streaming(&path, LoadOptions::default(), &AtomicBool::new(false), |_| {})?;
        Ok::<SecondFileMeta, String>(SecondFileMeta {
            path: path.to_string_lossy().to_string(),
            name: df.source_name,
            headers: df.headers,
            row_count: df.rows.len(),
        })
    }).await.map_err(|e| e.to_string())??;
    Ok(Some(meta))
}

#[tauri::command]
pub async fn merge_dataset_cmd(req: MergeRequest, state: State<'_, AppState>) -> Result<(DatasetMeta, TransformResult), String> {
    let left_df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    let (next_df, res) = tauri::async_runtime::spawn_blocking(move || {
        let right_path = PathBuf::from(&req.right_path);
        let right_df = load_file_streaming(&right_path, LoadOptions::default(), &AtomicBool::new(false), |_| {})?;
        merge_dataframes(&left_df, &right_df, &req)
    }).await.map_err(|e| e.to_string())??;

    let (arc, u, m) = {
        let mut store = state.store.lock().map_err(|_| "State lock poisoned")?;
        store.push_and_replace(next_df);
        let (u, m) = store.flags();
        (store.current_arc()?, u, m)
    };
    let meta = tauri::async_runtime::spawn_blocking(move || arc.build_meta(u, m)).await.map_err(|e| e.to_string())?;
    Ok((meta, res))
}

#[tauri::command]
pub async fn load_embedded_project_data_cmd(b64: String, name: String, state: State<'_, AppState>) -> Result<LoadedFileResponse, String> {
    let df = tauri::async_runtime::spawn_blocking(move || decode_df_portable(&b64, &name))
        .await.map_err(|e| e.to_string())??;
    let meta = df.build_meta(false, false);
    state.store.lock().map_err(|_| "State lock poisoned")?.set_new(df);
    Ok(LoadedFileResponse { view_mode: "tabular".into(), dataset: Some(meta), graph: None, map: None, text_doc: None, image_doc: None })
}

#[tauri::command]
pub async fn replay_transforms_cmd(transforms: Vec<TransformRequest>, state: State<'_, AppState>) -> Result<DatasetMeta, String> {
    let df_arc = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    let (final_df, applied) = tauri::async_runtime::spawn_blocking(move || {
        let mut cur = (*df_arc).clone();
        let mut ok_log = Vec::new();
        for t in transforms {
            if let Ok((next, _)) = apply_transform(&cur, &t) {
                cur = next;
                ok_log.push(t);
            }
        }
        (cur, ok_log)
    }).await.map_err(|e| e.to_string())?;

    let (arc, u, m) = {
        let mut store = state.store.lock().map_err(|_| "State lock poisoned")?;
        if !applied.is_empty() {
            store.push_and_replace(final_df);
            store.transform_log.extend(applied);
        }
        let (u, m) = store.flags();
        (store.current_arc()?, u, m)
    };
    tauri::async_runtime::spawn_blocking(move || arc.build_meta(u, m)).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_startup_file_cmd() -> Option<String> {
    std::env::args().skip(1).find(|arg| !arg.starts_with('-') && PathBuf::from(arg).is_file())
}
