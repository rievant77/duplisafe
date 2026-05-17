export function formatSize(bytes: number): string {
  if (bytes === 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  const i = Math.floor(Math.log(bytes) / Math.log(1024));
  return `${(bytes / Math.pow(1024, i)).toFixed(i > 0 ? 1 : 0)} ${units[i]}`;
}

export function formatNumber(n: number): string {
  return n.toLocaleString("id-ID");
}

export function getFileTypeLabel(type_: string): string {
  const map: Record<string, string> = {
    images: "Gambar",
    video: "Video",
    audio: "Musik",
    documents: "Dokumen",
    archives: "Arsip",
    other: "Lainnya",
  };
  return map[type_] || type_;
}

export function getFileTypeIcon(type_: string): string {
  const map: Record<string, string> = {
    images: "🖼️",
    video: "🎬",
    audio: "🎵",
    documents: "📄",
    archives: "📦",
    other: "📁",
  };
  return map[type_] || "📁";
}
