import { useState, useMemo, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";
import type { DuplicateGroup, FileItem, AutoSelectRule, ActionLog } from "../types";
import { formatSize, formatNumber, getFileTypeIcon } from "../utils";

interface Props {
  results: DuplicateGroup[];
  onBack: () => void;
}

export default function ResultsPage({ results, onBack }: Props) {
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [expandedGroups, setExpandedGroups] = useState<Set<string>>(new Set());
  const [sortBy, setSortBy] = useState<string>("wasted");
  const [detailFile, setDetailFile] = useState<FileItem | null>(null);
  const [preview, setPreview] = useState<string | null>(null);
  const [showLogs, setShowLogs] = useState(false);
  const [logs, setLogs] = useState<ActionLog[]>([]);

  const totalWasted = useMemo(() => results.reduce((s, g) => s + g.total_wasted_size, 0), [results]);
  const selectedFiles = useMemo(() => {
    const files: FileItem[] = [];
    results.forEach((g) => g.items.forEach((f) => { if (selected.has(f.id)) files.push(f); }));
    return files;
  }, [results, selected]);
  const selectedSize = useMemo(() => selectedFiles.reduce((s, f) => s + f.size, 0), [selectedFiles]);

  const sorted = useMemo(() => {
    const copy = [...results];
    switch (sortBy) {
      case "wasted": return copy.sort((a, b) => b.total_wasted_size - a.total_wasted_size);
      case "count": return copy.sort((a, b) => b.file_count - a.file_count);
      case "size": return copy.sort((a, b) => b.file_size - a.file_size);
      case "name": return copy.sort((a, b) => a.items[0]?.name.localeCompare(b.items[0]?.name ?? "") ?? 0);
      default: return copy;
    }
  }, [results, sortBy]);

  const toggleGroup = (id: string) => {
    setExpandedGroups((prev) => {
      const next = new Set(prev);
      next.has(id) ? next.delete(id) : next.add(id);
      return next;
    });
  };

  const toggleFile = (fileId: string, group: DuplicateGroup) => {
    setSelected((prev) => {
      const next = new Set(prev);
      if (next.has(fileId)) {
        next.delete(fileId);
      } else {
        // Proteksi: tidak boleh pilih semua file dalam grup
        const groupSelected = group.items.filter((f) => next.has(f.id) || f.id === fileId);
        if (groupSelected.length >= group.items.length) {
          alert("Setiap grup harus menyisakan minimal satu file. Anda tidak dapat memilih seluruh file dalam grup ini.");
          return prev;
        }
        next.add(fileId);
      }
      return next;
    });
  };

  const autoSelect = (rule: AutoSelectRule) => {
    const next = new Set<string>();
    results.forEach((group) => {
      const items = [...group.items];
      let keep: FileItem;
      switch (rule) {
        case "keep_oldest":
          items.sort((a, b) => a.created_at.localeCompare(b.created_at));
          keep = items[0];
          break;
        case "keep_newest":
          items.sort((a, b) => b.modified_at.localeCompare(a.modified_at));
          keep = items[0];
          break;
        case "shortest_path":
          items.sort((a, b) => a.full_path.length - b.full_path.length);
          keep = items[0];
          break;
        case "copy_suffix":
          // Keep file without copy suffix, select those with copy suffix
          const copyPattern = /[\s\-_]*(copy|\(\d+\)|\- copy)/i;
          const copies = items.filter((f) => copyPattern.test(f.name));
          const originals = items.filter((f) => !copyPattern.test(f.name));
          keep = originals[0] || items[0];
          copies.forEach((f) => { if (f.id !== keep.id) next.add(f.id); });
          return;
      }
      items.forEach((f) => { if (f.id !== keep.id) next.add(f.id); });
    });
    setSelected(next);
  };

  const handleDelete = async () => {
    if (!selectedFiles.length) return;
    const confirm = window.confirm(
      `Hapus ${selectedFiles.length} file ke Recycle Bin?\nRuang yang dibebaskan: ${formatSize(selectedSize)}`
    );
    if (!confirm) return;
    const paths = selectedFiles.map((f) => f.full_path);
    await invoke("delete_to_recycle_bin", { paths });
    setSelected(new Set());
    alert("File berhasil dipindahkan ke Recycle Bin.");
  };

  const handleMove = async () => {
    if (!selectedFiles.length) return;
    const dest = await save({ title: "Pilih folder karantina", defaultPath: "DupliSafe_Quarantine" });
    if (!dest) return;
    const paths = selectedFiles.map((f) => f.full_path);
    await invoke("move_to_folder", { paths, destination: dest, keepStructure: false });
    setSelected(new Set());
    alert("File berhasil dipindahkan.");
  };

  const handleExport = async (format: "csv" | "json") => {
    const ext = format === "csv" ? "csv" : "json";
    const path = await save({ title: `Ekspor ${ext.toUpperCase()}`, defaultPath: `duplisafe_results.${ext}`, filters: [{ name: ext.toUpperCase(), extensions: [ext] }] });
    if (!path) return;
    await invoke(format === "csv" ? "export_csv" : "export_json", { groups: results, outputPath: path });
    alert(`Berhasil diekspor ke ${path}`);
  };

  // Keyboard shortcuts
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if (e.ctrlKey && e.key === "a") { e.preventDefault(); autoSelect("keep_oldest"); }
      if (e.ctrlKey && e.key === "i") {
        e.preventDefault();
        setSelected((prev) => {
          const all = new Set<string>();
          results.forEach((g) => g.items.forEach((f) => { if (!prev.has(f.id)) all.add(f.id); }));
          // Ensure at least 1 per group remains unselected
          results.forEach((g) => {
            const groupSel = g.items.filter((f) => all.has(f.id));
            if (groupSel.length === g.items.length) all.delete(g.items[0].id);
          });
          return all;
        });
      }
      if (e.key === "Delete" && selected.size > 0) handleDelete();
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [selected, results]);

  return (
    <div className="page results-page">
      <header className="results-header">
        <button className="btn btn-secondary" onClick={onBack}>← Kembali</button>
        <h1>Hasil Pemindaian</h1>
        <span className="badge">Hemat: {formatSize(totalWasted)}</span>
      </header>

      <div className="toolbar">
        <div className="toolbar-left">
          <select value="" onChange={(e) => { if (e.target.value) autoSelect(e.target.value as AutoSelectRule); e.target.value = ""; }}>
            <option value="">Auto-Select...</option>
            <option value="keep_oldest">Simpan Tertua</option>
            <option value="keep_newest">Simpan Terbaru</option>
            <option value="shortest_path">Simpan Path Terpendek</option>
            <option value="copy_suffix">Pilih File "Copy"</option>
          </select>
          <select value={sortBy} onChange={(e) => setSortBy(e.target.value)}>
            <option value="wasted">Urutkan: Ruang Terbuang</option>
            <option value="count">Urutkan: Jumlah Duplikat</option>
            <option value="size">Urutkan: Ukuran File</option>
            <option value="name">Urutkan: Nama</option>
          </select>
        </div>
        <div className="toolbar-right">
          <button className="btn btn-sm" onClick={() => { invoke<ActionLog[]>("get_action_logs").then(setLogs); setShowLogs(true); }}>📋 Log</button>
          <button className="btn btn-sm" onClick={() => handleExport("csv")}>📊 CSV</button>
          <button className="btn btn-sm" onClick={() => handleExport("json")}>📋 JSON</button>
        </div>
      </div>

      <div className="results-summary">
        {formatNumber(results.length)} grup • {formatNumber(results.reduce((s, g) => s + g.file_count, 0))} file duplikat • Terpilih: {selected.size} file ({formatSize(selectedSize)})
      </div>

      <div className="groups-list">
        {sorted.map((group) => (
          <div key={group.id} className="group">
            <div className="group-header" onClick={() => toggleGroup(group.id)}>
              <span className="expand-icon">{expandedGroups.has(group.id) ? "▼" : "▶"}</span>
              <span className="group-icon">{getFileTypeIcon(group.file_type)}</span>
              <span className="group-info">
                {group.file_count} file duplikat — Hemat: {formatSize(group.total_wasted_size)}
              </span>
              <span className="group-hash" title={group.hash}>{group.hash.slice(0, 8)}...</span>
            </div>
            {expandedGroups.has(group.id) && (
              <div className="group-items">
                {group.items.map((file) => (
                  <div
                    key={file.id}
                    className={`file-row ${selected.has(file.id) ? "selected" : ""} ${detailFile?.id === file.id ? "active" : ""}`}
                    onClick={() => setDetailFile(file)}
                  >
                    <input
                      type="checkbox"
                      checked={selected.has(file.id)}
                      onChange={() => toggleFile(file.id, group)}
                      onClick={(e) => e.stopPropagation()}
                    />
                    <span className="file-path" title={file.full_path}>{file.full_path}</span>
                    <span className="file-size">{formatSize(file.size)}</span>
                    <span className="file-date">{file.modified_at.split(" ")[0]}</span>
                  </div>
                ))}
              </div>
            )}
          </div>
        ))}
      </div>

      {detailFile && (
        <div className="detail-panel">
          <h3>Detail File</h3>
          <p><strong>Nama:</strong> {detailFile.name}</p>
          <p><strong>Path:</strong> {detailFile.full_path}</p>
          <p><strong>Ukuran:</strong> {formatSize(detailFile.size)}</p>
          <p><strong>Dibuat:</strong> {detailFile.created_at}</p>
          <p><strong>Dimodifikasi:</strong> {detailFile.modified_at}</p>
          <p><strong>Hash:</strong> {detailFile.hash.slice(0, 16)}...</p>
          {preview && preview.startsWith("data:image") && (
            <img src={preview} alt="preview" className="preview-img" />
          )}
          {preview && !preview.startsWith("data:image") && (
            <pre className="preview-text">{preview}</pre>
          )}
          <div className="detail-actions">
            <button className="btn btn-sm" onClick={() => {
              invoke<string>("read_file_preview", { path: detailFile.full_path }).then(setPreview).catch(() => setPreview(null));
            }}>👁️ Preview</button>
            <button className="btn btn-sm" onClick={() => invoke("plugin:shell|open", { path: detailFile.full_path })}>Buka File</button>
            <button className="btn btn-sm" onClick={() => invoke("plugin:shell|open", { path: detailFile.folder_path })}>Buka Folder</button>
            <button className="btn btn-sm" onClick={() => navigator.clipboard.writeText(detailFile.full_path)}>Salin Path</button>
          </div>
        </div>
      )}

      {showLogs && (
        <div className="detail-panel logs-panel">
          <h3>📋 Log Aktivitas <button className="btn btn-sm" onClick={() => setShowLogs(false)}>✕</button></h3>
          {logs.length === 0 ? <p>Belum ada aktivitas.</p> : (
            <ul className="log-list">
              {logs.map((l) => (
                <li key={l.id} className={l.status === "Success" ? "log-success" : "log-failed"}>
                  <span className="log-time">{l.created_at}</span>
                  <span className="log-action">{l.action_type}</span>
                  <span className="log-path">{l.file_path}</span>
                  {l.error_message && <span className="log-error">{l.error_message}</span>}
                </li>
              ))}
            </ul>
          )}
        </div>
      )}

      {selected.size > 0 && (
        <div className="action-bar">
          <span>{selected.size} file terpilih ({formatSize(selectedSize)})</span>
          <button className="btn btn-danger" onClick={handleDelete}>🗑️ Hapus ke Recycle Bin</button>
          <button className="btn btn-secondary" onClick={handleMove}>📁 Pindah ke Folder</button>
        </div>
      )}
    </div>
  );
}
