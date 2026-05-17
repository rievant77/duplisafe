use std::path::Path;
use std::sync::Arc;

use tauri::{AppHandle, State};
use uuid::Uuid;

use crate::db;
use crate::models::*;
use crate::scanner::{self, ScanState};

pub struct AppState {
    pub scan_state: Arc<ScanState>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            scan_state: Arc::new(ScanState::new()),
        }
    }
}

#[tauri::command]
pub async fn start_scan(config: ScanConfig, state: State<'_, AppState>, app: AppHandle) -> Result<(), String> {
    let scan_state = state.scan_state.clone();
    std::thread::spawn(move || {
        scanner::run_scan(config, scan_state, app);
    });
    Ok(())
}

#[tauri::command]
pub async fn pause_scan(state: State<'_, AppState>) -> Result<(), String> {
    state.scan_state.is_paused.store(true, std::sync::atomic::Ordering::SeqCst);
    Ok(())
}

#[tauri::command]
pub async fn resume_scan(state: State<'_, AppState>) -> Result<(), String> {
    state.scan_state.is_paused.store(false, std::sync::atomic::Ordering::SeqCst);
    Ok(())
}

#[tauri::command]
pub async fn cancel_scan(state: State<'_, AppState>) -> Result<(), String> {
    state.scan_state.is_cancelled.store(true, std::sync::atomic::Ordering::SeqCst);
    state.scan_state.is_paused.store(false, std::sync::atomic::Ordering::SeqCst);
    Ok(())
}

#[tauri::command]
pub async fn get_scan_results(state: State<'_, AppState>) -> Result<Vec<DuplicateGroup>, String> {
    Ok(state.scan_state.results.lock().clone())
}

#[tauri::command]
pub async fn delete_to_recycle_bin(paths: Vec<String>) -> Result<Vec<ActionLog>, String> {
    let mut logs = Vec::new();
    for path_str in paths {
        let log = delete_file_to_bin(&path_str);
        db::log_action(&log);
        logs.push(log);
    }
    Ok(logs)
}

fn delete_file_to_bin(path_str: &str) -> ActionLog {
    let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows::Win32::UI::Shell::{FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_SILENT, FO_DELETE, SHFILEOPSTRUCTW, SHFileOperationW};

        let wide_path: Vec<u16> = std::ffi::OsStr::new(path_str)
            .encode_wide()
            .chain(std::iter::once(0))
            .chain(std::iter::once(0))
            .collect();

        let flags = FOF_ALLOWUNDO.0 as u16 | FOF_NOCONFIRMATION.0 as u16 | FOF_SILENT.0 as u16;
        let mut op = SHFILEOPSTRUCTW {
            wFunc: FO_DELETE,
            pFrom: windows::core::PCWSTR(wide_path.as_ptr()),
            fFlags: flags,
            ..Default::default()
        };

        let result = unsafe { SHFileOperationW(&mut op) };
        if result == 0 {
            ActionLog {
                id: Uuid::new_v4().to_string(),
                action_type: "Recycle".into(),
                file_path: path_str.to_string(),
                destination_path: None,
                status: "Success".into(),
                error_message: None,
                created_at: now,
            }
        } else {
            ActionLog {
                id: Uuid::new_v4().to_string(),
                action_type: "Recycle".into(),
                file_path: path_str.to_string(),
                destination_path: None,
                status: "Failed".into(),
                error_message: Some(format!("SHFileOperation error: {}", result)),
                created_at: now,
            }
        }
    }

    #[cfg(not(windows))]
    {
        ActionLog {
            id: Uuid::new_v4().to_string(),
            action_type: "Recycle".into(),
            file_path: path_str.to_string(),
            destination_path: None,
            status: "Failed".into(),
            error_message: Some("Recycle bin only supported on Windows".into()),
            created_at: now,
        }
    }
}

#[tauri::command]
pub async fn move_to_folder(paths: Vec<String>, destination: String, keep_structure: bool) -> Result<Vec<ActionLog>, String> {
    let mut logs = Vec::new();
    let dest_path = Path::new(&destination);
    std::fs::create_dir_all(dest_path).map_err(|e| e.to_string())?;

    for path_str in paths {
        let log = move_file(&path_str, dest_path, keep_structure);
        db::log_action(&log);
        logs.push(log);
    }
    Ok(logs)
}

