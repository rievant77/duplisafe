use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileItem {
    pub id: String,
    pub name: String,
    pub extension: String,
    pub full_path: String,
    pub folder_path: String,
    pub size: u64,
    pub created_at: String,
    pub modified_at: String,
    pub hash: String,
    pub file_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateGroup {
    pub id: String,
    pub hash: String,
    pub file_size: u64,
    pub file_count: usize,
    pub total_wasted_size: u64,
    pub file_type: String,
    pub items: Vec<FileItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanConfig {
    pub folders: Vec<String>,
    pub scan_mode: ScanMode,
    pub file_categories: Vec<String>,
    pub min_size: u64,
    pub max_size: Option<u64>,
    pub custom_extensions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ScanMode {
    Fast,
    Deep,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanProgress {
    pub phase: String,
    pub current_path: String,
    pub files_processed: u64,
    pub total_files: u64,
    pub duplicates_found: u64,
    pub groups_found: u64,
    pub wasted_space: u64,
    pub percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionLog {
    pub id: String,
    pub action_type: String,
    pub file_path: String,
    pub destination_path: Option<String>,
    pub status: String,
    pub error_message: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppSettings {
    pub last_folders: Vec<String>,
    pub scan_mode: String,
    pub file_categories: Vec<String>,
    pub min_size: u64,
    pub theme: String,
}

pub const PROTECTED_DIRS: &[&str] = &[
    r"C:\Windows",
    r"C:\Program Files",
    r"C:\Program Files (x86)",
    r"C:\ProgramData",
    r"C:\Recovery",
    r"C:\System Volume Information",
    r"C:\$Recycle.Bin",
    r"C:\PerfLogs",
];

pub const FILE_CATEGORIES: &[(&str, &[&str])] = &[
    ("images", &[".jpg", ".jpeg", ".png", ".gif", ".webp", ".bmp", ".tiff"]),
    ("video", &[".mp4", ".mkv", ".avi", ".mov", ".wmv", ".flv", ".webm"]),
    ("audio", &[".mp3", ".wav", ".flac", ".aac", ".m4a", ".ogg"]),
    ("documents", &[".pdf", ".doc", ".docx", ".xls", ".xlsx", ".ppt", ".pptx", ".txt", ".csv", ".rtf"]),
    ("archives", &[".zip", ".rar", ".7z", ".tar", ".gz"]),
];
