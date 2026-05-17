use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use parking_lot::Mutex;
use rayon::prelude::*;
use tauri::{AppHandle, Emitter};
use uuid::Uuid;
use walkdir::WalkDir;

use crate::models::*;

pub struct ScanState {
    pub is_running: AtomicBool,
    pub is_paused: AtomicBool,
    pub is_cancelled: AtomicBool,
    pub files_processed: AtomicU64,
    pub results: Mutex<Vec<DuplicateGroup>>,
}

impl ScanState {
    pub fn new() -> Self {
        Self {
            is_running: AtomicBool::new(false),
            is_paused: AtomicBool::new(false),
            is_cancelled: AtomicBool::new(false),
            files_processed: AtomicU64::new(0),
            results: Mutex::new(Vec::new()),
        }
    }

    pub fn reset(&self) {
        self.is_running.store(false, Ordering::SeqCst);
        self.is_paused.store(false, Ordering::SeqCst);
        self.is_cancelled.store(false, Ordering::SeqCst);
        self.files_processed.store(0, Ordering::SeqCst);
        self.results.lock().clear();
    }
}

fn is_protected_path(path: &Path) -> bool {
    let path_str = path.to_string_lossy().to_lowercase();
    for dir in PROTECTED_DIRS {
        if path_str.starts_with(&dir.to_lowercase()) {
            return true;
        }
    }
    // Also check AppData
    if path_str.contains(r"\appdata\") {
        return true;
    }
    false
}

fn get_file_type(ext: &str) -> String {
    let ext_lower = ext.to_lowercase();
    for (category, extensions) in FILE_CATEGORIES {
        if extensions.contains(&ext_lower.as_str()) {
            return category.to_string();
        }
    }
    "other".to_string()
}

fn matches_filter(ext: &str, config: &ScanConfig) -> bool {
    if config.file_categories.is_empty() || config.file_categories.contains(&"all".to_string()) {
        return true;
    }
    if !config.custom_extensions.is_empty() {
        return config.custom_extensions.iter().any(|e| e.to_lowercase() == ext.to_lowercase());
    }
    let ext_lower = ext.to_lowercase();
    for cat in &config.file_categories {
        if let Some((_, extensions)) = FILE_CATEGORIES.iter().find(|(name, _)| *name == cat.as_str()) {
            if extensions.contains(&ext_lower.as_str()) {
                return true;
            }
        }
    }
    false
}

fn collect_files(config: &ScanConfig, state: &Arc<ScanState>, app: &AppHandle) -> Vec<PathBuf> {
    let mut files = Vec::new();

    for folder in &config.folders {
        if state.is_cancelled.load(Ordering::SeqCst) {
            break;
        }
        for entry in WalkDir::new(folder).follow_links(false).into_iter().filter_map(|e| e.ok()) {
            if state.is_cancelled.load(Ordering::SeqCst) {
                break;
            }
            while state.is_paused.load(Ordering::SeqCst) {
                std::thread::sleep(std::time::Duration::from_millis(100));
                if state.is_cancelled.load(Ordering::SeqCst) {
                    return files;
                }
            }

            let path = entry.path();
            if is_protected_path(path) {
                continue;
            }
            if !entry.file_type().is_file() {
                continue;
            }

            let meta = match entry.metadata() {
                Ok(m) => m,
                Err(_) => continue,
            };
            let size = meta.len();
            if size < config.min_size {
                continue;
            }
            if let Some(max) = config.max_size {
                if size > max {
                    continue;
                }
            }

            let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
            if !matches_filter(&ext, config) {
                continue;
            }

            files.push(path.to_path_buf());
        }
    }

    let _ = app.emit("scan-progress", ScanProgress {
        phase: "collecting".into(),
        current_path: String::new(),
        files_processed: 0,
        total_files: files.len() as u64,
        duplicates_found: 0,
        groups_found: 0,
        wasted_space: 0,
        percent: 5.0,
    });

    files
}

