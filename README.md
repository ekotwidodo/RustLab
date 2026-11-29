# RustLab — Lightweight Offline Data Science IDE

**RustLab** adalah aplikasi desktop analisis data lintas-platform (**Windows, Linux, macOS**) yang dibangun dengan **Rust + Tauri v2** dan antarmuka lokal (**Bootstrap 5 + Chart.js + Leaflet**).

RustLab menggabungkan kemampuan **eksplorasi & tabulasi data (ala Pandas/SPSS)**, **statistik inferensial & QA data**, **peta interaktif GeoJSON (Leaflet + Esri/OSM/Offline)**, **Knowledge Graph (RDF/TTL/DOT)**, serta **konversi & optimasi file** ke dalam satu executable ringan berukuran **~10 MB** yang hemat RAM, CPU, dan GPU, serta dapat berjalan **100% offline**.

**Pembuat:** Eko Teguh Widodo

![Tampilan RustLab IDE](screenshoot-rustlab.png)

---

## Fitur Utama

### 1. Project Hub & Format Proyek `.rlab`
- **Blank Project & Recent Projects**: buat proyek baru (`.rlab`), lanjutkan proyek terakhir, atau mulai dari *Starter Project Templates* (*Sales Dataset* & *Employees Dataset*).
- **Reproducible Transform Recipe**: seluruh langkah transformasi data (ubah tipe data, rumus kolom, rename, hapus null/duplikat) otomatis disimpan di `.rlab` dan dijalankan ulang saat proyek dibuka kembali.
- **Portable `.rlab` (Embed Data)**: opsi *Save Portable `.rlab`* mengompresi dataset aktif (Gzip + Base64 murni Rust) langsung ke dalam file proyek agar mudah dibagikan ke komputer lain.
- **Asosiasi File OS**: klik dua kali file `.rlab` (atau file data) untuk langsung membukanya di RustLab.

### 2. Universal Multi-Format Reader & Multi-Format Export
- **Tabular & Logs**: `.csv`, `.tsv`, `.psv`, `.xlsx`, `.xls`, `.xlsb`, `.ods`, `.json`, `.jsonl`, `.ndjson`, `.xml`, `.log`
- **Peta Spasial**: `.geojson` / GeoJSON `FeatureCollection`
- **Knowledge Graph**: `.ttl`, `.nt`, `.nq`, `.rdf`, `.owl`, `.dot`, `.gv` (Interactive Graph + Tabel Triples)
- **Dokumen & Gambar**: `.md` (Preview + Raw), `.txt`/kode sumber, `.png`, `.jpg`, `.webp`, `.svg`, `.gif`
- **Ekspor Multi-Format di Tiap Menu**: ekspor hasil Data Table, Summary, Cross-Tab, GroupBy, Pivot, Stats, Anomali, dan Duplikat ke **Excel (`.xlsx`)**, **CSV**, **JSON**, **TSV**, atau **Markdown (`.md`)** (serta PNG untuk grafik).

### 3. Eksplorasi & Analisis Data (Ala Pandas & SPSS)
- **Data Table**: pencarian global, filter multi-kondisi (`AND`/`OR`), sorting per kolom, format pemisah ribuan otomatis (`123,456`), dan paginasi cepat.
- **Multi-Variable Cross-Tab Studio**: *Drag & Drop* banyak variabel (2 arah, 3 arah, dst.) ke *Rows* / *Columns* / *Values*, pencarian variabel cepat untuk ratusan kolom, `Row %` / `Col %` / `Total %`, Heatmap, Chi-Square ($\chi^2$), Cramér's V, serta grafik *Stacked/Grouped Bar*.
- **Summary (`df.describe()`), GroupBy, Pivot Table & Visualisasi**: Bar, Line, Scatter, Histogram, Doughnut, Pie, dan Matriks Korelasi Pearson (`df.corr()`).
- **Tab `Stats & QA`**:
  - **Statistik Inferensial Murni Rust**: **Welch's t-Test**, **One-Way ANOVA**, dan **Regresi Linear** ($Y \sim X$, $R^2$, $r$, *p-value*).
  - **Deteksi Anomali & Outlier**: metode **IQR (`1.5×` / `3.0×`)** dan **Z-Score (`|z| > 2.5` / `3.0`)**.
  - **Deteksi Data Duplikat**: cek baris identik pada semua kolom atau berdasarkan kolom kunci tertentu, lengkap dengan hapus cepat.

