//! Tauri IPC commands for Data Engineering ETL, Pareto/ABC Analysis, Logistic Regression, and PCA.

use crate::analysis::{
    run_logistic_regression, run_pareto, run_pca, LogRegRequest, MlResult, ParetoRequest,
    PcaRequest, TableResult,
};
use crate::dataframe::{DatasetMeta, FilterCondition};
use crate::state::AppState;
use crate::transform::{run_engineering_op, EngineeringRequest, TransformResult};
use tauri::State;

#[tauri::command]
pub async fn run_engineering_cmd(req: EngineeringRequest, state: State<'_, AppState>) -> Result<(DatasetMeta, TransformResult), String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    let (next_df, res) = tauri::async_runtime::spawn_blocking(move || run_engineering_op(&df, &req))
        .await.map_err(|e| e.to_string())??;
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
pub async fn run_pareto_cmd(
    req: ParetoRequest, search: Option<String>, filters: Vec<FilterCondition>, filter_logic: Option<String>, state: State<'_, AppState>,
) -> Result<TableResult, String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    tauri::async_runtime::spawn_blocking(move || {
        let idx = df.filter_indices(search.as_deref(), &filters, filter_logic.as_deref());
        run_pareto(&df, &idx, &req)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn run_logreg_cmd(req: LogRegRequest, state: State<'_, AppState>) -> Result<(DatasetMeta, MlResult), String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    let (next_df, res) = tauri::async_runtime::spawn_blocking(move || run_logistic_regression(&df, &req))
        .await.map_err(|e| e.to_string())??;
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
pub async fn run_pca_cmd(req: PcaRequest, state: State<'_, AppState>) -> Result<(DatasetMeta, MlResult), String> {
    let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
    let (next_df, res) = tauri::async_runtime::spawn_blocking(move || run_pca(&df, &req))
        .await.map_err(|e| e.to_string())??;
    let (arc, u, m) = {
        let mut store = state.store.lock().map_err(|_| "State lock poisoned")?;
        store.push_and_replace(next_df);
        let (u, m) = store.flags();
        (store.current_arc()?, u, m)
    };
    let meta = tauri::async_runtime::spawn_blocking(move || arc.build_meta(u, m)).await.map_err(|e| e.to_string())?;
    Ok((meta, res))
}
