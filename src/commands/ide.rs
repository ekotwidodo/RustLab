//! Cross-platform IDE backend commands: Folder Explorer, Script Read/Save,
//! and Script Runner (built-in SQL on active DataFrame + local Python/R/Node).

use crate::analysis::{run_sql_query, TableResult};
use crate::state::AppState;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;
use tauri::State;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[derive(Debug, Clone, Serialize)]
pub struct DirEntryItem {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub ext: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct FolderPayload {
    pub path: String,
    pub name: String,
    pub entries: Vec<DirEntryItem>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScriptRunResult {
    pub ok: bool,
    pub language: String,
    pub stdout: String,
    pub stderr: String,
    pub duration_ms: u128,
    pub table: Option<TableResult>,
}

fn read_dir_sorted(dir: &Path) -> Result<Vec<DirEntryItem>, String> {
    let rd = fs::read_dir(dir).map_err(|e| format!("Gagal membaca folder: {}", e))?;
    let mut items = Vec::new();
    for entry in rd.flatten() {
        let p = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || matches!(name.as_str(), "target" | "node_modules" | "__pycache__") {
            continue;
        }
        let meta = entry.metadata().ok();
        let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
        let ext = if is_dir { String::new() } else {
            p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase()
        };
        items.push(DirEntryItem {
            name, path: p.to_string_lossy().to_string(), is_dir, ext,
            size_bytes: meta.map(|m| m.len()).unwrap_or(0),
        });
    }
    items.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    items.truncate(400);
    Ok(items)
}

#[tauri::command]
pub async fn pick_folder_dialog() -> Result<Option<FolderPayload>, String> {
    let picked = tauri::async_runtime::spawn_blocking(|| {
        rfd::FileDialog::new().set_title("Buka Folder Workspace — RustLab IDE").pick_folder()
    }).await.map_err(|e| e.to_string())?;
    let Some(path) = picked else { return Ok(None); };
    let entries = tauri::async_runtime::spawn_blocking({
        let p = path.clone();
        move || read_dir_sorted(&p)
    }).await.map_err(|e| e.to_string())??;
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("Workspace").to_string();
    Ok(Some(FolderPayload { path: path.to_string_lossy().to_string(), name, entries }))
}

#[tauri::command]
pub async fn list_dir_entries(path: String) -> Result<Vec<DirEntryItem>, String> {
    tauri::async_runtime::spawn_blocking(move || read_dir_sorted(&PathBuf::from(path)))
        .await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn read_script_file(path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let meta = fs::metadata(&path).map_err(|e| format!("File tidak ditemukan: {}", e))?;
        if meta.len() > 2 * 1024 * 1024 {
            return Err("File teks terlalu besar untuk editor (> 2 MB).".to_string());
        }
        fs::read_to_string(&path).map_err(|e| format!("Gagal membaca file: {}", e))
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn save_script_file(path: Option<String>, content: String, default_name: Option<String>) -> Result<Option<String>, String> {
    let target = if let Some(p) = path.filter(|s| !s.trim().is_empty()) {
        PathBuf::from(p)
    } else {
        let fname = default_name.unwrap_or_else(|| "script.sql".into());
        let picked = tauri::async_runtime::spawn_blocking(move || {
            rfd::FileDialog::new().set_title("Simpan Skrip — RustLab IDE")
                .set_file_name(&fname)
                .add_filter("Script Files", &["sql", "py", "r", "R", "js", "md", "txt", "json"])
                .add_filter("All Files", &["*"])
                .save_file()
        }).await.map_err(|e| e.to_string())?;
        let Some(p) = picked else { return Ok(None); };
        p
    };
    let out = target.to_string_lossy().to_string();
    tauri::async_runtime::spawn_blocking(move || {
        fs::write(&target, content).map_err(|e| format!("Gagal menyimpan skrip: {}", e))
    }).await.map_err(|e| e.to_string())??;
    Ok(Some(out))
}

fn spawn_local_script(cmds: &[&str], ext: &str, code: &str, cwd: Option<&str>) -> Result<(bool, String, String), String> {
    let tmp = std::env::temp_dir().join(format!("rustlab_run_{}.{}", std::process::id(), ext));
    fs::write(&tmp, code).map_err(|e| format!("Gagal menulis skrip sementara: {}", e))?;
    let mut last_err = String::new();
    for &bin in cmds {
        let mut c = Command::new(bin);
        c.arg(&tmp);
        if let Some(dir) = cwd.filter(|s| !s.is_empty()) { c.current_dir(dir); }
        #[cfg(target_os = "windows")]
        c.creation_flags(0x08000000); // CREATE_NO_WINDOW
        match c.output() {
            Ok(out) => {
                let _ = fs::remove_file(&tmp);
                return Ok((
                    out.status.success(),
                    String::from_utf8_lossy(&out.stdout).to_string(),
                    String::from_utf8_lossy(&out.stderr).to_string(),
                ));
            }
            Err(e) => { last_err = format!("'{}' tidak ditemukan ({})", bin, e); }
        }
    }
    let _ = fs::remove_file(&tmp);
    Err(format!("Runtime tidak ditemukan di sistem ini. {}. Pastikan runtime terpasang di PATH.", last_err))
}

#[tauri::command]
pub async fn run_script_cmd(
    language: String, code: String, cwd: Option<String>, state: State<'_, AppState>,
) -> Result<ScriptRunResult, String> {
    let t0 = Instant::now();
    let lang = language.to_lowercase();
    if lang == "sql" {
        let df = state.store.lock().map_err(|_| "State lock poisoned")?.current_arc()?;
        let res = tauri::async_runtime::spawn_blocking(move || run_sql_query(&df, &code))
            .await.map_err(|e| e.to_string())?;
        return Ok(match res {
            Ok(tbl) => ScriptRunResult {
                ok: true, language: "sql".into(),
                stdout: format!("Query berhasil: {} baris × {} kolom.", tbl.row_count, tbl.headers.len()),
                stderr: String::new(), duration_ms: t0.elapsed().as_millis(), table: Some(tbl),
            },
            Err(e) => ScriptRunResult { ok: false, language: "sql".into(), stdout: String::new(), stderr: e, duration_ms: t0.elapsed().as_millis(), table: None },
        });
    }

    let (bins, ext): (&[&str], &str) = match lang.as_str() {
        "python" | "py" => (&["python", "python3"], "py"),
        "r" => (&["Rscript", "Rscript.exe"], "R"),
        "js" | "javascript" => (&["node"], "js"),
        _ => return Err(format!("Bahasa '{}' belum mendukung eksekusi langsung (dukung: sql, python, r, js).", language)),
    };
    let (ok, stdout, stderr) = tauri::async_runtime::spawn_blocking(move || {
        spawn_local_script(bins, ext, &code, cwd.as_deref())
    }).await.map_err(|e| e.to_string())??;

    Ok(ScriptRunResult { ok, language: lang, stdout, stderr, duration_ms: t0.elapsed().as_millis(), table: None })
}
