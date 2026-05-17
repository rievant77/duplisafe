# 🔍 DupliSafe

Aplikasi desktop Windows untuk mencari, mengelompokkan, dan mengelola file duplikat secara aman dan efisien.

## Fitur Utama

- **Scan Multi-Folder** — Pilih beberapa folder sekaligus, termasuk drag & drop
- **Deteksi Akurat** — BLAKE3 hashing dengan partial hash pre-filter untuk kecepatan optimal
- **Multi-Threaded** — Scanning paralel menggunakan semua core CPU
- **Hasil Terstruktur** — File duplikat dikelompokkan dalam grup yang rapi
- **Auto-Select Cerdas** — Pilih otomatis berdasarkan aturan (Keep Oldest/Newest/Shortest Path/Copy Suffix)
- **Aksi Aman** — Hapus ke Recycle Bin atau pindah ke folder karantina
- **Proteksi Sistem** — Otomatis mengabaikan folder sistem Windows
- **Proteksi Data** — Minimal 1 file per grup harus tersisa
- **Preview** — Lihat gambar dan teks langsung di aplikasi
- **Ekspor** — Hasil scan bisa diekspor ke CSV atau JSON
- **Log Aktivitas** — Semua aksi tercatat di database lokal
- **100% Offline** — Tidak ada data yang dikirim ke internet

## Screenshot

```
┌─────────────────────────────────────────────────┐
│  🔍 DupliSafe                                   │
│                                                  │
│  📂 Folder untuk Dipindai                        │
│  ┌──────────────────────────────────────────┐   │
│  │ D:\Downloads                          [✕] │   │
│  │ D:\Documents                          [✕] │   │
│  └──────────────────────────────────────────┘   │
│                                                  │
│  [x] Gambar  [x] Video  [x] Musik  [x] Dokumen │
│  Mode: (●) Akurat  ( ) Cepat                    │
│                                                  │
│            [ 🚀 MULAI SCAN ]                     │
└─────────────────────────────────────────────────┘
```

## Teknologi

| Komponen | Teknologi |
|----------|-----------|
| Backend | Rust |
| Frontend | React + TypeScript |
| Framework | Tauri 2 |
| Hashing | BLAKE3 |
| Parallelism | Rayon |
| Database | SQLite (rusqlite) |
| Recycle Bin | Windows Shell API |

## Persyaratan Sistem

- Windows 10/11 (64-bit)
- WebView2 Runtime (sudah bawaan Windows 10/11)

## Development

### Prasyarat

- [Node.js](https://nodejs.org/) v18+
- [Rust](https://rustup.rs/) 1.77+
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) dengan C++ workload

### Menjalankan

```bash
cd duplisafe
npm install
npm run tauri dev
```

### Build Installer

```bash
npm run tauri build
```

Hasil installer ada di `src-tauri/target/release/bundle/`

## Keyboard Shortcuts

| Shortcut | Aksi |
|----------|------|
| `Ctrl+A` | Auto-select (Keep Oldest) |
| `Ctrl+I` | Invert selection |
| `Delete` | Hapus file terpilih ke Recycle Bin |

## Direktori Terproteksi

Folder berikut otomatis diabaikan saat scanning:

- `C:\Windows`
- `C:\Program Files`
- `C:\Program Files (x86)`
- `C:\ProgramData`
- `C:\Recovery`
- `C:\System Volume Information`
- `C:\$Recycle.Bin`
- `C:\Users\*\AppData`

## Lisensi

MIT
