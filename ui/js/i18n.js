// Lightweight 100% Offline i18n Engine: English (default) & Bahasa Indonesia.
// Switches UI text live without page reload via selector + text-node mapping.

window.RLI18n = (() => {
  const LANG_KEY = "rustlab_lang_v1";
  let current = localStorage.getItem(LANG_KEY) || "en";

  // Direct ID -> [English, Indonesian] textContent or placeholder translations
  const BY_ID = {
    btnAddFilter: ["Filter", "Filter"],
    btnCtRun: ["Compute", "Hitung"],
    btnRunGroupBy: ["Run GroupBy", "Jalankan GroupBy"],
    btnRunPivot: ["Build Pivot Table", "Buat Pivot Table"],
    btnRenderChart: ["Render", "Tampilkan"],
    btnRunStats: ["Run Test", "Hitung Uji"],
    btnRunAnomaly: ["Detect", "Deteksi"],
    btnRunDup: ["Check Duplicates", "Cek Duplikat"],
    btnRunSql: ["Run SQL", "Jalankan SQL"],
    btnRunTs: ["Compute", "Hitung"],
    btnRunKm: ["Run Clustering", "Jalankan"],
    btnAddComputedCol: ["Add Column", "Tambah Kolom"],
    btnFillNulls: ["Fill Missing Values", "Isi Nilai Kosong"],
    btnDropNulls: ["Drop Nulls", "Drop Null"],
    btnDropDups: ["Remove Duplicates", "Hapus Duplikat"],
    btnCastCol: ["Change Data Type", "Ubah Tipe Data"],
    btnRenameCol: ["Rename", "Rename"],
    btnDropCol: ["Drop Column", "Hapus Kolom"],
    btnRunMerge: ["Merge Datasets", "Gabungkan"],
    btnExportHtmlReport: ["HTML Report", "Laporan HTML"],
    btnMapJoinToggle: ["Join Data", "Join Data"],
    btnMapPickTable: ["Pick CSV/Excel", "Pilih CSV/Excel"],
    btnMapJoinRun: ["Join to Map", "Gabungkan ke Peta"],
    btnIdeRun: ["Run", "Jalankan"],
    btnAgentSend: ["Send", "Kirim"],
    btnResetSettings: ["Reset Default", "Reset Default"],
    menuNewBlankProject: ["New Blank Project (.rlab)", "Proyek Kosong Baru (.rlab)"],
    menuOpenProject: ["Open Project (.rlab)...", "Buka Proyek (.rlab)..."],
    menuSaveProject: ["Save Project", "Simpan Proyek"],
    menuSaveProjectAs: ["Save Project As...", "Simpan Proyek Sebagai..."],
    menuSavePortable: ["Save Portable .rlab (Embed Data)", "Simpan .rlab Portabel (Tanam Data)"],
    menuCloseProject: ["Close Project", "Tutup Proyek"],
    menuProjectHub: ["Project Hub", "Beranda Proyek"],
    menuExitApp: ["Exit RustLab", "Keluar RustLab"],
  };

  // Exact Indonesian -> English phrase map applied to labels, headings, and card headers
  const PHRASES = [
    ["Buka proyek .rlab, mulai proyek baru, atau pilih contoh data.", "Open an .rlab project, start a new workspace, or pick a sample dataset."],
    ["Buat file proyek .rlab baru di folder pilihan Anda.", "Create a new .rlab project file in your chosen folder."],
    ["Lanjutkan proyek tersimpan beserta filter & tabulasi.", "Resume a saved project with its filters, transforms & tables."],
    ["Buka langsung CSV, Excel, JSON, TTL, Markdown, atau gambar.", "Open CSV, Excel, JSON, GeoJSON, TTL, Markdown, or images directly."],
    ["Pengaturan & Kustomisasi", "Settings & Customization"],
    ["Bahasa Antarmuka", "Interface Language"],
    ["Tema Tampilan", "Appearance Theme"],
    ["Warna Aksen", "Accent Color"],
    ["Font Aplikasi & Tabel", "App & Table Font"],
    ["Ukuran Font", "Font Size"],
    ["Kepadatan Tabel", "Table Density"],
    ["Baris Default / Halaman", "Default Rows / Page"],
    ["Peta Dasar:", "Basemap:"],
    ["Warna Atribut:", "Color By:"],
    ["Detail Fitur Peta", "Map Feature Details"],
    ["Logika:", "Logic:"],
    ["Baris/Hal:", "Rows/Page:"],
    ["Statistik Deskriptif — df.describe()", "Descriptive Statistics — df.describe()"],
    ["Profil Kolom & Nilai Terbanyak", "Column Profiles & Top Values"],
    ["Fungsi Agregasi", "Aggregation"],
    ["Bobot / Weight", "Survey Weight"],
    ["Format Tampilan", "Display Mode"],
    ["Jenis Grafik", "Chart Type"],
    ["Hasil Matriks Tabulasi", "Cross-Tab Matrix Result"],
    ["Grafik Visual Tabulasi", "Cross-Tab Visualization"],
    ["Kelompokkan Berdasarkan (Kolom 1)", "Group By (Column 1)"],
    ["Sub-Kelompok (Kolom 2, Opsional)", "Sub-Group (Column 2, Optional)"],
    ["Kolom Nilai yang Dihitung", "Value Column"],
    ["Baris Tabel (Index)", "Row Index"],
    ["Header Kolom (Pivot)", "Column Header (Pivot)"],
    ["Kolom Nilai (Values)", "Value Column (Values)"],
    ["Visualisasi Grafik", "Chart Visualization"],
    ["Sumbu X (Kategori / Nilai)", "X-Axis (Category / Value)"],
    ["Sumbu Y (Kolom Numerik)", "Y-Axis (Numeric Column)"],
    ["Jumlah Bins", "Bins"],
    ["Matriks Korelasi — df.corr() (Pearson r)", "Correlation Matrix — df.corr() (Pearson r)"],
    ["Statistik Inferensial — t-Test, ANOVA & Regresi Linear", "Inferential Statistics — t-Test, ANOVA & Regression"],
    ["Jenis Uji Statistik", "Statistical Test"],
    ["Variabel Target Numerik (Y)", "Numeric Target Variable (Y)"],
    ["Variabel Kelompok (Kategori)", "Grouping Variable (Category)"],
    ["Deteksi Anomali & Outlier", "Anomaly & Outlier Detection"],
    ["Kolom Numerik", "Numeric Column"],
    ["Metode & Ambang", "Method & Threshold"],
    ["Deteksi Data Duplikat", "Duplicate Detection"],
    ["Cakupan Pengecekan Duplikat", "Duplicate Check Scope"],
    ["SQL Query Console Lokal — SELECT ... FROM data", "Local SQL Query Console — SELECT ... FROM data"],
    ["Analisis Time-Series (Resampling & Moving Average)", "Time-Series Analysis (Resampling & Moving Average)"],
    ["Kolom Tanggal", "Date Column"],
    ["Kolom Nilai Numerik", "Numeric Value Column"],
    ["Periode", "Frequency"],
    ["Agregasi", "Aggregation"],
    ["K-Means Clustering (Otomatis Tambah Kolom Cluster)", "K-Means Clustering (Auto-Adds Cluster Column)"],
    ["Pilih Fitur Numerik untuk Clustering", "Select Numeric Features for Clustering"],
    ["Jumlah K", "Clusters (K)"],
    ["Nama Kolom Hasil", "Output Column Name"],
    ["Tambah Kolom Formula (Computed Column)", "Add Computed Column (Formula)"],
    ["Nama Kolom Baru", "New Column Name"],
    ["Pembersihan Data (Null & Duplikat)", "Data Cleaning (Nulls & Duplicates)"],
    ["Kolom Target", "Target Column"],
    ["Metode Pengisian", "Fill Strategy"],
    ["Nilai Kustom", "Custom Value"],
    ["Hapus Baris Kosong pada Kolom", "Drop Null Rows in Column"],
    ["Kelola Kolom — Ubah Tipe Data (Multi-Variabel), Rename, atau Hapus", "Manage Columns — Batch Cast Type, Rename, or Drop"],
    ["Ubah Tipe Data Variabel Terpilih ke", "Cast Selected Variables to"],
    ["Pilih Kolom (Rename / Hapus)", "Select Column (Rename / Drop)"],
    ["Nama Kolom Baru (untuk Rename)", "New Column Name (for Rename)"],
    ["Gabung Dataset — Join / Merge & Append (Multi-File)", "Merge Datasets — Join & Append (Multi-File)"],
    ["File Dataset Kedua (CSV / Excel / JSON)", "Second Dataset File (CSV / Excel / JSON)"],
    ["Metode Gabung", "Merge Mode"],
    ["Kunci Dataset Aktif", "Active Dataset Key"],
    ["Kunci File Kedua", "Second File Key"],
    ["Belum ada folder", "No folder open"],
    ["Pembuat:", "Author:"],
  ];

  function setBtnLabel(el, text) {
    if (!el) return;
    const svg = el.querySelector("svg");
    if (svg) {
      el.innerHTML = "";
      el.appendChild(svg);
      el.append(" " + text);
    } else {
      el.textContent = text;
    }
  }

  function apply(lang) {
    current = lang === "id" ? "id" : "en";
    localStorage.setItem(LANG_KEY, current);
    document.documentElement.lang = current;

    // 1. Update registered element IDs
    const idx = current === "id" ? 1 : 0;
    for (const [id, pair] of Object.entries(BY_ID)) {
      const el = document.getElementById(id);
      if (el) setBtnLabel(el, pair[idx]);
    }

    // 2. Walk labels, headings, card headers, paragraphs, and strong tags for phrase pairs
    const targets = document.querySelectorAll("label, .card-header, .modal-title, h4, h5, h6, .tiny-label, #emptyState .text-muted, #aboutModal strong");
    for (const el of targets) {
      if (el.children.length > 1 && !el.classList.contains("card-header")) continue;
      const cur = el.textContent.replace(/\s+/g, " ").trim();
      for (const [idTxt, enTxt] of PHRASES) {
        const from = current === "en" ? idTxt : enTxt;
        const to = current === "en" ? enTxt : idTxt;
        if (cur === from) {
          if (el.querySelector("svg")) setBtnLabel(el, to);
          else el.textContent = to;
          break;
        }
      }
    }
  }

  function getLang() { return current; }
  function t(en, id) { return current === "id" ? id : en; }

  return { apply, getLang, t };
})();
