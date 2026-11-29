// `.rlab` Project lifecycle: Blank Project page, Open/Save, Templates, Recent list, Close, Exit.

window.RLProject = (() => {
  const RECENT_KEY = "rustlab_recent_projects_v1";
  const getRecent = () => { try { return JSON.parse(localStorage.getItem(RECENT_KEY) || "[]"); } catch { return []; } };

  function recordRecent(path, name) {
    if (!path) return;
    const list = getRecent().filter((p) => p.path !== path);
    list.unshift({ path, name: name || path.split(/[\\/]/).pop(), opened_at: new Date().toLocaleString() });
    localStorage.setItem(RECENT_KEY, JSON.stringify(list.slice(0, 8)));
    renderRecent();
  }

  function renderRecent() {
    const { $, escapeHtml } = window.RL;
    const list = getRecent(), sec = $("recentProjectsSection");
    if (!list.length) { sec.classList.add("d-none"); return; }
    sec.classList.remove("d-none");
    $("recentProjectsList").innerHTML = list.map((p) => `<button type="button" class="list-group-item list-group-item-action d-flex justify-content-between align-items-center recent-proj-item" data-path="${escapeHtml(p.path)}"><div class="text-truncate me-3"><div class="fw-semibold small">${escapeHtml(p.name)} <span class="badge bg-warning-subtle text-warning-emphasis ms-1">.rlab</span></div><div class="text-muted text-truncate" style="font-size:0.74rem;">${escapeHtml(p.path)}</div></div><span class="text-muted small text-nowrap">${escapeHtml(p.opened_at)}</span></button>`).join("");
    document.querySelectorAll(".recent-proj-item").forEach((b) => b.addEventListener("click", () => openByPath(b.dataset.path)));
  }

  function updateBadge() {
    const { $, state } = window.RL, b = $("activeProjectBadge");
    if (state.projectName) { b.textContent = state.projectName.endsWith(".rlab") ? state.projectName : `${state.projectName}.rlab`; b.title = state.projectPath || "Unsaved project"; b.classList.remove("d-none"); }
    else { b.classList.add("d-none"); }
  }

  function showBlankProjectPage(name, path) {
    const { $ } = window.RL;
    ["emptyState", "workspace", "docWorkspace"].forEach((id) => $(id).classList.add("d-none"));
    $("blankProjTitle").textContent = name || "Untitled Project"; $("blankProjPath").textContent = path || "Unsaved (.rlab)";
    $("blankProjectView").classList.remove("d-none");
  }

  function buildSnapshot() {
    const { $, state, activeFiltersPayload } = window.RL;
    return {
      version: 1, name: state.projectName || state.meta?.source_name?.replace(/\.[^.]+$/, "") || "untitled_project",
      description: "", created_at: "", updated_at: "",
      source_path: state.meta?.source_path || state.textDoc?.source_path || state.imageDoc?.source_path || null,
      sample_name: state.sampleName || null, sheet: state.meta?.active_sheet || null,
      has_header: state.meta ? state.meta.has_header : null, active_tab: state.activeTab || "explorer",
      search: state.search || "", filters: activeFiltersPayload(), filter_logic: state.filterLogic || "AND",
      sort_col: state.sortCol || null, sort_dir: state.sortDir || "asc",
      crosstab: { row_cols: state.ctRowCols, col_cols: state.ctColCols, value_col: state.ctValueCol, agg_func: $("ctAgg").value, display_mode: $("ctDisplay").value, chart_mode: $("ctChartMode").value, heatmap: $("ctHeatmap").checked },
      viz: { chart_type: $("vizType").value, x_col: $("vizX").value, y_col: $("vizY").value, agg_func: $("vizAgg").value, bins: Number($("vizBins").value) || 15 },
      theme: document.documentElement.getAttribute("data-bs-theme") || "light",
    };
  }

  async function createBlank() {
    const { invoke, state, showToast } = window.RL;
    try {
      const p = await invoke("create_blank_project_dialog", { name: "my_project" }); if (!p) return;
      state.projectPath = p.path; state.projectName = p.project.name; state.sampleName = null;
      updateBadge(); recordRecent(p.path, p.project.name); showBlankProjectPage(p.project.name, p.path);
      showToast(`Project '${p.project.name}.rlab' siap digunakan.`, "success");
    } catch (err) { showToast(String(err), "danger"); }
  }

  async function save(forceSaveAs = false, embedData = false) {
    const { invoke, state, showToast } = window.RL;
    try {
      const p = await invoke("save_project_cmd", { path: (forceSaveAs || embedData) ? null : state.projectPath, project: buildSnapshot(), embedData }); if (!p) return;
      state.projectPath = p.path; state.projectName = p.project.name; updateBadge(); recordRecent(p.path, p.project.name);
      showToast(embedData ? `Portable project (data tertanam) tersimpan ke ${p.path}` : `Saved to ${p.path}`, "success");
    } catch (err) { showToast(String(err), "danger"); }
  }

  async function applyLoaded(payload) {
    const { $, invoke, state, getSelectedMaxRows, showLoading, hideLoading, showToast } = window.RL;
    const proj = payload.project;
    state.projectPath = payload.path; state.projectName = proj.name; state.sampleName = proj.sample_name || null;
    window.RLIdeFiles?.syncFolderFromFile?.(payload.path);
    updateBadge(); recordRecent(payload.path, proj.name);
    if (proj.theme) window.RLMain.setTheme(proj.theme);

    let resp = null, fromEmbedded = false;
    if (proj.embedded_csv_gz_b64) {
      showLoading("Opening Portable Project...", `Decompressing embedded data: ${proj.name}...`, false);
      try { resp = await invoke("load_embedded_project_data_cmd", { b64: proj.embedded_csv_gz_b64, name: proj.name }); fromEmbedded = true; }
      finally { hideLoading(); }
    } else if (proj.source_path) {
      showLoading("Opening Project...", `Loading data: ${proj.source_path}`, true);
      try { resp = await invoke("load_file_path", { path: proj.source_path, sheet: proj.sheet || null, hasHeader: proj.has_header ?? null, delimiter: null, maxRows: getSelectedMaxRows() }); }
      finally { hideLoading(); }
    } else if (proj.sample_name) {
      resp = await invoke("load_sample_dataset", { name: proj.sample_name });
    }

    if (resp) {
      if (!fromEmbedded && proj.transforms?.length && resp.view_mode === "tabular") {
        try { resp.dataset = await invoke("replay_transforms_cmd", { transforms: proj.transforms }); } catch (_) {}
      }
      await window.RLMain.onFileLoaded(resp);
      if (["tabular", "graph", "map"].includes(resp.view_mode)) {
        state.search = proj.search || ""; $("globalSearch").value = state.search;
        state.filterLogic = proj.filter_logic || "AND"; $("filterLogic").value = state.filterLogic;
        state.filters = (proj.filters || []).map((f, i) => ({ id: Date.now() + i, column: f.column, operator: f.operator, value: f.value, value2: f.value2 || "" }));
        window.RLTable.renderFilterRows(); window.RLTable.updateFilterSummaryBadge();
        state.sortCol = proj.sort_col || null; state.sortDir = proj.sort_dir || "asc";
        if (proj.crosstab) {
          state.ctRowCols = proj.crosstab.row_cols || []; state.ctColCols = proj.crosstab.col_cols || []; state.ctValueCol = proj.crosstab.value_col || null;
          $("ctAgg").value = proj.crosstab.agg_func || "count"; $("ctDisplay").value = proj.crosstab.display_mode || "value";
          $("ctChartMode").value = proj.crosstab.chart_mode || "stacked"; $("ctHeatmap").checked = proj.crosstab.heatmap !== false;
          window.RLCrosstab.renderShelves();
        }
        if (proj.viz) {
          if (proj.viz.chart_type) $("vizType").value = proj.viz.chart_type;
          window.RLViz.updateControls();
          if (proj.viz.x_col) $("vizX").value = proj.viz.x_col;
          if (proj.viz.y_col) $("vizY").value = proj.viz.y_col;
          if (proj.viz.agg_func) $("vizAgg").value = proj.viz.agg_func;
          if (proj.viz.bins) $("vizBins").value = proj.viz.bins;
        }
        if (proj.active_tab) window.RLMain.switchTab(proj.active_tab);
      }
      showToast(`Opened '${proj.name}.rlab'`, "success");
    } else {
      showBlankProjectPage(proj.name, payload.path);
      showToast(`Opened blank project '${proj.name}.rlab'.`, "info");
    }
  }

  async function openDialog() {
    const { invoke, showLoading, hideLoading, showToast } = window.RL;
    try { const p = await invoke("open_project_dialog"); if (p) { showLoading("Opening Project...", `Restoring ${p.project.name}.rlab...`, false); try { await applyLoaded(p); } finally { hideLoading(); } } }
    catch (err) { hideLoading(); showToast(String(err), "danger"); }
  }
  async function openByPath(path) {
    const { invoke, showLoading, hideLoading, showToast } = window.RL;
    showLoading("Opening Project...", `Loading ${path}...`, false);
    try { await applyLoaded(await invoke("load_project_path", { path })); } catch (err) { showToast(String(err), "danger"); } finally { hideLoading(); }
  }

  async function openTemplate(id) {
    const { $, invoke, state, showLoading, hideLoading, showToast } = window.RL;
    state.projectPath = null;
    showLoading("Loading Template...", "Preparing dataset & views...", false);
    try {
      const map = { sales_crosstab: ["Retail_Sales_Analytics", "sales"], hr_viz: ["HR_Salary_Insights", "employees"] };
      const [pname, sname] = map[id] || map.sales_crosstab;
      state.projectName = pname; state.sampleName = sname;
      await window.RLMain.onFileLoaded(await invoke("load_sample_dataset", { name: sname }));
      if (id === "sales_crosstab") { state.ctRowCols = ["region", "customer_segment"]; state.ctColCols = ["category"]; state.ctValueCol = "revenue"; $("ctAgg").value = "sum"; window.RLCrosstab.renderShelves(); window.RLMain.switchTab("crosstab"); window.RLCrosstab.runLive(); }
      else if (id === "hr_viz") { $("vizType").value = "scatter"; window.RLViz.updateControls(); $("vizX").value = "experience_yrs"; $("vizY").value = "salary_idr_m"; window.RLMain.switchTab("viz"); window.RLViz.renderChart(); window.RLViz.loadCorrelation(); }
      updateBadge();
    } catch (err) { showToast(String(err), "danger"); } finally { hideLoading(); }
  }

  async function close(e) {
    if (e) e.preventDefault();
    const { $, invoke, state, showLoading, hideLoading, showToast } = window.RL;
    showLoading("Closing Project...", "Releasing RAM & GPU resources...", false);
    await new Promise((r) => setTimeout(r, 110));
    try { await invoke("close_project_cmd"); } catch (_) {}
    if (state.chartInstance) { state.chartInstance.destroy(); state.chartInstance = null; }
    if (state.ctChartInstance) { state.ctChartInstance.destroy(); state.ctChartInstance = null; }
    Object.assign(state, { projectPath: null, projectName: null, sampleName: null, viewMode: null, meta: null, graph: null, map: null, textDoc: null, imageDoc: null, filters: [], search: "", sortCol: null, ctRowCols: [], ctColCols: [], ctValueCol: null });
    updateBadge(); $("globalSearch").value = ""; $("filterRowsContainer").innerHTML = ""; window.RLTable.updateFilterSummaryBadge();
    $("datasetName").textContent = "No file loaded"; $("datasetShape").textContent = "—"; $("badgeFormat").classList.add("d-none"); $("colCountBadge").textContent = "0";
    $("fileOptionsBox").classList.add("d-none"); $("truncatedAlert").classList.add("d-none"); $("sidebarColumns").innerHTML = `<div class="text-muted small p-2">Open a project or file to inspect columns.</div>`;
    $("btnExport").disabled = true; $("btnUndo").classList.add("d-none"); $("btnReset").classList.add("d-none");
    $("workspace").classList.add("d-none"); $("docWorkspace").classList.add("d-none"); $("blankProjectView").classList.add("d-none"); $("emptyState").classList.remove("d-none");
    window.RLIdeChrome?.updateStatusBar?.();
    renderRecent(); hideLoading(); showToast("Project closed and memory released.", "info");
  }

  async function exitApp(e) {
    if (e) e.preventDefault();
    window.RL.showLoading("Exiting RustLab...", "Cleaning up memory...", false);
    await new Promise((r) => setTimeout(r, 120));
    await window.RL.invoke("exit_app_cmd");
  }
  function bindEvents() {
    const { $ } = window.RL;
    const goHub = (e) => { if (e) e.preventDefault(); ["workspace", "docWorkspace", "blankProjectView"].forEach((id) => $(id).classList.add("d-none")); $("emptyState").classList.remove("d-none"); renderRecent(); };
    $("cardBlankProject").addEventListener("click", createBlank);
    $("cardOpenProject").addEventListener("click", openDialog);
    $("menuNewBlankProject").addEventListener("click", (e) => { e.preventDefault(); createBlank(); });
    $("menuOpenProject").addEventListener("click", (e) => { e.preventDefault(); openDialog(); });
    $("menuSaveProject").addEventListener("click", (e) => { e.preventDefault(); save(false, false); });
    $("menuSaveProjectAs").addEventListener("click", (e) => { e.preventDefault(); save(true, false); });
    $("menuSavePortable").addEventListener("click", (e) => { e.preventDefault(); save(true, true); });
    $("menuCloseProject").addEventListener("click", close);
    $("menuExitApp").addEventListener("click", exitApp);
    $("btnBlankSave").addEventListener("click", () => save(false));
    $("btnBlankClose").addEventListener("click", close);
    $("menuProjectHub").addEventListener("click", goHub);
    $("btnHomeHub").addEventListener("click", goHub);
    $("btnClearRecent").addEventListener("click", () => { localStorage.removeItem(RECENT_KEY); renderRecent(); });
    document.querySelectorAll(".template-proj-btn").forEach((el) => el.addEventListener("click", () => openTemplate(el.dataset.template)));
    renderRecent();
  }
  return { bindEvents, openByPath };
})();
