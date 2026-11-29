//! Tauri IPC commands for End-to-End Workflows & Multi-Engine Web Crawling.

use crate::crawler::{check_crawl_engines, run_crawl_to_dataframe, CrawlEngineStatus, CrawlRequest};
use crate::dataframe::DatasetMeta;
use crate::state::AppState;
use serde::Serialize;
use tauri::State;

#[derive(Debug, Clone, Serialize)]
pub struct CrawlCmdResponse {
    pub meta: DatasetMeta,
    pub message: String,
}

#[tauri::command]
pub async fn check_crawl_engines_cmd() -> Result<CrawlEngineStatus, String> {
    tauri::async_runtime::spawn_blocking(check_crawl_engines)
        .await
        .map_err(|e| format!("Engine check panic: {}", e))
}

#[tauri::command]
pub async fn run_crawl_cmd(req: CrawlRequest, state: State<'_, AppState>) -> Result<CrawlCmdResponse, String> {
    let (df, message) = tauri::async_runtime::spawn_blocking(move || run_crawl_to_dataframe(&req))
        .await
        .map_err(|e| format!("Crawler panic: {}", e))??;
    let meta = df.build_meta(false, false);
    let mut store = state.store.lock().map_err(|e| e.to_string())?;
    store.set_new(df);
    Ok(CrawlCmdResponse { meta, message })
}

#[tauri::command]
pub async fn save_workflow_dialog_cmd(name: String, json_content: String) -> Result<Option<String>, String> {
    let default_name = format!("{}.rlwf.json", name.trim().replace(' ', "_"));
    let path = tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new()
            .set_title("Save RustLab Workflow")
            .set_file_name(&default_name)
            .add_filter("RustLab Workflow", &["rlwf.json", "json"])
            .save_file()
    })
    .await
    .map_err(|e| e.to_string())?;
    if let Some(p) = path {
        std::fs::write(&p, json_content).map_err(|e| format!("Gagal menyimpan workflow: {}", e))?;
        Ok(Some(p.to_string_lossy().to_string()))
    } else {
        Ok(None)
    }
}

#[tauri::command]
pub async fn open_workflow_dialog_cmd() -> Result<Option<(String, String)>, String> {
    let path = tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new()
            .set_title("Open RustLab Workflow (.rlwf.json)")
            .add_filter("RustLab Workflow", &["rlwf.json", "json"])
            .pick_file()
    })
    .await
    .map_err(|e| e.to_string())?;
    if let Some(p) = path {
        let content = std::fs::read_to_string(&p).map_err(|e| format!("Gagal membaca workflow: {}", e))?;
        Ok(Some((p.to_string_lossy().to_string(), content)))
    } else {
        Ok(None)
    }
}