fn move_file(path_str: &str, dest_dir: &Path, keep_structure: bool) -> ActionLog {
    let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let source = Path::new(path_str);

    let target = if keep_structure {
        // Preserve folder structure relative to drive root
        let relative = source.strip_prefix(source.ancestors().last().unwrap_or(source)).unwrap_or(source);
        dest_dir.join(relative)
    } else {
        dest_dir.join(source.file_name().unwrap_or_default())
    };

    // Handle name collision
    let final_target = resolve_name_conflict(&target);

    if let Some(parent) = final_target.parent() {
        std::fs::create_dir_all(parent).ok();
    }

    match std::fs::rename(source, &final_target) {
        Ok(_) => ActionLog {
            id: Uuid::new_v4().to_string(),
            action_type: "Move".into(),
            file_path: path_str.to_string(),
            destination_path: Some(final_target.to_string_lossy().to_string()),
            status: "Success".into(),
            error_message: None,
            created_at: now,
        },
        Err(e) => {
            // Try copy + delete if rename fails (cross-drive)
            match std::fs::copy(source, &final_target) {
                Ok(_) => {
                    std::fs::remove_file(source).ok();
                    ActionLog {
                        id: Uuid::new_v4().to_string(),
                        action_type: "Move".into(),
                        file_path: path_str.to_string(),
                        destination_path: Some(final_target.to_string_lossy().to_string()),
                        status: "Success".into(),
                        error_message: None,
                        created_at: now,
                    }
                }
                Err(_) => ActionLog {
                    id: Uuid::new_v4().to_string(),
                    action_type: "Move".into(),
                    file_path: path_str.to_string(),
                    destination_path: Some(final_target.to_string_lossy().to_string()),
                    status: "Failed".into(),
                    error_message: Some(e.to_string()),
                    created_at: now,
                },
            }
        }
    }
}

fn resolve_name_conflict(path: &Path) -> std::path::PathBuf {
    if !path.exists() {
        return path.to_path_buf();
    }
    let stem = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
    let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let parent = path.parent().unwrap_or(path);

    for i in 1..1000 {
        let new_name = format!("{}_{}{}", stem, i, ext);
        let new_path = parent.join(new_name);
        if !new_path.exists() {
            return new_path;
        }
    }
    path.to_path_buf()
}

#[tauri::command]
pub async fn export_csv(groups: Vec<DuplicateGroup>, output_path: String) -> Result<(), String> {
    let mut wtr = csv::Writer::from_path(&output_path).map_err(|e| e.to_string())?;
    wtr.write_record(["Group", "Hash", "File Name", "Full Path", "Size (bytes)", "Type", "Modified"]).map_err(|e| e.to_string())?;

    for group in &groups {
        for item in &group.items {
            wtr.write_record([
                &group.id,
                &group.hash[..8],
                &item.name,
                &item.full_path,
                &item.size.to_string(),
                &item.file_type,
                &item.modified_at,
            ]).map_err(|e| e.to_string())?;
        }
    }
    wtr.flush().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn export_json(groups: Vec<DuplicateGroup>, output_path: String) -> Result<(), String> {
    let json = serde_json::to_string_pretty(&groups).map_err(|e| e.to_string())?;
    std::fs::write(&output_path, json).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn get_settings() -> Result<AppSettings, String> {
    Ok(db::get_settings())
}

#[tauri::command]
pub async fn save_settings(settings: AppSettings) -> Result<(), String> {
    db::save_settings(&settings);
    Ok(())
}


#[tauri::command]
pub async fn get_action_logs() -> Result<Vec<ActionLog>, String> {
    Ok(db::get_action_logs())
}

#[tauri::command]
pub async fn read_file_preview(path: String) -> Result<String, String> {
    let p = Path::new(&path);
    let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();

    match ext.as_str() {
        "txt" | "csv" | "log" | "md" | "json" | "xml" | "html" | "rtf" => {
            // Read first 10KB of text files
            let content = std::fs::read_to_string(&path).unwrap_or_default();
            Ok(content.chars().take(10000).collect())
        }
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" => {
            // Return base64 encoded image
            let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
            let b64 = base64_encode(&bytes);
            let mime = match ext.as_str() {
                "jpg" | "jpeg" => "image/jpeg",
                "png" => "image/png",
                "gif" => "image/gif",
                "webp" => "image/webp",
                "bmp" => "image/bmp",
                _ => "image/png",
            };
            Ok(format!("data:{};base64,{}", mime, b64))
        }
        _ => Err("Preview not supported for this file type".into()),
    }
}

fn base64_encode(data: &[u8]) -> String {
    use std::fmt::Write;
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::with_capacity(data.len() * 4 / 3 + 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        result.push(CHARS[((triple >> 18) & 0x3F) as usize] as char);
        result.push(CHARS[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 { result.push(CHARS[((triple >> 6) & 0x3F) as usize] as char); } else { result.push('='); }
        if chunk.len() > 2 { result.push(CHARS[(triple & 0x3F) as usize] as char); } else { result.push('='); }
    }
    result
}
