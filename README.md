# PatchX PDF Studio

**PatchX PDF Studio** adalah aplikasi utilitas PDF desktop **open source** berbasis **Rust** dan **Slint UI** dengan akselerasi GPU (*FemtoVG Renderer*). Dirancang dengan antarmuka yang bersih, minimalis, dan responsif untuk kebutuhan pembacaan, penyuntingan, penggabungan, pemisahan, konversi, pengorganisasian, hingga kompresi dokumen PDF secara lokal (*offline-first*).

---

## ✨ Fitur Utama

- **Read & Edit**: Membaca dokumen PDF dengan pratinjau halaman, navigasi thumbnail, zoom (`50%–200%`), rotasi halaman (`-90°` / `+90°`), hapus halaman, sisipkan teks/stempel PDF (dengan preset cepat, pilihan ukuran font, warna, posisi cepat, maupun klik koordinat langsung di kanvas), serta tombol **Edit in Browser** yang membuka editor HTML interaktif (`assets/patch_editor.html`).
- **Gabung PDF**: Menggabungkan banyak berkas atau folder PDF dalam satu antrean dengan pengaturan urutan dan opsi kompresi otomatis.
- **Konversi ke PDF**: Mengonversi gambar/berkas menjadi PDF dengan opsi penggabungan otomatis dan awalan nama berkas.
- **Pisah / Split PDF**: Memecah dokumen PDF berdasarkan rentang halaman (`1-5, 8`), preset cepat (*Semua*, *Ganjil*, *Genap*, *5 Hal Awal*), atau memisah seluruh halaman menjadi berkas terpisah.
- **PDF ke Word & Foto**: Mengekspor halaman PDF menjadi gambar (`PNG` / `JPG`) atau dokumen Word (`.docx`).
- **Organize PDF**: Mengatur ulang urutan halaman (geser maju/mundur, pindah ke halaman awal/akhir, balik urutan), memutar halaman individual atau serentak, serta menghapus halaman.
- **Kompres PDF**: Mengompres ukuran berkas PDF dengan pilihan tingkat kompresi.
- **Pengaturan & Tema**: Mendukung pergantian tema (`Crimson`, `Charcoal`, `Light`), pilihan bahasa (`Indonesia` / `English`), pengaturan DPI pratinjau, folder simpan default, serta awalan nama file.

---

## 🛠️ Teknologi yang Digunakan

- **Bahasa**: [Rust](https://www.rust-lang.org/) (Edition 2021)
- **UI Framework**: [Slint](https://slint.dev/) `1.9` (`backend-winit`, `renderer-femtovg`)
- **PDF Engine**:
  - [lopdf](https://crates.io/crates/lopdf) `0.32` (manipulasi struktur, penggabungan, rotasi, stempel, dan penyimpanan PDF)
  - [pdfium-render](https://crates.io/crates/pdfium-render) `0.8` (rendering pratinjau PDF berkecepatan tinggi via `pdfium.dll`)
- **Pemrosesan Paralel & Gambar**: `rayon`, `image`, `rfd`
- **Tipografi**: `Plus Jakarta Sans`

---

## 🚀 Memulai (Build & Run)

### Prasyarat

1. **Rust Toolchain** (`rustc` & `cargo` versi terbaru, disarankan `1.84+`).
2. **Pdfium Library**: Pastikan `pdfium.dll` tersedia di direktori root proyek (otomatis disalin ke `target/{debug,release}/` oleh `build.rs` saat kompilasi).

### Menjalankan Aplikasi

```bash
# Clone repositori
git clone https://github.com/username/patchuri_pdf_studio.git
cd patchuri_pdf_studio

# Jalankan aplikasi dalam mode development
cargo run
```

### Auto-Reload saat Pengembangan (Opsional dengan `bacon`)

Proyek ini sudah dilengkapi konfigurasi [`bacon.toml`](bacon.toml) yang memantau folder `src/`, `ui/`, `assets/`, `build.rs`, dan `Cargo.toml`:

```bash
bacon
```

### Build Release & Installer Windows (`.exe`)

1. Build binary release:

```bash
cargo build --release
```

2. Compile skrip [`installer.iss`](installer.iss) menggunakan **Inno Setup Compiler** untuk menghasilkan installer Windows:

```text
Output/PatchX_PDF_Studio_Setup.exe
```

Installer ini sudah menyertakan `patchuri_pdf_studio.exe`, `pdfium.dll`, ikon aplikasi (`assets/pdf.ico`), dan editor HTML (`assets/patch_editor.html`).

---

## 📁 Struktur Proyek

```text
patchuri_pdf_studio/
├── assets/                 # Ikon, font Plus Jakarta Sans, dan patch_editor.html
├── src/
│   ├── engine/             # Logika inti PDF (editor, merger, converter)
│   ├── handlers/           # Event handler untuk setiap tab UI Slint
│   ├── app.rs              # Inisialisasi aplikasi & binding state
│   ├── main.rs             # Entry point aplikasi
│   ├── state.rs            # State bersama antar tab
│   └── utils.rs            # Utilitas dialog file, rendering pratinjau, & notifikasi
├── ui/
│   ├── components/         # Komponen UI bersama, tema (theme.slint), & i18n
│   ├── styles/             # Design tokens terpisah (design.slint)
│   ├── tabs/               # Tampilan modular masing-masing tab
│   └── app.slint           # Root window & navigasi utama
├── Output/                 # Hasil build installer (PatchX_PDF_Studio_Setup.exe)
├── bacon.toml              # Konfigurasi hot-reload bacon
├── build.rs                # Build script Slint, Windows resource, & penyalinan aset
├── Cargo.toml              # Konfigurasi paket & dependensi Rust
└── installer.iss           # Skrip Inno Setup untuk build installer Windows (.exe)
```

---

## 🤝 Kontribusi & Lisensi

**PatchX PDF Studio** adalah proyek **Open Source**. Kontribusi dalam bentuk *issue*, saran fitur, maupun *pull request* sangat terbuka bagi siapa saja yang ingin ikut mengembangkan utilitas PDF berbasis Rust ini.

Silakan fork repositori ini, buat branch fitur baru, lalu ajukan *Pull Request*.

---

© 2026 • by PStdio
