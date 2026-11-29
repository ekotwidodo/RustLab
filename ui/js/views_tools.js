// Appends GroupBy & Pivot, Visualizations, and Transform tabs with clear labels & guidance on every dropdown.

window.RLViewsTools = (() => {
  const ic = (name, sz = 14) => window.RLIcons.get(name, sz);

  function mount() {
    const frag = document.createElement("div");
    frag.className = "d-contents";
    frag.innerHTML = `
      <!-- TAB: GROUPBY & PIVOT -->
      <section id="tab-groupby" class="tab-pane-custom flex-grow-1 overflow-auto p-3 d-none">
        <div class="row g-3">
          <div class="col-12 col-xl-6"><div class="card h-100">
            <div class="card-header fw-semibold">GroupBy &amp; Agregasi — <code>df.groupby().agg()</code></div>
            <div class="card-body">
              <p class="small text-muted mb-3">Kelompokkan baris berdasarkan 1–2 kolom kategori, lalu hitung ringkasan nilai kolom target.</p>
              <div class="row g-2 mb-2">
                <div class="col-6"><label for="gbCol1" class="form-label tiny-label text-muted mb-1">Kelompokkan Berdasarkan (Kolom 1)</label><select id="gbCol1" class="form-select form-select-sm"></select></div>
                <div class="col-6"><label for="gbCol2" class="form-label tiny-label text-muted mb-1">Sub-Kelompok (Kolom 2, Opsional)</label><select id="gbCol2" class="form-select form-select-sm"></select></div>
              </div>
              <div class="row g-2 mb-3">
                <div class="col-6"><label for="gbAggCol" class="form-label tiny-label text-muted mb-1">Kolom Nilai yang Dihitung</label><select id="gbAggCol" class="form-select form-select-sm"></select></div>
                <div class="col-6"><label for="gbAggFunc" class="form-label tiny-label text-muted mb-1">Fungsi Agregasi</label><select id="gbAggFunc" class="form-select form-select-sm"><option value="sum">sum (Total)</option><option value="mean">mean (Rata-rata)</option><option value="median">median (Nilai Tengah)</option><option value="count">count (Jumlah Baris)</option><option value="min">min (Terkecil)</option><option value="max">max (Terbesar)</option><option value="std">std (Simpangan Baku)</option><option value="nunique">nunique (Jumlah Unik)</option></select></div>
              </div>
              <div class="d-flex gap-2">
                <button id="btnRunGroupBy" class="btn btn-primary btn-sm btn-icon">${ic("play")} Jalankan GroupBy</button>
                <button id="btnExportGroupBy" class="btn btn-outline-success btn-sm btn-icon-only d-none" title="Ekspor Hasil GroupBy ke CSV">${ic("download")}</button>
              </div>
              <div id="gbResultWrap" class="table-responsive mt-3" style="max-height:340px;"></div>
            </div>
          </div></div>

          <div class="col-12 col-xl-6"><div class="card h-100">
            <div class="card-header fw-semibold">Pivot Table — <code>pd.pivot_table()</code></div>
            <div class="card-body">
              <p class="small text-muted mb-3">Buat tabel silang 2 dimensi dengan memilih variabel baris (Index), variabel kolom, dan metrik nilainya.</p>
              <div class="row g-2 mb-2">
                <div class="col-6"><label for="pivIndex" class="form-label tiny-label text-muted mb-1">Baris Tabel (Index)</label><select id="pivIndex" class="form-select form-select-sm"></select></div>
                <div class="col-6"><label for="pivCol" class="form-label tiny-label text-muted mb-1">Header Kolom (Pivot)</label><select id="pivCol" class="form-select form-select-sm"></select></div>
              </div>
              <div class="row g-2 mb-3">
                <div class="col-6"><label for="pivVal" class="form-label tiny-label text-muted mb-1">Kolom Nilai (Values)</label><select id="pivVal" class="form-select form-select-sm"></select></div>
                <div class="col-6"><label for="pivFunc" class="form-label tiny-label text-muted mb-1">Fungsi Agregasi</label><select id="pivFunc" class="form-select form-select-sm"><option value="sum">sum (Total)</option><option value="mean">mean (Rata-rata)</option><option value="count">count (Frekuensi)</option><option value="min">min (Terkecil)</option><option value="max">max (Terbesar)</option></select></div>
              </div>
              <div class="d-flex gap-2">
                <button id="btnRunPivot" class="btn btn-primary btn-sm btn-icon">${ic("play")} Buat Pivot Table</button>
                <button id="btnExportPivot" class="btn btn-outline-success btn-sm btn-icon-only d-none" title="Ekspor Pivot Table ke CSV">${ic("download")}</button>
              </div>
              <div id="pivResultWrap" class="table-responsive mt-3" style="max-height:340px;"></div>
            </div>
          </div></div>
        </div>
      </section>

      <!-- TAB: VISUALIZATIONS & CORRELATION -->
      <section id="tab-viz" class="tab-pane-custom flex-grow-1 overflow-auto p-3 d-none">
        <div class="card mb-4">
          <div class="card-header d-flex justify-content-between align-items-center flex-wrap gap-2">
            <span class="fw-semibold">Visualisasi Grafik</span>
            <div class="d-flex align-items-center gap-2"><span id="scatterCorrBadge" class="badge text-bg-info d-none"></span><button id="btnDownloadChart" class="btn btn-outline-secondary btn-sm btn-icon-only" title="Unduh Grafik PNG">${ic("download")}</button></div>
          </div>
          <div class="card-body">
            <div class="row g-2 align-items-end mb-3">
              <div class="col-md-2"><label for="vizType" class="form-label tiny-label text-muted mb-1">Jenis Grafik</label><select id="vizType" class="form-select form-select-sm"><option value="bar">Bar Chart</option><option value="line">Line Chart</option><option value="scatter">Scatter Plot</option><option value="histogram">Histogram</option><option value="doughnut">Doughnut</option><option value="pie">Pie Chart</option></select></div>
              <div class="col-md-3"><label for="vizX" class="form-label tiny-label text-muted mb-1">Sumbu X (Kategori / Nilai)</label><select id="vizX" class="form-select form-select-sm"></select></div>
              <div class="col-md-3" id="vizYWrap"><label for="vizY" class="form-label tiny-label text-muted mb-1">Sumbu Y (Kolom Numerik)</label><select id="vizY" class="form-select form-select-sm"></select></div>
              <div class="col-md-2" id="vizAggWrap"><label for="vizAgg" class="form-label tiny-label text-muted mb-1">Fungsi Agregasi</label><select id="vizAgg" class="form-select form-select-sm"><option value="sum">sum</option><option value="mean">mean</option><option value="count">count</option><option value="min">min</option><option value="max">max</option></select></div>
              <div class="col-md-2 d-none" id="vizBinsWrap"><label for="vizBins" class="form-label tiny-label text-muted mb-1">Jumlah Bins</label><input id="vizBins" type="number" class="form-control form-control-sm" value="15" min="3" max="50" /></div>
              <div class="col-md-2"><button id="btnRenderChart" class="btn btn-primary btn-sm w-100 btn-icon">${ic("play")} Tampilkan</button></div>
            </div>
            <div class="chart-canvas-wrap"><canvas id="mainChartCanvas"></canvas></div>
          </div>
        </div>
        <div class="card">
          <div class="card-header d-flex justify-content-between align-items-center"><span class="fw-semibold">Matriks Korelasi — <code>df.corr()</code> (Pearson r)</span><button id="btnRefreshCorr" class="btn btn-outline-secondary btn-sm btn-icon-only" title="Hitung Ulang Korelasi">${ic("refresh")}</button></div>
          <div class="card-body"><div id="corrMatrixWrap" class="table-responsive"></div></div>
        </div>
      </section>

      <!-- TAB: TRANSFORM & CLEAN -->
      <section id="tab-transform" class="tab-pane-custom flex-grow-1 overflow-auto p-3 d-none">
        <div class="row g-3">
          <div class="col-12 col-lg-6"><div class="card h-100"><div class="card-header fw-semibold">Tambah Kolom Formula (Computed Column)</div><div class="card-body">
            <label for="tfNewColName" class="form-label tiny-label text-muted mb-1">Nama Kolom Baru</label>
            <input id="tfNewColName" type="text" class="form-control form-control-sm mb-2" placeholder="Contoh: profit_margin" />
            <label for="tfExpr" class="form-label tiny-label text-muted mb-1">Rumus Matematika (klik chip kolom di bawah untuk menyisipkan)</label>
            <input id="tfExpr" type="text" class="form-control form-control-sm font-monospace mb-2" placeholder="Contoh: (revenue - cost) / revenue * 100" />
            <div id="numericColChips" class="d-flex flex-wrap gap-1 mb-3"></div>
            <button id="btnAddComputedCol" class="btn btn-primary btn-sm btn-icon">${ic("plus")} Tambah Kolom</button>
          </div></div></div>
          <div class="col-12 col-lg-6"><div class="card h-100"><div class="card-header fw-semibold">Pembersihan Data (Null &amp; Duplikat)</div><div class="card-body">
            <div class="row g-2 mb-2">
              <div class="col-4"><label for="tfFillCol" class="form-label tiny-label text-muted mb-1">Kolom Target</label><select id="tfFillCol" class="form-select form-select-sm"></select></div>
              <div class="col-4"><label for="tfFillStrategy" class="form-label tiny-label text-muted mb-1">Metode Pengisian</label><select id="tfFillStrategy" class="form-select form-select-sm"><option value="mean">Mean</option><option value="median">Median</option><option value="mode">Mode</option><option value="zero">Nol (0)</option><option value="ffill">Forward Fill</option><option value="custom">Nilai Kustom</option></select></div>
              <div class="col-4"><label for="tfFillCustom" class="form-label tiny-label text-muted mb-1">Nilai Kustom</label><input id="tfFillCustom" type="text" class="form-control form-control-sm" placeholder="Jika kustom..." disabled /></div>
            </div>
            <button id="btnFillNulls" class="btn btn-outline-primary btn-sm btn-icon mb-3">${ic("sparkles")} Isi Nilai Kosong</button>
            <div class="row g-2 align-items-end pt-2 border-top">
              <div class="col-6"><label for="tfDropNullCol" class="form-label tiny-label text-muted mb-1">Hapus Baris Kosong pada Kolom</label><select id="tfDropNullCol" class="form-select form-select-sm"></select></div>
              <div class="col-6 d-flex gap-1"><button id="btnDropNulls" class="btn btn-outline-warning btn-sm btn-icon">${ic("trash")} Drop Null</button><button id="btnDropDups" class="btn btn-outline-danger btn-sm btn-icon">${ic("trash")} Hapus Duplikat</button></div>
            </div>
          </div></div></div>
          <div class="col-12"><div class="card"><div class="card-header fw-semibold">Kelola Kolom — Ubah Tipe Data (Multi-Variabel), Rename, atau Hapus</div><div class="card-body">
            <div class="mb-2 d-flex align-items-center justify-content-between flex-wrap gap-2">
              <span class="tiny-label text-muted fw-semibold">Pilih Satu atau Banyak Variabel untuk Diubah Tipe Datanya <span id="tfCastSelectedBadge" class="badge text-bg-primary ms-1">0 dipilih</span></span>
              <div class="d-flex align-items-center gap-1">
                <input id="tfCastSearch" type="search" class="form-control form-control-sm" style="max-width:190px;" placeholder="Cari variabel..." />
                <button id="btnCastSelectAll" type="button" class="btn btn-outline-secondary btn-sm btn-icon" title="Pilih semua yang tampil">${ic("plus")} Semua</button>
                <button id="btnCastClearAll" type="button" class="btn btn-outline-secondary btn-sm btn-icon-only" title="Batal pilih semua">${ic("x")}</button>
              </div>
            </div>
            <div id="tfCastColList" class="d-flex flex-wrap gap-1 p-2 rounded border bg-body-tertiary overflow-auto mb-2" style="max-height:115px;"></div>
            <div class="row g-2 align-items-end mb-3">
              <div class="col-md-5"><label for="tfCastType" class="form-label tiny-label text-muted mb-1">Ubah Tipe Data Variabel Terpilih ke</label><select id="tfCastType" class="form-select form-select-sm"><option value="Text">Text (Teks / Kategori)</option><option value="Integer">Integer (Bilangan Bulat)</option><option value="Float">Float (Desimal)</option><option value="Boolean">Boolean (True/False)</option><option value="Date">Date (Tanggal)</option></select></div>
              <div class="col-md-4"><button id="btnCastCol" class="btn btn-primary btn-sm btn-icon">${ic("refresh")} Ubah Tipe Data</button></div>
            </div>
            <div class="row g-2 align-items-end pt-2 border-top">
              <div class="col-md-4"><label for="tfManageCol" class="form-label tiny-label text-muted mb-1">Pilih Kolom (Rename / Hapus)</label><select id="tfManageCol" class="form-select form-select-sm"></select></div>
              <div class="col-md-4"><label for="tfRenameVal" class="form-label tiny-label text-muted mb-1">Nama Kolom Baru (untuk Rename)</label><input id="tfRenameVal" type="text" class="form-control form-control-sm" placeholder="Masukkan nama baru..." /></div>
              <div class="col-md-4 d-flex gap-2"><button id="btnRenameCol" class="btn btn-outline-primary btn-sm btn-icon">${ic("edit")} Rename</button><button id="btnDropCol" class="btn btn-outline-danger btn-sm btn-icon">${ic("trash")} Hapus Kolom</button></div>
            </div>
          </div></div></div>
          <div class="col-12"><div class="card"><div class="card-header fw-semibold">Gabung Dataset — Join / Merge &amp; Append (Multi-File)</div><div class="card-body">
            <div class="row g-2 align-items-end">
              <div class="col-md-4"><label class="form-label tiny-label text-muted mb-1">File Dataset Kedua (CSV / Excel / JSON)</label><div class="input-group input-group-sm"><input id="mgFilePath" type="text" class="form-control" readonly placeholder="Pilih file kedua..." /><button id="btnMgPickFile" type="button" class="btn btn-outline-primary btn-icon">${ic("folder")} Pilih</button></div></div>
              <div class="col-md-2"><label for="mgMode" class="form-label tiny-label text-muted mb-1">Metode Gabung</label><select id="mgMode" class="form-select form-select-sm"><option value="left">Left Join</option><option value="inner">Inner Join</option><option value="outer">Outer Join</option><option value="append">Append (Tumpuk Baris)</option></select></div>
              <div class="col-md-2"><label for="mgLeftKey" class="form-label tiny-label text-muted mb-1">Kunci Dataset Aktif</label><select id="mgLeftKey" class="form-select form-select-sm"></select></div>
              <div class="col-md-2"><label for="mgRightKey" class="form-label tiny-label text-muted mb-1">Kunci File Kedua</label><select id="mgRightKey" class="form-select form-select-sm"><option value="">-- Pilih File --</option></select></div>
              <div class="col-md-2"><button id="btnRunMerge" type="button" class="btn btn-primary btn-sm w-100 btn-icon" disabled>${ic("play")} Gabungkan</button></div>
            </div>
          </div></div></div>
        </div>
      </section>
    `;
    const ws = document.getElementById("workspace");
    while (frag.firstElementChild) ws.appendChild(frag.firstElementChild);
  }

  return { mount };
})();
