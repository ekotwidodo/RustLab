//! Tauri IPC commands for v0.2 features: Time-Series, K-Means Clustering, Local SQL Console,
//! Inline Cell Editing, Printable HTML Report Export, and CSV/Excel Join-to-GeoJSON Map.

use crate::analysis::{
    export_html_report, run_kmeans, run_sql_query, run_timeseries, KMeansRequest, TableResult,
    TimeSeriesRequest,
};
use crate::dataframe::{parse_cell, DatasetMeta, FilterCondition};
use crate::formats::MapPayload;
use crate::loader::{load_file_streaming, LoadOptions};
use crate::state::AppState;
use crate::transform::{merge_dataframes, MergeRequest};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use tauri::State;

#[tauri::command]
pub async fn run_timeseries_cmd(
    req: TimeSeriesRequest, search: Option<String>, filters: Vec<FilterCondition>, filter_logic: Option<String>, state: State<'_, AppState>,
) -> Result<TableResult, String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    tauri::async_runtime::spawn_blocking(move || {
        let idx = df.filter_indices(search.as_deref(), &filters, filter_logic.as_deref());
        run_timeseries(&df, &idx, &req)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn run_kmeans_cmd(req: KMeansRequest, state: State<'_, AppState>) -> Result<(DatasetMeta, TableResult), String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    let (next_df, summary) = tauri::async_runtime::spawn_blocking(move || run_kmeans(&df, &req))
        .await.map_err(|e| e.to_string())??;
    let (arc, u, m) = {
        let mut store = state.store.lock().map_err(|_| "State lock poisoned")?;
        store.push_and_replace(next_df);
        let (u, m) = store.flags();
        (store.current_arc()?, u, m)
    };
    let meta = tauri::async_runtime::spawn_blocking(move || arc.build_meta(u, m)).await.map_err(|e| e.to_string())?;
    Ok((meta, summary))
}

#[tauri::command]
pub async fn run_sql_cmd(query: String, state: State<'_, AppState>) -> Result<TableResult, String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    tauri::async_runtime::spawn_blocking(move || run_sql_query(&df, &query))
        .await.map_err(|e| e.to_string())?
}

/// Inline cell edit by 1-based row number and column name (pushed to Undo stack).
#[tauri::command]
pub async fn edit_cell_cmd(row_number: usize, col_name: String, new_value: String, state: State<'_, AppState>) -> Result<DatasetMeta, String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    let next_df = tauri::async_runtime::spawn_blocking(move || {
        if row_number == 0 || row_number > df.rows.len() {
            return Err("Nomor baris di luar jangkauan.".to_string());
        }
        let ci = df.col_index(&col_name).ok_or_else(|| format!("Kolom '{}' tidak ditemukan.", col_name))?;
        let mut next = (*df).clone();
        next.rows[row_number - 1][ci] = parse_cell(&new_value, next.dtypes[ci]);
        Ok::<_, String>(next)
    }).await.map_err(|e| e.to_string())??;

    let (arc, u, m) = {
        let mut store = state.store.lock().map_err(|_| "State lock poisoned")?;
        store.push_and_replace(next_df);
        let (u, m) = store.flags();
        (store.current_arc()?, u, m)
    };
    tauri::async_runtime::spawn_blocking(move || arc.build_meta(u, m)).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn export_report_html_dialog(
    search: Option<String>, filters: Vec<FilterCondition>, filter_logic: Option<String>, state: State<'_, AppState>,
) -> Result<Option<String>, String> {
    let picked = tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new()
            .set_title("Simpan Laporan Analisis HTML (Siap Cetak PDF) — RustLab")
            .set_file_name("rustlab_report.html")
            .add_filter("HTML Report (*.html)", &["html"])
            .save_file()
    }).await.map_err(|e| e.to_string())?;
    let Some(path) = picked else { return Ok(None); };
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    let msg = tauri::async_runtime::spawn_blocking(move || {
        let idx = df.filter_indices(search.as_deref(), &filters, filter_logic.as_deref());
        export_html_report(&df, &idx, &path)
    }).await.map_err(|e| e.to_string())??;
    Ok(Some(msg))
}

/// Join an external CSV/Excel/JSON table directly onto GeoJSON features + active DataFrame.
#[tauri::command]
pub async fn join_table_to_map_cmd(
    right_path: String, left_key: String, right_key: String, mut map_payload: MapPayload, state: State<'_, AppState>,
) -> Result<(DatasetMeta, MapPayload, String), String> {
    let left_df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    let (next_df, next_map, msg) = tauri::async_runtime::spawn_blocking(move || {
        let right_df = load_file_streaming(&PathBuf::from(&right_path), LoadOptions::default(), &AtomicBool::new(false), |_| {})?;
        let r_idx = right_df.col_index(&right_key).ok_or_else(|| format!("Kolom '{}' tidak ditemukan di file tabel.", right_key))?;

        let mut lookup: HashMap<String, usize> = HashMap::new();
        for (ri, row) in right_df.rows.iter().enumerate() {
            let k = row[r_idx].to_display_string().trim().to_ascii_lowercase();
            if !k.is_empty() { lookup.entry(k).or_insert(ri); }
        }

        let mut matched = 0usize;
        let mut added_keys = Vec::new();
        for (ci, h) in right_df.headers.iter().enumerate() {
            if ci != r_idx && !map_payload.property_keys.contains(h) {
                map_payload.property_keys.push(h.clone());
                added_keys.push(h.clone());
            }
        }
        for feat in &mut map_payload.features {
            let k = feat.properties.get(&left_key).map(|s| s.trim().to_ascii_lowercase()).unwrap_or_default();
            if let Some(&ri) = lookup.get(&k) {
                matched += 1;
                for (ci, h) in right_df.headers.iter().enumerate() {
                    if ci != r_idx {
                        feat.properties.insert(h.clone(), right_df.rows[ri][ci].to_display_string());
                    }
                }
            }
        }

        let (joined_df, _) = merge_dataframes(&left_df, &right_df, &MergeRequest {
            mode: "left".into(), right_path, left_key: Some(left_key), right_key: Some(right_key),
        })?;
        let msg = format!("Berhasil menggabungkan {} fitur peta dengan '{}' (+{} atribut baru).", matched, right_df.source_name, added_keys.len());
        Ok::<_, String>((joined_df, map_payload, msg))
    }).await.map_err(|e| e.to_string())??;

    let (arc, u, m) = {
        let mut store = state.store.lock().map_err(|_| "State lock poisoned")?;
        store.push_and_replace(next_df);
        let (u, m) = store.flags();
        (store.current_arc()?, u, m)
    };
    let meta = tauri::async_runtime::spawn_blocking(move || arc.build_meta(u, m)).await.map_err(|e| e.to_string())?;
    Ok((meta, next_map, msg))
}
