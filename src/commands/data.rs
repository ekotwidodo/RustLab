//! Async Tauri commands for table queries, Pandas analytics, transforms, and data exports.

use crate::agent::{answer_data_question, AgentResponse};
use crate::analysis::{
    compute_chart_data, compute_correlation, compute_summary, run_crosstab, run_group_by,
    run_pivot_table, ChartRequest, ChartResponse, CorrelationResult, CrosstabRequest,
    CrosstabResult, DatasetSummary, GroupByRequest, PivotRequest, TableResult,
};
use crate::dataframe::{DatasetMeta, FilterCondition, QueryRequest, QueryResponse};
use crate::loader::{export_table_csv, export_to_file};
use crate::state::AppState;
use crate::transform::{apply_transform as run_transform, TransformRequest, TransformResult};
use std::sync::Arc;
use tauri::State;

#[tauri::command]
pub async fn get_dataset_meta(state: State<'_, AppState>) -> Result<DatasetMeta, String> {
    let (df, u, m) = {
        let store = state.store.lock().map_err(|_| "State lock poisoned")?;
        let (u, m) = store.flags();
        (store.current_arc()?, u, m)
    };
    tauri::async_runtime::spawn_blocking(move || df.build_meta(u, m)).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn query_table(req: QueryRequest, state: State<'_, AppState>) -> Result<QueryResponse, String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    tauri::async_runtime::spawn_blocking(move || df.query(&req)).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_summary(
    search: Option<String>, filters: Vec<FilterCondition>, filter_logic: Option<String>, state: State<'_, AppState>,
) -> Result<DatasetSummary, String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    tauri::async_runtime::spawn_blocking(move || {
        let idx = df.filter_indices(search.as_deref(), &filters, filter_logic.as_deref());
        compute_summary(&df, &idx)
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn run_groupby_cmd(
    req: GroupByRequest, search: Option<String>, filters: Vec<FilterCondition>, filter_logic: Option<String>, state: State<'_, AppState>,
) -> Result<TableResult, String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    tauri::async_runtime::spawn_blocking(move || {
        let idx = df.filter_indices(search.as_deref(), &filters, filter_logic.as_deref());
        run_group_by(&df, &idx, &req)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn run_pivot_cmd(
    req: PivotRequest, search: Option<String>, filters: Vec<FilterCondition>, filter_logic: Option<String>, state: State<'_, AppState>,
) -> Result<TableResult, String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    tauri::async_runtime::spawn_blocking(move || {
        let idx = df.filter_indices(search.as_deref(), &filters, filter_logic.as_deref());
        run_pivot_table(&df, &idx, &req)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn run_crosstab_cmd(
    req: CrosstabRequest, search: Option<String>, filters: Vec<FilterCondition>, filter_logic: Option<String>, state: State<'_, AppState>,
) -> Result<CrosstabResult, String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    tauri::async_runtime::spawn_blocking(move || {
        let idx = df.filter_indices(search.as_deref(), &filters, filter_logic.as_deref());
        run_crosstab(&df, &idx, &req)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn get_correlation(
    search: Option<String>, filters: Vec<FilterCondition>, filter_logic: Option<String>, state: State<'_, AppState>,
) -> Result<CorrelationResult, String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    tauri::async_runtime::spawn_blocking(move || {
        let idx = df.filter_indices(search.as_deref(), &filters, filter_logic.as_deref());
        compute_correlation(&df, &idx)
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_chart_data(
    req: ChartRequest, search: Option<String>, filters: Vec<FilterCondition>, filter_logic: Option<String>, state: State<'_, AppState>,
) -> Result<ChartResponse, String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    tauri::async_runtime::spawn_blocking(move || {
        let idx = df.filter_indices(search.as_deref(), &filters, filter_logic.as_deref());
        compute_chart_data(&df, &idx, &req)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn apply_transform_cmd(req: TransformRequest, state: State<'_, AppState>) -> Result<(DatasetMeta, TransformResult), String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    let req_clone = req.clone();
    let (next_df, res) = tauri::async_runtime::spawn_blocking(move || run_transform(&df, &req_clone))
        .await.map_err(|e| e.to_string())??;
    let (arc, u, m) = {
        let mut store = state.store.lock().map_err(|_| "State lock poisoned")?;
        store.push_and_replace(next_df);
        store.transform_log.push(req);
        let (u, m) = store.flags();
        (store.current_arc()?, u, m)
    };
    let meta = tauri::async_runtime::spawn_blocking(move || arc.build_meta(u, m)).await.map_err(|e| e.to_string())?;
    Ok((meta, res))
}

#[tauri::command]
pub async fn undo_transform(state: State<'_, AppState>) -> Result<DatasetMeta, String> {
    let (arc, u, m) = {
        let mut store = state.store.lock().map_err(|_| "State lock poisoned")?;
        let prev = store.history.pop().ok_or_else(|| "Nothing to undo.".to_string())?;
        store.transform_log.pop();
        store.current = Some(prev);
        let (u, m) = store.flags();
        (store.current_arc()?, u, m)
    };
    tauri::async_runtime::spawn_blocking(move || arc.build_meta(u, m)).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn reset_dataset(state: State<'_, AppState>) -> Result<DatasetMeta, String> {
    let arc = {
        let mut store = state.store.lock().map_err(|_| "State lock poisoned")?;
        let orig = store.original.as_ref().map(Arc::clone).ok_or_else(|| "No dataset loaded.".to_string())?;
        store.current = Some(Arc::clone(&orig));
        store.history.clear();
        store.transform_log.clear();
        orig
    };
    tauri::async_runtime::spawn_blocking(move || arc.build_meta(false, false)).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn export_data_dialog(
    search: Option<String>, filters: Vec<FilterCondition>, filter_logic: Option<String>, state: State<'_, AppState>,
) -> Result<Option<String>, String> {
    let picked = tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new()
            .set_title("Export Filtered Data — RustLab")
            .set_file_name("export.xlsx")
            .add_filter("Excel Workbook (*.xlsx)", &["xlsx"])
            .add_filter("CSV (*.csv)", &["csv"])
            .add_filter("JSON (*.json)", &["json"])
            .add_filter("TSV (*.tsv)", &["tsv"])
            .add_filter("Markdown Table (*.md)", &["md"])
            .save_file()
    }).await.map_err(|e| e.to_string())?;
    let Some(path) = picked else { return Ok(None); };
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    let msg = tauri::async_runtime::spawn_blocking(move || {
        let idx = df.filter_indices(search.as_deref(), &filters, filter_logic.as_deref());
        let n = export_to_file(&df, &idx, &path)?;
        Ok::<String, String>(format!("Exported {} row(s) to {}", n, path.display()))
    }).await.map_err(|e| e.to_string())??;
    Ok(Some(msg))
}

#[tauri::command]
pub async fn export_table_dialog(headers: Vec<String>, rows: Vec<Vec<String>>) -> Result<Option<String>, String> {
    let picked = tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new()
            .set_title("Export Analysis Table — RustLab")
            .set_file_name("analysis_result.xlsx")
            .add_filter("Excel Workbook (*.xlsx)", &["xlsx"])
            .add_filter("CSV (*.csv)", &["csv"])
            .add_filter("JSON (*.json)", &["json"])
            .add_filter("TSV (*.tsv)", &["tsv"])
            .add_filter("Markdown Table (*.md)", &["md"])
            .save_file()
    }).await.map_err(|e| e.to_string())?;
    let Some(path) = picked else { return Ok(None); };
    let msg = tauri::async_runtime::spawn_blocking(move || {
        let n = export_table_csv(&headers, &rows, &path)?;
        Ok::<String, String>(format!("Exported {} row(s) to {}", n, path.display()))
    }).await.map_err(|e| e.to_string())??;
    Ok(Some(msg))
}

#[tauri::command]
pub async fn ask_data_agent(
    prompt: String, search: Option<String>, filters: Vec<FilterCondition>, filter_logic: Option<String>, state: State<'_, AppState>,
) -> Result<AgentResponse, String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    tauri::async_runtime::spawn_blocking(move || {
        let idx = df.filter_indices(search.as_deref(), &filters, filter_logic.as_deref());
        answer_data_question(&df, &idx, &prompt)
    }).await.map_err(|e| e.to_string())
}
