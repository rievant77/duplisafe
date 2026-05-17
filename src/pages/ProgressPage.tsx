import { useState } from "react";
import type { ScanProgress } from "../types";
import { formatSize, formatNumber } from "../utils";

interface Props {
  progress: ScanProgress | null;
  onPause: () => void;
  onResume: () => void;
  onCancel: () => void;
}

export default function ProgressPage({ progress, onPause, onResume, onCancel }: Props) {
  const [paused, setPaused] = useState(false);

  const handlePauseResume = () => {
    if (paused) { onResume(); } else { onPause(); }
    setPaused(!paused);
  };

  const percent = progress?.percent ?? 0;
  const phase = progress?.phase ?? "preparing";

  const phaseLabel: Record<string, string> = {
    collecting: "Mengumpulkan file...",
    "partial-hash": "Menghitung partial hash...",
    "full-hash": "Menghitung full hash...",
    hashing: "Mempersiapkan hashing...",
    complete: "Selesai!",
    preparing: "Mempersiapkan...",
  };

  return (
    <div className="page progress-page">
      <h1>⏳ Memindai File...</h1>

      {progress?.current_path && (
        <p className="current-path" title={progress.current_path}>
          {progress.current_path.length > 80
            ? "..." + progress.current_path.slice(-77)
            : progress.current_path}
        </p>
      )}

      <div className="progress-bar-container">
        <div className="progress-bar" style={{ width: `${percent}%` }} />
        <span className="progress-text">{percent.toFixed(1)}%</span>
      </div>

      <p className="phase-label">{phaseLabel[phase] || phase}</p>

      <div className="stats-grid">
        <div className="stat">
          <span className="stat-value">{formatNumber(progress?.files_processed ?? 0)}</span>
          <span className="stat-label">File Diproses</span>
        </div>
        <div className="stat">
          <span className="stat-value">{formatNumber(progress?.groups_found ?? 0)}</span>
          <span className="stat-label">Grup Duplikat</span>
        </div>
        <div className="stat">
          <span className="stat-value">{formatNumber(progress?.duplicates_found ?? 0)}</span>
          <span className="stat-label">File Duplikat</span>
        </div>
        <div className="stat">
          <span className="stat-value">{formatSize(progress?.wasted_space ?? 0)}</span>
          <span className="stat-label">Ruang Terbuang</span>
        </div>
      </div>

      <div className="progress-actions">
        <button className="btn btn-secondary" onClick={handlePauseResume}>
          {paused ? "▶ Lanjutkan" : "⏸ Pause"}
        </button>
        <button className="btn btn-danger" onClick={onCancel}>
          ✕ Batalkan
        </button>
      </div>
    </div>
  );
}