fn partial_hash(path: &Path) -> Option<String> {
    let mut file = fs::File::open(path).ok()?;
    let meta = file.metadata().ok()?;
    let size = meta.len();

    let mut hasher = blake3::Hasher::new();
    let chunk_size: usize = 65536; // 64KB

    // Read first 64KB
    let mut buf = vec![0u8; chunk_size];
    let n = file.read(&mut buf).ok()?;
    hasher.update(&buf[..n]);

    // Read last 64KB if file is large enough
    if size > chunk_size as u64 * 2 {
        use std::io::Seek;
        file.seek(std::io::SeekFrom::End(-(chunk_size as i64))).ok()?;
        let n = file.read(&mut buf).ok()?;
        hasher.update(&buf[..n]);
    }

    Some(hasher.finalize().to_hex().to_string())
}

fn full_hash(path: &Path) -> Option<String> {
    let mut file = fs::File::open(path).ok()?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = match file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(_) => return None,
        };
        hasher.update(&buf[..n]);
    }
    Some(hasher.finalize().to_hex().to_string())
}

pub fn run_scan(config: ScanConfig, state: Arc<ScanState>, app: AppHandle) {
    state.reset();
    state.is_running.store(true, Ordering::SeqCst);

    // Phase 1: Collect files
    let files = collect_files(&config, &state, &app);
    if state.is_cancelled.load(Ordering::SeqCst) {
        state.is_running.store(false, Ordering::SeqCst);
        return;
    }

    let total_files = files.len() as u64;

    // Phase 2: Group by size
    let mut size_groups: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    for path in &files {
        if let Ok(meta) = fs::metadata(path) {
            size_groups.entry(meta.len()).or_default().push(path.clone());
        }
    }
    // Keep only groups with 2+ files
    size_groups.retain(|_, v| v.len() >= 2);

    let candidates: Vec<PathBuf> = size_groups.values().flatten().cloned().collect();
    let candidate_count = candidates.len() as u64;

    let _ = app.emit("scan-progress", ScanProgress {
        phase: "hashing".into(),
        current_path: String::new(),
        files_processed: 0,
        total_files: candidate_count,
        duplicates_found: 0,
        groups_found: 0,
        wasted_space: 0,
        percent: 20.0,
    });

    // Phase 3: Partial hash pre-filter
    let processed = AtomicU64::new(0);
    let partial_results: Vec<(PathBuf, String)> = candidates
        .par_iter()
        .filter_map(|path| {
            if state.is_cancelled.load(Ordering::Relaxed) {
                return None;
            }
            while state.is_paused.load(Ordering::Relaxed) {
                std::thread::sleep(std::time::Duration::from_millis(50));
                if state.is_cancelled.load(Ordering::Relaxed) {
                    return None;
                }
            }
            let count = processed.fetch_add(1, Ordering::Relaxed);
            if count % 100 == 0 {
                let pct = 20.0 + (count as f64 / candidate_count as f64) * 30.0;
                let _ = app.emit("scan-progress", ScanProgress {
                    phase: "partial-hash".into(),
                    current_path: path.to_string_lossy().to_string(),
                    files_processed: count,
                    total_files: candidate_count,
                    duplicates_found: 0,
                    groups_found: 0,
                    wasted_space: 0,
                    percent: pct,
                });
            }
            partial_hash(path).map(|h| (path.clone(), h))
        })
        .collect();

    if state.is_cancelled.load(Ordering::SeqCst) {
        state.is_running.store(false, Ordering::SeqCst);
        return;
    }

    // Group by partial hash, keep only groups with 2+
    let mut partial_groups: HashMap<String, Vec<PathBuf>> = HashMap::new();
    for (path, hash) in partial_results {
        partial_groups.entry(hash).or_default().push(path);
    }
    partial_groups.retain(|_, v| v.len() >= 2);

    let full_candidates: Vec<PathBuf> = partial_groups.values().flatten().cloned().collect();
    let full_count = full_candidates.len() as u64;

    // Phase 4: Full hash for deep scan
    let is_deep = matches!(config.scan_mode, ScanMode::Deep);
    let final_groups: HashMap<String, Vec<PathBuf>> = if is_deep && full_count > 0 {
        let processed2 = AtomicU64::new(0);
        let full_results: Vec<(PathBuf, String)> = full_candidates
            .par_iter()
            .filter_map(|path| {
                if state.is_cancelled.load(Ordering::Relaxed) {
                    return None;
                }
                while state.is_paused.load(Ordering::Relaxed) {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                    if state.is_cancelled.load(Ordering::Relaxed) {
                        return None;
                    }
                }
                let count = processed2.fetch_add(1, Ordering::Relaxed);
                if count % 50 == 0 {
                    let pct = 50.0 + (count as f64 / full_count as f64) * 40.0;
                    let _ = app.emit("scan-progress", ScanProgress {
                        phase: "full-hash".into(),
                        current_path: path.to_string_lossy().to_string(),
                        files_processed: count,
                        total_files: full_count,
                        duplicates_found: 0,
                        groups_found: 0,
                        wasted_space: 0,
                        percent: pct,
                    });
                }
                full_hash(path).map(|h| (path.clone(), h))
            })
            .collect();

        let mut groups: HashMap<String, Vec<PathBuf>> = HashMap::new();
        for (path, hash) in full_results {
            groups.entry(hash).or_default().push(path);
        }
        groups.retain(|_, v| v.len() >= 2);
        groups
    } else {
        partial_groups
    };

    if state.is_cancelled.load(Ordering::SeqCst) {
        state.is_running.store(false, Ordering::SeqCst);
        return;
    }

    // Phase 5: Build results
    let mut duplicate_groups: Vec<DuplicateGroup> = Vec::new();
    let mut total_wasted: u64 = 0;
    let mut total_dup_files: u64 = 0;

    for (hash, paths) in &final_groups {
        let file_size = fs::metadata(&paths[0]).map(|m| m.len()).unwrap_or(0);
        let items: Vec<FileItem> = paths
            .iter()
            .filter_map(|p| {
                let meta = fs::metadata(p).ok()?;
                let name = p.file_name()?.to_string_lossy().to_string();
                let ext = p.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
                let folder = p.parent()?.to_string_lossy().to_string();
                let created = meta.created().ok().map(|t| {
                    chrono::DateTime::<chrono::Local>::from(t).format("%Y-%m-%d %H:%M:%S").to_string()
                }).unwrap_or_default();
                let modified = meta.modified().ok().map(|t| {
                    chrono::DateTime::<chrono::Local>::from(t).format("%Y-%m-%d %H:%M:%S").to_string()
                }).unwrap_or_default();

                Some(FileItem {
                    id: Uuid::new_v4().to_string(),
                    name,
                    extension: ext.clone(),
                    full_path: p.to_string_lossy().to_string(),
                    folder_path: folder,
                    size: meta.len(),
                    created_at: created,
                    modified_at: modified,
                    hash: hash.clone(),
                    file_type: get_file_type(&ext),
                })
            })
            .collect();

        if items.len() >= 2 {
            let wasted = file_size * (items.len() as u64 - 1);
            total_wasted += wasted;
            total_dup_files += items.len() as u64;

            duplicate_groups.push(DuplicateGroup {
                id: Uuid::new_v4().to_string(),
                hash: hash.clone(),
                file_size,
                file_count: items.len(),
                total_wasted_size: wasted,
                file_type: items[0].file_type.clone(),
                items,
            });
        }
    }

    // Sort by wasted size descending
    duplicate_groups.sort_by(|a, b| b.total_wasted_size.cmp(&a.total_wasted_size));

    let _ = app.emit("scan-progress", ScanProgress {
        phase: "complete".into(),
        current_path: String::new(),
        files_processed: total_files,
        total_files,
        duplicates_found: total_dup_files,
        groups_found: duplicate_groups.len() as u64,
        wasted_space: total_wasted,
        percent: 100.0,
    });

    *state.results.lock() = duplicate_groups;
    state.is_running.store(false, Ordering::SeqCst);
}
