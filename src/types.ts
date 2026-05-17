export interface FileItem {
  id: string;
  name: string;
  extension: string;
  full_path: string;
  folder_path: string;
  size: number;
  created_at: string;
  modified_at: string;
  hash: string;
  file_type: string;
}

export interface DuplicateGroup {
  id: string;
  hash: string;
  file_size: number;
  file_count: number;
  total_wasted_size: number;
  file_type: string;
  items: FileItem[];
}

export interface ScanConfig {
  folders: string[];
  scan_mode: "Fast" | "Deep";
  file_categories: string[];
  min_size: number;
  max_size: number | null;
  custom_extensions: string[];
}

export interface ScanProgress {
  phase: string;
  current_path: string;
  files_processed: number;
  total_files: number;
  duplicates_found: number;
  groups_found: number;
  wasted_space: number;
  percent: number;
}

export interface ActionLog {
  id: string;
  action_type: string;
  file_path: string;
  destination_path: string | null;
  status: string;
  error_message: string | null;
  created_at: string;
}

export interface AppSettings {
  last_folders: string[];
  scan_mode: string;
  file_categories: string[];
  min_size: number;
  theme: string;
}

export type AppPage = "home" | "progress" | "results";

export type AutoSelectRule = "keep_oldest" | "keep_newest" | "shortest_path" | "copy_suffix";
