import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import HomePage from "./pages/HomePage";
import ProgressPage from "./pages/ProgressPage";
import ResultsPage from "./pages/ResultsPage";
import type { AppPage, DuplicateGroup, ScanConfig, ScanProgress, AppSettings } from "./types";
import "./App.css";

function App() {
  const [page, setPage] = useState<AppPage>("home");
  const [progress, setProgress] = useState<ScanProgress | null>(null);
  const [results, setResults] = useState<DuplicateGroup[]>([]);
  const [settings, setSettings] = useState<AppSettings>({
    last_folders: [],
    scan_mode: "Deep",
    file_categories: [],
    min_size: 0,
    theme: "dark",
  });

  useEffect(() => {
    invoke<AppSettings>("get_settings").then((s) => {
      if (s && s.last_folders) setSettings(s);
    });

    const unlisten = listen<ScanProgress>("scan-progress", (event) => {
      setProgress(event.payload);
      if (event.payload.phase === "complete") {
        invoke<DuplicateGroup[]>("get_scan_results").then(setResults);
        setPage("results");
      }
    });

    return () => { unlisten.then((fn) => fn()); };
  }, []);

  const handleStartScan = async (config: ScanConfig) => {
    setProgress(null);
    setResults([]);
    setPage("progress");
    await invoke("save_settings", {
      settings: { ...settings, last_folders: config.folders, scan_mode: config.scan_mode, file_categories: config.file_categories, min_size: config.min_size },
    });
    await invoke("start_scan", { config });
  };

  const handlePause = () => invoke("pause_scan");
  const handleResume = () => invoke("resume_scan");
  const handleCancel = () => { invoke("cancel_scan"); setPage("home"); };

  return (
    <div className="app" data-theme={settings.theme}>
      {page === "home" && <HomePage settings={settings} onStartScan={handleStartScan} />}
      {page === "progress" && <ProgressPage progress={progress} onPause={handlePause} onResume={handleResume} onCancel={handleCancel} />}
      {page === "results" && <ResultsPage results={results} onBack={() => setPage("home")} />}
    </div>
  );
}

export default App;
