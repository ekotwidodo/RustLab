// Appends the SQL & Labs tab: Local SQL Query Console, Time-Series Resampling, and K-Means Clustering.

window.RLViewsSql = (() => {
  const ic = (name, sz = 14) => window.RLIcons.get(name, sz);

  function mount() {
    const sec = document.createElement("section");
    sec.id = "tab-sql";
    sec.className = "tab-pane-custom flex-grow-1 overflow-auto p-3 d-none";
    sec.innerHTML = `
      <div class="row g-3">
        <!-- 1. LOCAL SQL QUERY CONSOLE -->
        <div class="col-12">
          <div class="card">
            <div class="card-header d-flex justify-content-between align-items-center flex-wrap gap-2">
              <span class="fw-semibold">SQL Query Console Lokal — <code>SELECT ... FROM data</code></span>
              <div class="d-flex gap-1">
                <button id="btnExportSql" class="btn btn-outline-success btn-sm btn-icon-only d-none" title="Unduh Hasil SQL (Excel / CSV / JSON / MD)">${ic("download")}</button>
                <button id="btnRunSql" class="btn btn-primary btn-sm btn-icon">${ic("play")} Jalankan SQL</button>
              </div>
            </div>
            <div class="card-body">
              <div id="sqlExampleChips" class="d-flex flex-wrap gap-1 mb-2"></div>
              <textarea id="sqlInput" class="form-control form-control-sm font-monospace mb-2" rows="3" placeholder="SELECT * FROM data LIMIT 50"></textarea>
              <div id="sqlInfoBar" class="small text-muted mb-2"></div>
              <div id="sqlResultWrap" class="table-responsive" style="max-height:300px;"></div>
            </div>
          </div>
        </div>

        <!-- 2. TIME-SERIES ANALYSIS -->
        <div class="col-12 col-xl-6">
          <div class="card h-100">
            <div class="card-header d-flex justify-content-between align-items-center">
              <span class="fw-semibold">Analisis Time-Series (Resampling &amp; Moving Average)</span>
              <button id="btnExportTs" class="btn btn-outline-success btn-sm btn-icon-only d-none" title="Unduh Hasil Time-Series">${ic("download")}</button>
            </div>
            <div class="card-body">
              <div class="row g-2 mb-2">
                <div class="col-6"><label for="tsDateCol" class="form-label tiny-label text-muted mb-1">Kolom Tanggal</label><select id="tsDateCol" class="form-select form-select-sm"></select></div>
                <div class="col-6"><label for="tsValCol" class="form-label tiny-label text-muted mb-1">Kolom Nilai Numerik</label><select id="tsValCol" class="form-select form-select-sm"></select></div>
              </div>
              <div class="row g-2 align-items-end mb-3">
                <div class="col-4"><label for="tsFreq" class="form-label tiny-label text-muted mb-1">Periode</label><select id="tsFreq" class="form-select form-select-sm"><option value="month">Bulanan</option><option value="day">Harian</option><option value="quarter">Kuartalan</option><option value="year">Tahunan</option></select></div>
                <div class="col-3"><label for="tsAgg" class="form-label tiny-label text-muted mb-1">Agregasi</label><select id="tsAgg" class="form-select form-select-sm"><option value="sum">Sum</option><option value="mean">Mean</option><option value="count">Count</option></select></div>
                <div class="col-2"><label for="tsMa" class="form-label tiny-label text-muted mb-1">MA</label><input id="tsMa" type="number" class="form-control form-control-sm" value="3" min="2" max="24" /></div>
                <div class="col-3"><button id="btnRunTs" class="btn btn-primary btn-sm w-100 btn-icon">${ic("play")} Hitung</button></div>
              </div>
              <div id="tsResultWrap" class="table-responsive" style="max-height:280px;"></div>
            </div>
          </div>
        </div>

        <!-- 3. K-MEANS CLUSTERING -->
        <div class="col-12 col-xl-6">
          <div class="card h-100">
            <div class="card-header d-flex justify-content-between align-items-center">
              <span class="fw-semibold">K-Means Clustering (Otomatis Tambah Kolom Cluster)</span>
              <button id="btnExportKm" class="btn btn-outline-success btn-sm btn-icon-only d-none" title="Unduh Ringkasan Cluster">${ic("download")}</button>
            </div>
            <div class="card-body">
              <div class="tiny-label text-muted fw-semibold mb-1">Pilih Fitur Numerik untuk Clustering</div>
              <div id="kmColList" class="d-flex flex-wrap gap-1 p-2 rounded border bg-body-tertiary overflow-auto mb-2" style="max-height:95px;"></div>
              <div class="row g-2 align-items-end mb-3">
                <div class="col-3"><label for="kmK" class="form-label tiny-label text-muted mb-1">Jumlah K</label><input id="kmK" type="number" class="form-control form-control-sm" value="3" min="2" max="12" /></div>
                <div class="col-5"><label for="kmOutCol" class="form-label tiny-label text-muted mb-1">Nama Kolom Hasil</label><input id="kmOutCol" type="text" class="form-control form-control-sm" value="cluster_id" /></div>
                <div class="col-4"><button id="btnRunKm" class="btn btn-primary btn-sm w-100 btn-icon">${ic("play")} Jalankan</button></div>
              </div>
              <div id="kmResultWrap" class="table-responsive" style="max-height:240px;"></div>
            </div>
          </div>
        </div>
      </div>
    `;
    document.getElementById("workspace").appendChild(sec);
  }

  return { mount };
})();