### 4. Transformasi Data & Multi-Dataset
- **Ubah Tipe Data Variabel (`Text`, `Integer`, `Float`, `Boolean`, `Date`)**: bisa ubah **banyak variabel sekaligus** di tab Transform, atau klik langsung badge tipe data di sidebar kolom.
- **Computed Column, Pembersihan & Undo/Reset**: tambah kolom berbasis rumus matematika, isi nilai kosong (`mean`, `median`, `mode`, `zero`, `ffill`, kustom), hapus null/duplikat, rename/drop kolom.
- **Gabung Dataset (Multi-File)**: **Left Join**, **Inner Join**, **Outer Join** (berdasarkan kolom kunci), serta **Append** (tumpuk baris).

### 5. Peta Interaktif GeoJSON (Leaflet + Esri / OSM / Offline)
- Powered by **Leaflet.js lokal** dengan renderer `L.canvas()` yang ringan.
- Pilihan peta dasar: **Esri World Street**, **Esri World Imagery (Satelit)**, **Esri World Topographic**, **Esri Light Gray**, **OpenStreetMap**, **Carto Dark Matter**, dan **Offline (Vektor Lokal)**.
- **Interaksi Dua Arah**: klik poligon/fitur pada peta untuk melihat detail atribut di panel kanan; klik baris pada **Data Table** untuk langsung melompat & *zoom* ke poligon tersebut di peta.

### 6. Data Science IDE (ala RStudio / Positron), Local Assistant & Bilingual UI
- **Mode IDE & Split-Pane**: Folder Explorer di sidebar kiri (*Columns* ↔ *Files*), Multi-Tab Script Editor (`.sql`, `.py`, `.R`, `.js`, `.md`) dengan *line numbers*, *syntax highlighting* lokal, `Ctrl+F` Find & Replace, `Ctrl+S` Save, `Ctrl+Enter` Run (SQL bawaan RustLab + Python/R/Node lokal tanpa popup terminal), serta tata letak *Split-Pane* berdampingan dengan Data Studio.
- **2 Bahasa (Bilingual)**: **English (Default)** dan **Bahasa Indonesia** yang dapat diganti langsung di menu *Settings*.
- **Local Data Assistant**: asisten analisis data lokal (tanpa internet) khusus konteks dataset yang terbuka.
- **Pengaturan & Kustomisasi**: bahasa, tema Light/Dark, 5 warna aksen, 8 pilihan font lokal, ukuran font (13–18 px), kepadatan tabel, dan jumlah baris/halaman.
- **File Converter & Size Optimizer**: konversi & kompresi CSV/Excel/JSON/PDF/Gambar (Gzip Level 9, PDF FlateDecode, Lossless PNG/WebP, JPEG presets).

---

## Arsitektur & Efisiensi Resource
- **Tanpa Electron/Chromium**: memakai WebView native OS (**WebView2** / **WebKitGTK** / **WKWebView**), ukuran executable release hanya **~10 MB**.
- **String Interning (`Arc<str>`) & Streaming Reader**: hemat 40–75% RAM pada file besar, dengan Safe Mode, progress bar, dan tombol Cancel.
- **Kode Modular**: seluruh file sumber (`src/`, `ui/js/`, `ui/css/`, `ui/index.html`) dijaga **≤ 200 baris per file** agar mudah dibaca dan dirawat.

