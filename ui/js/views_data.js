// Renders Workspace tab navigation + Map, Graph, Data Table, Summary, and Cross-Tab views
// with clear labels on every dropdown so users always know what each control does.

window.RLViewsData = (() => {
  const ic = (name, sz = 14) => window.RLIcons.get(name, sz);

  function mount() {
    document.getElementById("workspace").innerHTML = `
      <div id="workspaceTabBar" class="px-2 border-bottom d-flex align-items-center justify-content-between gap-2" style="height:28px;">
        <ul class="nav nav-pills nav-sm gap-1 d-none" id="mainTabs">
          <li class="nav-item d-none" id="tabBtnMapWrap"><button class="nav-link" data-tab="map">${ic("map")} Map</button></li>
          <li class="nav-item d-none" id="tabBtnGraphWrap"><button class="nav-link" data-tab="graph">${ic("graph")} Graph</button></li>
          <li class="nav-item"><button class="nav-link active" data-tab="explorer">${ic("table")} Data Table</button></li>
          <li class="nav-item"><button class="nav-link" data-tab="summary">${ic("sparkles")} Summary</button></li>
          <li class="nav-item"><button class="nav-link" data-tab="crosstab">${ic("grid")} Cross-Tab</button></li>
          <li class="nav-item"><button class="nav-link" data-tab="groupby">${ic("filter")} GroupBy &amp; Pivot</button></li>
          <li class="nav-item"><button class="nav-link" data-tab="viz">${ic("chart")} Visuals</button></li>
          <li class="nav-item"><button class="nav-link" data-tab="stats">${ic("sparkles")} Stats &amp; QA</button></li>
          <li class="nav-item"><button class="nav-link" data-tab="sql">${ic("code")} SQL &amp; Labs</button></li>
          <li class="nav-item"><button class="nav-link" data-tab="transform">${ic("sliders")} Transform</button></li>
        </ul>
        <div class="d-flex align-items-center gap-2 small">
          <span class="text-muted tiny-label text-uppercase">View:</span>
          <span id="activeViewBreadcrumb" class="fw-semibold small">Data Table</span>
        </div>
        <div class="d-flex align-items-center gap-2">
          <div id="tabBusyIndicator" class="d-none align-items-center gap-1 small text-primary">
            <span class="spinner-border spinner-border-sm" role="status" style="width:0.8rem;height:0.8rem;"></span>
            <span id="tabBusyText">Loading...</span>
          </div>
          <div id="activeFilterSummary" class="small text-muted"></div>
        </div>
      </div>

      <!-- TAB: INTERACTIVE GEOJSON MAP (LEAFLET + ESRI / OSM / OFFLINE) -->
      <section id="tab-map" class="tab-pane-custom flex-grow-1 d-flex flex-column overflow-hidden d-none">
        <div class="p-2 px-3 border-bottom bg-body-tertiary d-flex align-items-center gap-2 flex-wrap">
          <label for="mapBasemap" class="small text-muted mb-0">Peta Dasar:</label>
          <select id="mapBasemap" class="form-select form-select-sm" style="max-width:205px;">
            <option value="esri_street" selected>Esri World Street</option>
            <option value="esri_imagery">Esri World Imagery (Satelit)</option>
            <option value="esri_topo">Esri World Topographic</option>
            <option value="esri_gray">Esri Light Gray</option>
            <option value="osm">OpenStreetMap</option>
            <option value="carto_dark">Carto Dark Matter</option>
            <option value="offline">Offline (Vektor Lokal)</option>
          </select>
          <label for="mapColorBy" class="small text-muted mb-0 ms-1">Warna Atribut:</label>
          <select id="mapColorBy" class="form-select form-select-sm" style="max-width:175px;"><option value="">Satu Warna</option></select>
          <button id="btnMapReset" class="btn btn-outline-secondary btn-sm btn-icon-only" title="Reset Posisi Peta">${ic("reset")}</button>
          <button id="btnMapJoinToggle" class="btn btn-outline-primary btn-sm btn-icon" title="Gabungkan Tabel CSV/Excel ke Peta">${ic("plus")} Join Data</button>
          <span id="mapStatsBadge" class="badge text-bg-secondary ms-auto"></span>
        </div>
        <div id="mapJoinBar" class="p-2 px-3 border-bottom bg-body d-none">
          <div class="d-flex align-items-center gap-2 flex-wrap small">
            <button id="btnMapPickTable" type="button" class="btn btn-outline-secondary btn-sm btn-icon">${ic("folder")} Pilih CSV/Excel</button>
            <span id="mapJoinFileLbl" class="text-muted">Belum ada file</span>
            <select id="mapJoinLeftKey" class="form-select form-select-sm" style="max-width:155px;" title="Kunci Atribut Peta"></select>
            <span>=</span>
            <select id="mapJoinRightKey" class="form-select form-select-sm" style="max-width:155px;" title="Kunci Kolom Tabel"><option value="">-- Kolom Tabel --</option></select>
            <button id="btnMapJoinRun" type="button" class="btn btn-primary btn-sm btn-icon" disabled>${ic("play")} Gabungkan ke Peta</button>
          </div>
        </div>
        <div class="flex-grow-1 d-flex overflow-hidden position-relative">
          <div class="flex-grow-1 position-relative graph-stage">
            <div id="leafletMap" class="w-100 h-100" style="min-height:360px;"></div>
            <div id="mapLegend" class="position-absolute bottom-0 end-0 m-2 p-2 rounded border bg-body small shadow-sm d-none" style="z-index:500;max-width:210px;opacity:0.94;"></div>
          </div>
          <div id="mapInspector" class="border-start p-3 overflow-auto bg-body-tertiary d-none" style="width:300px;">
            <div class="d-flex justify-content-between align-items-center mb-2 pb-1 border-bottom">
              <span class="fw-semibold small text-uppercase text-muted">Detail Fitur Peta</span>
              <button id="btnCloseMapInspector" class="btn-close btn-sm" title="Tutup Detail"></button>
            </div>
            <div id="mapInspectorBody" class="small"></div>
          </div>
        </div>
      </section>

      <!-- TAB: KNOWLEDGE GRAPH -->
      <section id="tab-graph" class="tab-pane-custom flex-grow-1 d-flex flex-column overflow-hidden d-none">
        <div class="p-2 px-3 border-bottom bg-body-tertiary d-flex align-items-center gap-2 flex-wrap">
          <input id="graphSearch" type="search" class="form-control form-control-sm" style="max-width:190px;" placeholder="Cari node..." />
          <label for="graphPredFilter" class="small text-muted mb-0">Relasi:</label>
          <select id="graphPredFilter" class="form-select form-select-sm" style="max-width:190px;"><option value="">Semua Relasi</option></select>
          <button id="btnGraphReset" class="btn btn-outline-secondary btn-sm btn-icon-only" title="Reset Zoom">${ic("reset")}</button>
          <button id="btnGraphPng" class="btn btn-outline-secondary btn-sm btn-icon-only" title="Unduh Graph PNG">${ic("download")}</button>
          <div class="ms-auto d-flex align-items-center gap-2 small"><span class="graph-legend-dot" style="background:#3b82f6;"></span><span class="text-muted">Entity</span><span class="graph-legend-dot" style="background:#f59e0b;"></span><span class="text-muted">Class</span><span class="graph-legend-dot" style="background:#10b981;"></span><span class="text-muted">Literal</span><span id="graphStatsBadge" class="badge text-bg-secondary ms-1"></span></div>
        </div>
        <div class="flex-grow-1 d-flex overflow-hidden position-relative">
          <div class="flex-grow-1 position-relative graph-stage"><canvas id="graphCanvas"></canvas></div>
          <div id="graphInspector" class="border-start p-3 overflow-auto bg-body-tertiary d-none" style="width:280px;"><div class="d-flex justify-content-between align-items-center mb-2"><span class="fw-semibold small text-uppercase text-muted">Node Inspector</span><button id="btnCloseInspector" class="btn-close btn-sm"></button></div><div id="graphInspectorBody" class="small"></div></div>
        </div>
      </section>

      <!-- TAB: DATA TABLE -->
      <section id="tab-explorer" class="tab-pane-custom flex-grow-1 d-flex flex-column overflow-hidden">
        <div id="explorerFilterBar" class="p-2 px-3 border-bottom bg-body-tertiary">
          <div class="d-flex align-items-center gap-2 flex-wrap">
            <input id="globalSearch" type="search" class="form-control form-control-sm" style="max-width:250px;" placeholder="Cari di semua kolom..." />
            <button id="btnAddFilter" class="btn btn-outline-primary btn-sm btn-icon" title="Tambah Kondisi Filter">${ic("filter")} Filter</button>
            <label for="filterLogic" class="small text-muted mb-0">Logika:</label>
            <select id="filterLogic" class="form-select form-select-sm" style="width:76px;"><option value="AND">AND</option><option value="OR">OR</option></select>
            <button id="btnClearFilters" class="btn btn-outline-danger btn-sm btn-icon-only d-none" title="Hapus Semua Filter">${ic("trash")}</button>
            <div class="ms-auto d-flex align-items-center gap-2 small">
              <label for="pageSizeSelect" class="text-muted mb-0">Baris/Hal:</label>
              <select id="pageSizeSelect" class="form-select form-select-sm" style="width:74px;"><option value="25">25</option><option value="50" selected>50</option><option value="100">100</option><option value="250">250</option></select>
            </div>
          </div>
          <div id="filterRowsContainer" class="mt-2 d-flex flex-column gap-1"></div>
        </div>
        <div class="flex-grow-1 overflow-auto table-wrap">
          <table class="table table-sm table-hover table-bordered mb-0 data-grid"><thead id="tableHead" class="sticky-top"></thead><tbody id="tableBody"></tbody></table>
        </div>
        <div class="px-3 py-1 border-top d-flex align-items-center justify-content-between small bg-body-tertiary" style="min-height:36px;">
          <div id="paginationInfo" class="text-muted">Showing 0 rows</div>
          <div class="d-inline-flex align-items-center gap-1">
            <button id="btnPrevPage" type="button" class="btn btn-outline-secondary btn-sm btn-icon-only" title="Previous Page">${ic("prev", 13)}</button>
            <span id="pageIndicator" class="px-2 small text-muted" style="font-variant-numeric:tabular-nums;line-height:26px;">Page 1</span>
            <button id="btnNextPage" type="button" class="btn btn-outline-secondary btn-sm btn-icon-only" title="Next Page">${ic("next", 13)}</button>
          </div>
        </div>
      </section>

      <!-- TAB: SUMMARY -->
      <section id="tab-summary" class="tab-pane-custom flex-grow-1 overflow-auto p-3 d-none">
        <div id="summaryKpis" class="row g-3 mb-4"></div>
        <div class="card mb-4">
          <div class="card-header d-flex justify-content-between align-items-center">
            <span class="fw-semibold">Statistik Deskriptif — <code>df.describe()</code></span>
            <div class="d-flex gap-1">
              <button id="btnExportHtmlReport" class="btn btn-outline-primary btn-sm btn-icon" title="Simpan Laporan Analisis HTML Siap Cetak PDF">${ic("export")} Laporan HTML</button>
              <button id="btnExportSummary" class="btn btn-outline-success btn-sm btn-icon-only d-none" title="Unduh Statistik (Excel / CSV / JSON / MD)">${ic("download")}</button>
              <button id="btnRefreshSummary" class="btn btn-outline-secondary btn-sm btn-icon-only" title="Hitung Ulang Ringkasan">${ic("refresh")}</button>
            </div>
          </div>
          <div class="table-responsive"><table class="table table-sm table-striped mb-0 small" id="describeTable"><thead><tr><th>Column</th><th>Type</th><th>Count</th><th>Nulls</th><th>Unique</th><th>Mean</th><th>Std</th><th>Min</th><th>25%</th><th>Median</th><th>75%</th><th>Max</th><th>Sum</th><th>Skew</th></tr></thead><tbody></tbody></table></div>
        </div>
        <h6 class="fw-semibold mb-3">Profil Kolom &amp; Nilai Terbanyak</h6>
        <div id="columnProfilesGrid" class="row g-3"></div>
      </section>

      <!-- TAB: MULTI-VARIABLE CROSS-TAB STUDIO -->
      <section id="tab-crosstab" class="tab-pane-custom flex-grow-1 overflow-auto p-3 d-none">
        <div class="card mb-3">
          <div class="card-header d-flex justify-content-between align-items-center flex-wrap gap-2">
            <div><span class="fw-semibold">Multi-Variable Cross-Tab Studio</span> <span class="small text-muted ms-1">Drag variabel ke Rows, Columns, atau Value</span></div>
            <div class="d-flex gap-1">
              <button id="btnCtClear" class="btn btn-outline-secondary btn-sm btn-icon-only" title="Kosongkan Semua Variabel">${ic("trash")}</button>
              <button id="btnCtExport" class="btn btn-outline-success btn-sm btn-icon-only d-none" title="Ekspor Cross-Tab CSV">${ic("download")}</button>
            </div>
          </div>
          <div class="card-body">
            <div class="mb-3">
              <div class="d-flex justify-content-between align-items-center mb-1 gap-2 flex-wrap">
                <span class="tiny-label text-uppercase text-muted fw-semibold">Variabel Tersedia <span id="ctVarCount" class="badge text-bg-secondary ms-1">0</span> (Seret variabel ke zona Rows, Columns, atau Value)</span>
                <input id="ctVarSearch" type="search" class="form-control form-control-sm" style="max-width:220px;" placeholder="Cari variabel..." />
              </div>
              <div id="ctVarPalette" class="d-flex flex-wrap gap-1 p-2 rounded border bg-body-tertiary overflow-auto" style="max-height:118px;"></div>
            </div>
            <div class="row g-2 mb-3">
              <div class="col-12 col-lg-4"><div class="ct-dropzone p-2 rounded border" data-zone="rows" id="ctZoneRows"><div class="tiny-label text-uppercase text-muted fw-semibold mb-1">Rows (Baris — Multi-Variabel)</div><div class="ct-zone-chips d-flex flex-wrap gap-1 min-zone"></div></div></div>
              <div class="col-12 col-lg-4"><div class="ct-dropzone p-2 rounded border" data-zone="cols" id="ctZoneCols"><div class="tiny-label text-uppercase text-muted fw-semibold mb-1">Columns (Kolom — Multi-Variabel)</div><div class="ct-zone-chips d-flex flex-wrap gap-1 min-zone"></div></div></div>
              <div class="col-12 col-lg-4"><div class="ct-dropzone p-2 rounded border" data-zone="val" id="ctZoneVal"><div class="tiny-label text-uppercase text-muted fw-semibold mb-1">Value / Metrik (Kosong = Count)</div><div class="ct-zone-chips d-flex flex-wrap gap-1 min-zone"></div></div></div>
            </div>
            <div class="row g-2 align-items-end">
              <div class="col-6 col-md-2"><label for="ctAgg" class="form-label tiny-label text-muted mb-1">Fungsi Agregasi</label><select id="ctAgg" class="form-select form-select-sm"><option value="count" selected>Count (n)</option><option value="sum">Sum</option><option value="mean">Mean</option><option value="median">Median</option><option value="min">Min</option><option value="max">Max</option></select></div>
              <div class="col-6 col-md-2"><label for="ctWeight" class="form-label tiny-label text-muted mb-1">Bobot / Weight</label><select id="ctWeight" class="form-select form-select-sm"><option value="">(Tanpa Bobot)</option></select></div>
              <div class="col-6 col-md-2"><label for="ctDisplay" class="form-label tiny-label text-muted mb-1">Format Tampilan</label><select id="ctDisplay" class="form-select form-select-sm"><option value="value" selected>Nilai Asli</option><option value="row_pct">Persen Baris (%)</option><option value="col_pct">Persen Kolom (%)</option><option value="total_pct">Persen Total (%)</option></select></div>
              <div class="col-6 col-md-2"><label for="ctChartMode" class="form-label tiny-label text-muted mb-1">Jenis Grafik</label><select id="ctChartMode" class="form-select form-select-sm"><option value="stacked" selected>Stacked Bar</option><option value="grouped">Grouped Bar</option></select></div>
              <div class="col-6 col-md-1 pb-1"><div class="form-check form-switch small mb-0"><input class="form-check-input" type="checkbox" id="ctHeatmap" checked /><label class="form-check-label" for="ctHeatmap">Heat</label></div></div>
              <div class="col-12 col-md-3 d-flex align-items-center justify-content-md-end gap-2"><div id="ctStatsBadge" class="small"></div><button id="btnCtRun" class="btn btn-primary btn-sm btn-icon">${ic("play")} Hitung</button></div>
            </div>
          </div>
        </div>
        <div class="card mb-3"><div class="card-header fw-semibold small">Hasil Matriks Tabulasi</div><div id="ctTableWrap" class="table-responsive" style="max-height:400px;"></div></div>
        <div class="card"><div class="card-header fw-semibold small">Grafik Visual Tabulasi</div><div class="card-body"><div class="chart-canvas-wrap" style="height:320px;"><canvas id="ctChartCanvas"></canvas></div></div></div>
      </section>
    `;
  }

  return { mount };
})();
