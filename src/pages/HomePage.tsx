import { useState, useCallback } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import type { ScanConfig, AppSettings } from "../types";

interface Props {
  settings: AppSettings;
  onStartScan: (config: ScanConfig) => void;
}

export default function HomePage({ settings, onStartScan }: Props) {
  const [folders, setFolders] = useState<string[]>(settings.last_folders || []);
  const [scanMode, setScanMode] = useState<"Fast" | "Deep">((settings.scan_mode as "Fast" | "Deep") || "Deep");
  const [categories, setCategories] = useState<string[]>(settings.file_categories?.length ? settings.file_categories : ["all"]);
  const [minSize, setMinSize] = useState(settings.min_size || 0);

  const addFolder = async () => {
    const selected = await open({ directory: true, multiple: true });
    if (selected) {
      const newFolders = Array.isArray(selected) ? selected : [selected];
      setFolders((prev) => [...new Set([...prev, ...newFolders])]);
    }
  };

  const removeFolder = (idx: number) => {
    setFolders((prev) => prev.filter((_, i) => i !== idx));
  };

  const toggleCategory = (cat: string) => {
    if (cat === "all") {
      setCategories(["all"]);
    } else {
      setCategories((prev) => {
        const without = prev.filter((c) => c !== "all" && c !== cat);
        if (prev.includes(cat)) return without.length ? without : ["all"];
        return [...without, cat];
      });
    }
  };

  const handleDrop = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    const items = Array.from(e.dataTransfer.items);
    const paths: string[] = [];
    items.forEach((item) => {
      const entry = item.webkitGetAsEntry?.();
      if (entry?.isDirectory) {
        paths.push(entry.fullPath.replace(/^\//, ""));
      }
    });
    if (paths.length) setFolders((prev) => [...new Set([...prev, ...paths])]);
  }, []);

  const handleStart = () => {
    if (!folders.length) return;
    onStartScan({
      folders,
      scan_mode: scanMode,
      file_categories: categories,
      min_size: minSize,
      max_size: null,
      custom_extensions: [],
    });
  };

  return (
    <div className="page home-page">
      <header className="app-header">
        <h1>🔍 DupliSafe</h1>
        <p className="subtitle">Pencari File Duplikat yang Aman</p>
      </header>

      <section
        className="folder-section"
        onDragOver={(e) => e.preventDefault()}
        onDrop={handleDrop}
      >
        <div className="section-header">
          <h2>📂 Folder untuk Dipindai</h2>
          <button className="btn btn-primary" onClick={addFolder}>+ Tambah Folder</button>
        </div>
        {folders.length === 0 ? (
          <div className="drop-zone">
            <p>Drag & drop folder ke sini, atau klik tombol Tambah Folder</p>
          </div>
        ) : (
          <ul className="folder-list">
            {folders.map((f, i) => (
              <li key={f}>
                <span className="folder-path">{f}</span>
                <button className="btn btn-danger btn-sm" onClick={() => removeFolder(i)}>✕</button>
              </li>
            ))}
          </ul>
        )}
      </section>

      <section className="filters-section">
        <div className="filter-group">
          <h3>Kategori File</h3>
          <div className="checkbox-group">
            {[
              { id: "all", label: "Semua" },
              { id: "images", label: "🖼️ Gambar" },
              { id: "video", label: "🎬 Video" },
              { id: "audio", label: "🎵 Musik" },
              { id: "documents", label: "📄 Dokumen" },
              { id: "archives", label: "📦 Arsip" },
            ].map((cat) => (
              <label key={cat.id} className="checkbox-label">
                <input
                  type="checkbox"
                  checked={categories.includes(cat.id)}
                  onChange={() => toggleCategory(cat.id)}
                />
                {cat.label}
              </label>
            ))}
          </div>
        </div>

        <div className="filter-group">
          <h3>Ukuran Minimum</h3>
          <div className="radio-group">
            {[
              { value: 0, label: "Semua Ukuran" },
              { value: 1048576, label: "> 1 MB" },
              { value: 10485760, label: "> 10 MB" },
              { value: 104857600, label: "> 100 MB" },
            ].map((opt) => (
              <label key={opt.value} className="radio-label">
                <input
                  type="radio"
                  name="minSize"
                  checked={minSize === opt.value}
                  onChange={() => setMinSize(opt.value)}
                />
                {opt.label}
              </label>
            ))}
          </div>
        </div>

        <div className="filter-group">
          <h3>Mode Scan</h3>
          <div className="radio-group">
            <label className="radio-label">
              <input type="radio" name="mode" checked={scanMode === "Deep"} onChange={() => setScanMode("Deep")} />
              🎯 Akurat (Hash BLAKE3)
            </label>
            <label className="radio-label">
              <input type="radio" name="mode" checked={scanMode === "Fast"} onChange={() => setScanMode("Fast")} />
              ⚡ Cepat (Partial Hash)
            </label>
          </div>
        </div>
      </section>

      <button
        className="btn btn-start"
        onClick={handleStart}
        disabled={folders.length === 0}
      >
        🚀 MULAI SCAN
      </button>
    </div>
  );
}