---

## Cara Menjalankan & Build Lintas-OS (Linux, macOS, Windows)

RustLab tidak memiliki ketergantungan khusus pada satu sistem operasi — seluruh kode Rust, WebView native, dialog file, dan aset UI berjalan lintas platform.

### Prasyarat per Sistem Operasi
1. **Rust & Cargo** (semua OS): instal melalui [rustup.rs](https://rustup.rs).
2. **Linux**:
   - **Ubuntu / Debian**:
     ```bash
     sudo apt update && sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
     ```
   - **Fedora**:
     ```bash
     sudo dnf install -y webkit2gtk4.1-devel openssl-devel curl wget file libappindicator-gtk3-devel librsvg2-devel
     ```
   - **Arch Linux**:
     ```bash
     sudo pacman -S --needed webkit2gtk-4.1 base-devel curl wget file openssl appmenu-gtk-module libappindicator-gtk3 librsvg
     ```
3. **macOS (Apple Silicon & Intel)**:
   ```bash
   xcode-select --install
   ```
4. **Windows (MSVC atau MinGW/GNU)**:
   - Direkomendasikan toolchain MSVC (*Visual Studio Build Tools*) + WebView2 (sudah bawaan Windows 10/11).
   - Jika memakai toolchain GNU (MinGW/w64devkit), pastikan folder `bin` (berisi `dlltool.exe`) sudah masuk ke `PATH`.

---

### 1. Menjalankan Langsung (Semua OS)
```bash
# Mode development
cargo run

# Mode release (performa optimal)
cargo run --release
```

### 2. Build Executable Standalone (Semua OS)
```bash
cargo build --release
```
Lokasi hasil executable:
- **Linux**: `target/release/rustlab`
- **macOS**: `target/release/rustlab`
- **Windows**: `target/release/rustlab.exe`

### 3. Build Installer Native OS (`.deb`, `.rpm`, `.AppImage`, `.dmg`, `.msi`, `.exe`)
Instal Tauri CLI v2 (cukup sekali saja di masing-masing OS):
```bash
cargo install tauri-cli --version "^2.0" --locked
```
Bangun paket installer:
```bash
cargo tauri build
```
Lokasi hasil bundle:
- **Linux**: `target/release/bundle/deb/*.deb`, `target/release/bundle/rpm/*.rpm`, dan `target/release/bundle/appimage/*.AppImage`
- **macOS**: `target/release/bundle/dmg/*.dmg` dan `target/release/bundle/macos/*.app`
- **Windows**: `target/release/bundle/msi/*.msi` dan `target/release/bundle/nsis/*-setup.exe`

### 4. Build Otomatis Semua OS via GitHub Actions
Repositori ini menyertakan workflow [.github/workflows/release.yml](.github/workflows/release.yml) yang otomatis menjalankan unit test dan mem-build installer **Linux + macOS (Apple Silicon & Intel) + Windows** secara paralel saat Anda mendorong tag rilis (mis. `git tag v0.1.0 && git push origin v0.1.0`) atau via *Run workflow* manual di GitHub Actions.

---

## Pengujian
```bash
cargo test
```

---

## Lisensi
Proyek ini dilisensikan di bawah **PolyForm Noncommercial License 1.0.0** — lihat berkas [LICENSE](LICENSE) untuk ketentuan lengkap.

- **Atribusi Wajib**: setiap penggunaan ulang, modifikasi, atau proyek turunan wajib mencantumkan nama pembuat (**Eko Teguh Widodo**) dan proyek asli (**RustLab**).
- **Non-Komersial**: gratis untuk keperluan pribadi, pendidikan, riset, dan non-komersial.
- **Komersialisasi**: seluruh hak komersial dimiliki oleh **Eko Teguh Widodo**. Penggunaan atau distribusi komersial oleh pihak lain memerlukan izin tertulis terlebih dahulu dari pemegang hak cipta.
