// Renders the icon-compact Navbar, Project Hub, Document/Image Workspace, Modals, and Overlays.

window.RLViewsShell = (() => {
  const ic = (name, sz = 14) => window.RLIcons.get(name, sz);

  function mount() {
    // 1. Integrated IDE Menu Bar (native JS dropdowns — 100% reliable in WebView2/WebKit)
    document.getElementById("navbarActions").innerHTML = `
      <div class="d-flex align-items-center gap-1" id="ideMenuBar">
        <div class="ide-menu-dd">
          <button type="button" class="ide-menu-btn">File</button>
          <ul class="ide-menu-popup">
            <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuNewBlankProject">${ic("plus")} New Blank Project (.rlab)</a></li>
            <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuOpenProject">${ic("folder")} Open Project (.rlab)...</a></li>
            <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="btnOpenFile">${ic("table")} Open Data / File...</a></li>
            <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuOpenFolder">${ic("folder")} Open Workspace Folder...</a></li>
            <li><hr class="dropdown-divider"></li>
            <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuSaveProject">${ic("save")} Save Project</a></li><li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuSaveProjectAs">${ic("save")} Save Project As...</a></li>
            <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuSavePortable">${ic("export")} Save Portable .rlab</a></li><li><hr class="dropdown-divider"></li>
            <li><a class="dropdown-item text-danger d-flex align-items-center gap-2" href="#" id="menuCloseProject">${ic("x")} Close Project</a></li><li><a class="dropdown-item text-danger d-flex align-items-center gap-2" href="#" id="menuExitApp">${ic("exit")} Exit RustLab</a></li>
          </ul>
        </div>
        <div class="ide-menu-dd">
          <button type="button" class="ide-menu-btn">Edit</button>
          <ul class="ide-menu-popup">
            <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuEditUndo">${ic("undo")} Undo Last Transform</a></li>
            <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuEditReset">${ic("reset")} Reset Original Dataset</a></li>
            <li><hr class="dropdown-divider"></li>
            <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuEditFind">${ic("filter")} Find &amp; Replace (Ctrl+F)</a></li>
            <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuEditSaveScript">${ic("save")} Save Active Script (Ctrl+S)</a></li>
          </ul>
        </div>
        <div class="ide-menu-dd">
          <button type="button" class="ide-menu-btn">View</button>
          <ul class="ide-menu-popup">
            <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuViewCols">${ic("table")} Sidebar: Columns &amp; Schema</a></li>
            <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuViewFiles">${ic("folder")} Sidebar: Files Explorer</a></li>
            <li><hr class="dropdown-divider"></li>
            <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuViewIdeSplit">${ic("code")} IDE Split View (Ctrl+E)</a></li>
            <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuViewIdeFull">${ic("grid")} Full IDE Editor Mode</a></li>
            <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuProjectHub">${ic("project")} Project Hub</a></li>
            <li><hr class="dropdown-divider"></li>
            <li><span class="dropdown-header py-1 px-3 tiny-label text-uppercase text-muted">Color Theme</span></li>
            <li><a class="dropdown-item ide-theme-pick" href="#" data-theme="light">Light Modern</a></li><li><a class="dropdown-item ide-theme-pick" href="#" data-theme="ocean">Deep Teal (Ocean IDE)</a></li>
            <li><a class="dropdown-item ide-theme-pick" href="#" data-theme="dark">Dark+ (VS Code)</a></li><li><a class="dropdown-item ide-theme-pick" href="#" data-theme="nord">Nord Dark</a></li>
            <li><a class="dropdown-item ide-theme-pick" href="#" data-theme="monokai">Monokai Pro</a></li><li><hr class="dropdown-divider"></li>
            <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuOpenSettings">${ic("settings")} Settings &amp; Language...</a></li>
          </ul>
        </div>
        <div class="ide-menu-dd"><button type="button" class="ide-menu-btn">Analyze</button><ul class="ide-menu-popup">
          <li><a class="dropdown-item ide-analyze-pick d-flex align-items-center gap-2" href="#" data-tab="explorer">${ic("table")} Data Table</a></li><li><a class="dropdown-item ide-analyze-pick d-flex align-items-center gap-2" href="#" data-tab="summary">${ic("sparkles")} Summary (df.describe)</a></li>
          <li><a class="dropdown-item ide-analyze-pick d-flex align-items-center gap-2" href="#" data-tab="crosstab">${ic("grid")} Multi-Variable Cross-Tab</a></li><li><a class="dropdown-item ide-analyze-pick d-flex align-items-center gap-2" href="#" data-tab="groupby">${ic("filter")} GroupBy &amp; Pivot</a></li>
          <li><a class="dropdown-item ide-analyze-pick d-flex align-items-center gap-2" href="#" data-tab="viz">${ic("chart")} Visualizations &amp; Corr</a></li><li><a class="dropdown-item ide-analyze-pick d-flex align-items-center gap-2" href="#" data-tab="stats">${ic("sparkles")} Stats &amp; QA (t-Test / Anomali)</a></li>
          <li><a class="dropdown-item ide-analyze-pick d-flex align-items-center gap-2" href="#" data-tab="sql">${ic("code")} SQL &amp; Labs (Time-Series / K-Means)</a></li><li><a class="dropdown-item ide-analyze-pick d-flex align-items-center gap-2" href="#" data-tab="ml">${ic("sparkles")} Engineering &amp; ML (ETL / LogReg / PCA / Pareto)</a></li><li><a class="dropdown-item ide-analyze-pick d-flex align-items-center gap-2" href="#" data-tab="transform">${ic("sliders")} Transform &amp; Merge</a></li>
          <li><hr class="dropdown-divider"></li>
          <li><a class="dropdown-item ide-analyze-pick d-flex align-items-center gap-2" href="#" data-tab="map">${ic("map")} GeoJSON Map</a></li><li><a class="dropdown-item ide-analyze-pick d-flex align-items-center gap-2" href="#" data-tab="graph">${ic("graph")} Knowledge Graph</a></li>
        </ul></div>
        <div class="ide-menu-dd"><button type="button" class="ide-menu-btn">Data</button><ul class="ide-menu-popup">
          <li><a class="dropdown-item sample-btn d-flex align-items-center gap-2" href="#" data-sample="sales">${ic("table")} Sample: Sales Dataset (CSV)</a></li><li><a class="dropdown-item sample-btn d-flex align-items-center gap-2" href="#" data-sample="employees">${ic("table")} Sample: Employees Dataset (JSON)</a></li>
          <li><hr class="dropdown-divider"></li><li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuOpenConverter">${ic("convert")} File Converter &amp; Optimizer...</a></li>
        </ul></div>
        <div class="ide-menu-dd"><button type="button" class="ide-menu-btn">Run</button><ul class="ide-menu-popup">
          <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuRunScript">${ic("play")} Run Active Script (Ctrl+Enter)</a></li>
          <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuNewSql">${ic("plus")} New SQL Script</a></li><li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuNewPy">${ic("plus")} New Python Script</a></li>
          <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuNewR">${ic("plus")} New R Script</a></li><li><hr class="dropdown-divider"></li>
          <li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuOpenAgent">${ic("bot")} Local Data Assistant (Ctrl+L)</a></li>
        </ul></div>
        <div class="ide-menu-dd"><button type="button" class="ide-menu-btn">Help</button><ul class="ide-menu-popup"><li><a class="dropdown-item d-flex align-items-center gap-2" href="#" id="menuOpenAbout">${ic("info")} About RustLab</a></li></ul></div>
      </div>

      <div id="wbCenterTitle" class="small text-muted text-truncate d-none d-lg-block mx-auto" style="font-size:0.76rem;max-width:300px;">RustLab IDE</div>

      <div class="d-flex align-items-center gap-1 ms-auto">
        <select id="loadLimitSelect" class="form-select form-select-sm py-0" style="width:98px;height:24px;font-size:0.73rem;" title="Safe row limit for huge files (>100 MB)"><option value="auto" selected>Auto (Safe)</option><option value="100000">100k rows</option><option value="250000">250k rows</option><option value="500000">500k rows</option><option value="1000000">1M rows</option><option value="0">All Rows</option></select>
        <button id="btnExport" type="button" class="ide-tb-icon" title="Export Filtered Data (.xlsx / .csv / .json / .md)" disabled>${ic("export", 14)}</button>
        <button id="btnUndo" type="button" class="ide-tb-icon text-warning d-none" title="Undo Last Transform">${ic("undo", 14)}</button>
        <button id="btnReset" type="button" class="ide-tb-icon text-danger d-none" title="Reset Dataset">${ic("reset", 14)}</button>
        <span class="border-start mx-1" style="height:14px;"></span>
        <button id="btnTbLeftSide" type="button" class="ide-tb-icon" title="Toggle Left Explorer">${ic("folder", 14)}</button>
        <button id="btnTbBottomPane" type="button" class="ide-tb-icon" title="Toggle Bottom Console (Ctrl+\`)">${ic("code", 14)}</button>
        <button id="btnToggleIde" type="button" class="ide-tb-icon" title="Toggle Script Editor (Ctrl+E)">${ic("edit", 14)}</button>
        <button id="btnToggleSplit" type="button" class="ide-tb-icon d-none" title="Toggle Split / Full Editor">${ic("grid", 14)}</button>
        <button id="btnTbRightPane" type="button" class="ide-tb-icon" title="Toggle Right Dataset / Assistant (Ctrl+L)">${ic("table", 14)}</button>
        <button id="btnTheme" type="button" class="ide-tb-icon" title="Cycle Theme">${ic("moon", 14)}<span id="themeIconWrap" class="d-none"></span></button>
      </div>
    `;

    // 2. Calm, Minimalist IDE Welcome Canvas (inspired by VS Code / Antigravity IDE)
    document.getElementById("emptyState").innerHTML = `
      <div class="hub-container mx-auto d-flex flex-column justify-content-center" style="min-height:100%;max-width:740px;">
        <div class="text-center mb-4">
          <div class="d-inline-flex align-items-center justify-content-center mb-2"><svg width="56" height="56" viewBox="0 0 64 64" fill="none"><rect x="2" y="2" width="60" height="60" rx="14" fill="url(#rlGradW)" stroke="#f97316" stroke-width="2.5"/><defs><linearGradient id="rlGradW" x1="0" y1="0" x2="64" y2="64" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#0f172a"/><stop offset="100%" stop-color="#1e3a8a"/></linearGradient></defs><path d="M26 14V25L14 46L17 50H47L50 46L38 25V14" stroke="#f97316" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"/><line x1="23" y1="14" x2="41" y2="14" stroke="#fb923c" stroke-width="3.5" stroke-linecap="round"/><rect x="22" y="39" width="5" height="8" rx="1" fill="#38bdf8"/><rect x="29.5" y="34" width="5" height="13" rx="1" fill="#34d399"/><rect x="37" y="37" width="5" height="10" rx="1" fill="#fbbf24"/><line x1="24.5" y1="32" x2="32" y2="27" stroke="#e2e8f0" stroke-width="1.5"/><line x1="32" y1="27" x2="39.5" y2="30.5" stroke="#e2e8f0" stroke-width="1.5"/><circle cx="24.5" cy="32" r="2.6" fill="#38bdf8"/><circle cx="32" cy="27" r="2.6" fill="#fbbf24"/><circle cx="39.5" cy="30.5" r="2.6" fill="#34d399"/></svg></div>
          <h4 class="fw-semibold mb-1">Rust<span style="color:#f97316;">Lab</span> IDE</h4>
          <div class="text-muted small">Lightweight Offline Data Science IDE</div>
          <div class="d-flex justify-content-center flex-wrap gap-3 mt-3 small text-muted">
            <span>Open File <span class="kbd-hint">Ctrl+O</span></span>
            <span>Script Editor <span class="kbd-hint">Ctrl+E</span></span>
            <span>Data Assistant <span class="kbd-hint">Ctrl+L</span></span>
          </div>
        </div>
        <div class="row g-2 mb-3">
          <div class="col-12 col-md-4"><div id="cardBlankProject" class="hub-action-card p-3 rounded-2 border h-100"><div class="fw-semibold small mb-1 d-flex align-items-center gap-2">${ic("plus")} Blank Project</div><div class="text-muted" style="font-size:0.76rem;">Create a new <code>.rlab</code> workspace.</div></div></div>
          <div class="col-12 col-md-4"><div id="cardOpenProject" class="hub-action-card p-3 rounded-2 border h-100"><div class="fw-semibold small mb-1 d-flex align-items-center gap-2">${ic("folder")} Open Project</div><div class="text-muted" style="font-size:0.76rem;">Resume saved <code>.rlab</code> project.</div></div></div>
          <div class="col-12 col-md-4"><div id="btnWelcomeOpen" class="hub-action-card p-3 rounded-2 border h-100"><div class="fw-semibold small mb-1 d-flex align-items-center gap-2">${ic("table")} Open File</div><div class="text-muted" style="font-size:0.76rem;">CSV, Excel, JSON, GeoJSON, TTL.</div></div></div>
        </div>
        <div class="mb-3">
          <div class="tiny-label text-uppercase text-muted fw-semibold mb-2">Starter Project Templates</div>
          <div class="row g-2">
            <div class="col-12 col-md-6"><div class="hub-template-card p-2 px-3 rounded-2 border h-100 template-proj-btn" data-template="sales_crosstab"><div class="d-flex justify-content-between align-items-center mb-1"><span class="fw-semibold small">Retail Sales Analytics</span><span class="badge bg-primary-subtle text-primary-emphasis" style="font-size:0.68rem;">CSV</span></div><div class="text-muted" style="font-size:0.74rem;">Multi-Variable Cross-Tab (<code>region + segment × category</code>).</div></div></div>
            <div class="col-12 col-md-6"><div class="hub-template-card p-2 px-3 rounded-2 border h-100 template-proj-btn" data-template="hr_viz"><div class="d-flex justify-content-between align-items-center mb-1"><span class="fw-semibold small">HR &amp; Salary Insights</span><span class="badge bg-success-subtle text-success-emphasis" style="font-size:0.68rem;">JSON</span></div><div class="text-muted" style="font-size:0.74rem;">Scatter Plot + Pearson r &amp; Correlation Heatmap.</div></div></div>
          </div>
        </div>
        <div id="recentProjectsSection" class="d-none">
          <div class="d-flex justify-content-between align-items-center mb-1">
            <span class="tiny-label text-uppercase text-muted fw-semibold">Recent Projects (<code>.rlab</code>)</span>
            <button id="btnClearRecent" class="btn btn-outline-secondary btn-sm btn-icon-only" title="Clear Recent List">${ic("trash", 12)}</button>
          </div>
          <div id="recentProjectsList" class="list-group list-group-flush border rounded-2 overflow-hidden"></div>
        </div>
      </div>
    `;

    // 2b. Dedicated Blank Project Workspace Page (shown when opening/creating an empty .rlab project)
    document.getElementById("blankProjectView").innerHTML = `
      <div class="hub-container mx-auto py-4">
        <div class="card border">
          <div class="card-body p-4">
            <div class="d-flex align-items-center justify-content-between flex-wrap gap-2 pb-3 mb-3 border-bottom">
              <div>
                <span class="badge bg-warning-subtle text-warning-emphasis mb-1">Active Project (.rlab)</span>
                <h4 id="blankProjTitle" class="fw-semibold mb-0">Untitled Project</h4>
                <div id="blankProjPath" class="small text-muted"></div>
              </div>
              <div class="d-flex gap-2">
                <button id="btnBlankSave" class="btn btn-outline-primary btn-sm btn-icon">${ic("save")} Save Project</button>
                <button id="btnBlankClose" class="btn btn-outline-danger btn-sm btn-icon">${ic("x")} Close Project</button>
              </div>
            </div>
            <p class="text-muted small mb-3">Proyek ini belum memiliki data. Tambahkan file data (CSV, Excel, JSON, GeoJSON, TTL/OWL, Markdown, atau gambar) untuk mulai bekerja:</p>
            <div class="d-flex flex-wrap gap-2">
              <button id="btnBlankImport" class="btn btn-primary btn-sm btn-icon">${ic("folder")} Import Data File...</button>
              <button class="btn btn-outline-secondary btn-sm btn-icon sample-btn" data-sample="sales">${ic("table")} Sales CSV</button>
              <button class="btn btn-outline-secondary btn-sm btn-icon sample-btn" data-sample="employees">${ic("table")} Employees JSON</button>
            </div>
          </div>
        </div>
      </div>
    `;

    // 3. Document / Markdown / Code / Image Workspace
    document.getElementById("docWorkspace").innerHTML = `
      <div class="px-3 py-2 border-bottom bg-body-tertiary d-flex align-items-center gap-2 flex-wrap">
        <span id="docModeBadge" class="badge text-bg-primary">MARKDOWN</span><span id="docMetaStats" class="small text-muted"></span>
        <div class="ms-auto d-flex align-items-center gap-1">
          <div id="mdToggleGroup" class="btn-group btn-group-sm d-none"><button id="btnMdPreview" class="btn btn-primary btn-icon" title="Rendered Preview">${ic("eye")} Preview</button><button id="btnMdRaw" class="btn btn-outline-secondary btn-icon" title="Raw Source">${ic("code")} Raw</button></div>
          <div id="imgZoomGroup" class="btn-group btn-group-sm d-none"><button id="btnImgZoomOut" class="btn btn-outline-secondary btn-icon-only" title="Zoom Out">${ic("zoomOut")}</button><button id="btnImgZoomReset" class="btn btn-outline-secondary" title="Reset Zoom">100%</button><button id="btnImgZoomIn" class="btn btn-outline-secondary btn-icon-only" title="Zoom In">${ic("zoomIn")}</button></div>
          <input id="docSearchInput" type="search" class="form-control form-control-sm d-none" style="width:190px;" placeholder="Find in text..." />
          <button id="btnCopyDoc" class="btn btn-outline-secondary btn-sm btn-icon-only d-none" title="Copy Text">${ic("copy")}</button>
        </div>
      </div>
      <div id="docMarkdownView" class="flex-grow-1 overflow-auto p-4 md-prose d-none"></div>
      <div id="docTextView" class="flex-grow-1 overflow-auto p-3 font-monospace small d-none"></div>
      <div id="docImageView" class="flex-grow-1 overflow-auto d-flex align-items-center justify-content-center p-4 d-none"><img id="docImageEl" alt="Preview" style="max-width:100%;transition:transform 0.15s ease;" /></div>
    `;

    // 4. Converter Modal, Toast, Drag-Drop & Loading Overlays
    document.getElementById("overlaysMount").innerHTML = `
      <div class="modal fade" id="converterModal" tabindex="-1" aria-hidden="true">
        <div class="modal-dialog modal-lg modal-dialog-centered"><div class="modal-content">
          <div class="modal-header"><h5 class="modal-title fw-bold d-flex align-items-center gap-2">${ic("convert", 18)} File Converter &amp; Size Optimizer</h5><button type="button" class="btn-close" data-bs-dismiss="modal"></button></div>
          <div class="modal-body">
            <div class="mb-3"><label class="form-label small text-muted">1. Source File</label><div class="input-group input-group-sm"><input id="convInputPath" type="text" class="form-control" readonly placeholder="Click Browse to choose a file..." /><button id="btnConvPick" class="btn btn-primary btn-icon" type="button">${ic("folder")} Browse</button></div><div id="convInputInfo" class="small text-muted mt-1"></div></div>
            <div class="row g-3 mb-3">
              <div class="col-md-6"><label class="form-label small text-muted">2. Target Format</label><select id="convTargetFormat" class="form-select form-select-sm"><optgroup label="Tabular & Data"><option value="csv">CSV</option><option value="csv.gz">Compressed CSV (.csv.gz)</option><option value="tsv">TSV</option><option value="json">Compact JSON</option><option value="ndjson">Streaming NDJSON</option><option value="json.gz">Compressed NDJSON (.json.gz)</option><option value="md">Markdown Table</option></optgroup><optgroup label="PDF"><option value="pdf_opt">Optimize PDF (FlateDecode + Prune)</option></optgroup><optgroup label="Images"><option value="webp">WebP (Lossless)</option><option value="jpg">JPEG (Quality Preset)</option><option value="png">Optimized PNG</option></optgroup><optgroup label="Archive"><option value="gz">Gzip Any File (.gz)</option><option value="ungz">Decompress (.gz)</option></optgroup></select></div>
              <div class="col-md-6"><label class="form-label small text-muted">3. Quality Preset</label><select id="convQuality" class="form-select form-select-sm"><option value="lossless" selected>Lossless (100% quality)</option><option value="high">High (JPEG 88% / 4 dec)</option><option value="balanced">Balanced (JPEG 76% / 2 dec)</option><option value="compact">Compact (Smallest size)</option></select></div>
            </div>
            <div id="convMaxWidthWrap" class="mb-3 d-none"><label class="form-label small text-muted">Optional Max Width (px)</label><input id="convMaxWidth" type="number" class="form-control form-control-sm" style="max-width:200px;" placeholder="e.g. 1920" min="100" max="10000" /></div>
            <div id="convResultBox" class="alert alert-success d-none mb-0 small"></div>
          </div>
          <div class="modal-footer">
            <button type="button" class="btn btn-outline-secondary btn-sm btn-icon" data-bs-dismiss="modal">${ic("x")} Close</button>
            <button id="btnRunConvert" type="button" class="btn btn-success btn-sm btn-icon" disabled>${ic("save")} Convert &amp; Save As</button>
          </div>
        </div></div>
      </div>
      <div class="toast-container position-fixed bottom-0 end-0 p-3"><div id="appToast" class="toast align-items-center border-0" role="alert"><div class="d-flex"><div id="appToastBody" class="toast-body small"></div><button type="button" class="btn-close btn-close-white me-2 m-auto" data-bs-dismiss="toast"></button></div></div></div>
      <div id="dropOverlay" class="drop-overlay d-none"><div class="drop-box"><h4 class="fw-bold mb-1">Drop File or .rlab Project Here</h4><p class="mb-0 text-muted">CSV, Excel, JSON, TTL/OWL, Markdown, Images, or .rlab</p></div></div>
      <div id="loadingOverlay" class="drop-overlay d-none"><div class="loading-box border rounded-4 p-4 shadow-lg"><div class="d-flex align-items-center gap-3 mb-3"><div class="spinner-border text-primary" role="status" style="width:1.8rem;height:1.8rem;"></div><div class="text-start"><div id="loadingStage" class="fw-bold">Loading...</div><div id="loadingMessage" class="small text-muted">Working in background...</div></div></div><div class="progress mb-2" style="height:10px;"><div id="loadingBar" class="progress-bar progress-bar-striped progress-bar-animated" style="width:0%"></div></div><div class="d-flex justify-content-between align-items-center small text-muted mb-3"><span id="loadingRows">0 rows</span><span id="loadingPercent">0%</span></div><div class="text-end"><button id="btnCancelLoad" class="btn btn-outline-danger btn-sm btn-icon">${ic("x")} Cancel</button></div></div></div>
    `;
  }

  return { mount };
})();
