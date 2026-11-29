// Appends the Stats & QA tab (Inferential Statistics, Anomaly/Outlier Detection, Duplicate Detection).

window.RLViewsStats = (() => {
  const ic = (name, sz = 14) => window.RLIcons.get(name, sz);

  function mount() {
    const sec = document.createElement("section");
    sec.id = "tab-stats";
    sec.className = "tab-pane-custom flex-grow-1 overflow-auto p-3 d-none";
    sec.innerHTML = `
      <div class="row g-3">
        <!-- 1. INFERENTIAL STATISTICS -->
        <div class="col-12">
          <div class="card">
            <div class="card-header d-flex justify-content-between align-items-center flex-wrap gap-2">
              <span class="fw-semibold">Statistik Inferensial — t-Test, ANOVA &amp; Regresi Linear</span>
              <button id="btnExportStats" class="btn btn-outline-success btn-sm btn-icon-only d-none" title="Unduh Hasil Statistik (Excel / CSV / JSON / MD)">${ic("download")}</button>
            </div>
            <div class="card-body">
              <div class="row g-2 align-items-end mb-3">
                <div class="col-md-3">
                  <label for="stType" class="form-label tiny-label text-muted mb-1">Jenis Uji Statistik</label>
                  <select id="stType" class="form-select form-select-sm">
                    <option value="ttest">Welch's t-Test (2 Kelompok)</option>
                    <option value="anova">One-Way ANOVA (&ge;2 Kelompok)</option>
                    <option value="regression">Regresi Linear Sederhana (Y ~ X)</option>
                    <option value="multi_reg">Regresi Linear Berganda (Multi-X)</option>
                    <option value="mann_whitney">Mann-Whitney U (Non-Parametrik)</option>
                    <option value="kruskal">Kruskal-Wallis H (Non-Parametrik)</option>
                    <option value="normality">Uji Normalitas (Jarque-Bera)</option>
                  </select>
                </div>
                <div class="col-md-3">
                  <label for="stValCol" class="form-label tiny-label text-muted mb-1">Variabel Target Numerik (Y)</label>
                  <select id="stValCol" class="form-select form-select-sm"></select>
                </div>
                <div class="col-md-4" id="stGrpWrap">
                  <label for="stGrpCol" id="stGrpLabel" class="form-label tiny-label text-muted mb-1">Variabel Kelompok (Kategori)</label>
                  <select id="stGrpCol" class="form-select form-select-sm"></select>
                </div>
                <div class="col-md-2">
                  <button id="btnRunStats" class="btn btn-primary btn-sm w-100 btn-icon">${ic("play")} Hitung Uji</button>
                </div>
              </div>
              <div id="stMultiXWrap" class="mb-3 d-none">
                <div class="tiny-label text-muted fw-semibold mb-1">Pilih Beberapa Variabel Prediktor Numerik (X₁, X₂, ...)</div>
                <div id="stMultiXBox" class="d-flex flex-wrap gap-1 p-2 rounded border bg-body-tertiary overflow-auto" style="max-height:90px;"></div>
              </div>
              <div id="stSummaryBox" class="d-none mb-3"></div>
              <div id="stMetricsRow" class="row g-2 mb-3"></div>
              <div id="stTableWrap" class="table-responsive" style="max-height:280px;"></div>
            </div>
          </div>
        </div>

        <!-- 2. ANOMALY / OUTLIER DETECTION -->
        <div class="col-12 col-xl-6">
          <div class="card h-100">
            <div class="card-header d-flex justify-content-between align-items-center">
              <span class="fw-semibold">Deteksi Anomali &amp; Outlier</span>
              <button id="btnExportAnomaly" class="btn btn-outline-success btn-sm btn-icon-only d-none" title="Unduh Daftar Anomali">${ic("download")}</button>
            </div>
            <div class="card-body">
              <p class="small text-muted mb-2">Temukan nilai ekstrem yang jauh di luar pola normal menggunakan metode IQR atau Z-Score.</p>
              <div class="row g-2 align-items-end mb-3">
                <div class="col-5">
                  <label for="anCol" class="form-label tiny-label text-muted mb-1">Kolom Numerik</label>
                  <select id="anCol" class="form-select form-select-sm"></select>
                </div>
                <div class="col-4">
                  <label for="anMethod" class="form-label tiny-label text-muted mb-1">Metode &amp; Ambang</label>
                  <select id="anMethod" class="form-select form-select-sm">
                    <option value="iqr:1.5">IQR (1.5&times; Standar)</option>
                    <option value="iqr:3.0">IQR (3.0&times; Ekstrem)</option>
                    <option value="zscore:3.0">Z-Score (|z| &gt; 3.0)</option>
                    <option value="zscore:2.5">Z-Score (|z| &gt; 2.5)</option>
                  </select>
                </div>
                <div class="col-3">
                  <button id="btnRunAnomaly" class="btn btn-primary btn-sm w-100 btn-icon">${ic("play")} Deteksi</button>
                </div>
              </div>
              <div id="anSummaryBox" class="small mb-2"></div>
              <div id="anTableWrap" class="table-responsive" style="max-height:300px;"></div>
            </div>
          </div>
        </div>

        <!-- 3. DUPLICATE DETECTION -->
        <div class="col-12 col-xl-6">
          <div class="card h-100">
            <div class="card-header d-flex justify-content-between align-items-center">
              <span class="fw-semibold">Deteksi Data Duplikat</span>
              <div class="d-flex gap-1">
                <button id="btnRemoveDupQuick" class="btn btn-outline-danger btn-sm btn-icon d-none" title="Hapus baris duplikat dari dataset">${ic("trash")} Hapus</button>
                <button id="btnExportDup" class="btn btn-outline-success btn-sm btn-icon-only d-none" title="Unduh Daftar Duplikat">${ic("download")}</button>
              </div>
            </div>
            <div class="card-body">
              <p class="small text-muted mb-2">Periksa baris ganda pada seluruh kolom atau berdasarkan satu kolom kunci tertentu (mis. ID / email).</p>
              <div class="row g-2 align-items-end mb-3">
                <div class="col-8">
                  <label for="dupCol" class="form-label tiny-label text-muted mb-1">Cakupan Pengecekan Duplikat</label>
                  <select id="dupCol" class="form-select form-select-sm"></select>
                </div>
                <div class="col-4">
                  <button id="btnRunDup" class="btn btn-primary btn-sm w-100 btn-icon">${ic("play")} Cek Duplikat</button>
                </div>
              </div>
              <div id="dupSummaryBox" class="small mb-2"></div>
              <div id="dupTableWrap" class="table-responsive" style="max-height:300px;"></div>
            </div>
          </div>
        </div>
      </div>
    `;
    document.getElementById("workspace").appendChild(sec);
  }

  return { mount };
})();
