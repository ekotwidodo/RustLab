// Application bootstrapper: mounts modular HTML views, routes loaded files, and binds global events.

window.RLMain = (() => {
  function setTheme(theme) {
    const darkThemes = ["dark", "ocean", "nord", "monokai"];
    const bs = darkThemes.includes(theme) ? "dark" : "light";
    document.documentElement.setAttribute("data-bs-theme", bs);
    document.documentElement.classList.remove("theme-ocean", "theme-nord", "theme-monokai");
    if (["ocean", "nord", "monokai"].includes(theme)) document.documentElement.classList.add(`theme-${theme}`);
    if (window.RL.$("themeIconWrap")) window.RL.$("themeIconWrap").innerHTML = window.RLIcons.get(bs === "dark" ? "sun" : "moon", 14);
    if (window.RL.state.activeTab === "viz" && window.RL.state.meta) window.RLViz.renderChart();
    if (window.RL.state.activeTab === "graph" && window.RL.state.graph) window.RLGraph.draw();
    if (window.RL.state.activeTab === "map" && window.RL.state.map) window.RLMap.draw();
  }

  function populateColumnSelects() {
    const { $, state, escapeHtml } = window.RL;
    const cols = state.meta.columns;
    const numCols = cols.filter((c) => c.dtype === "Integer" || c.dtype === "Float");
    const placeholder = `<option value="">-- Pilih Kolom --</option>`;
    const allOpts = placeholder + cols.map((c) => `<option value="${escapeHtml(c.name)}">${escapeHtml(c.name)} (${c.dtype})</option>`).join("");
    const numOpts = placeholder + (numCols.length ? numCols : cols).map((c) => `<option value="${escapeHtml(c.name)}">${escapeHtml(c.name)}</option>`).join("");

    $("gbCol1").innerHTML = allOpts; $("gbCol2").innerHTML = `<option value="">(Tidak Ada)</option>` + cols.map((c) => `<option value="${escapeHtml(c.name)}">${escapeHtml(c.name)}</option>`).join(""); $("gbAggCol").innerHTML = numOpts;
    $("pivIndex").innerHTML = allOpts; $("pivCol").innerHTML = allOpts; $("pivVal").innerHTML = numOpts;
    $("vizX").innerHTML = allOpts; $("vizY").innerHTML = numOpts;
    $("tfFillCol").innerHTML = allOpts; $("tfDropNullCol").innerHTML = `<option value="__ALL__">Semua Kolom (Any)</option>` + cols.map((c) => `<option value="${escapeHtml(c.name)}">${escapeHtml(c.name)}</option>`).join(""); $("tfManageCol").innerHTML = allOpts;
    $("stValCol").innerHTML = numOpts; $("stGrpCol").innerHTML = allOpts; $("anCol").innerHTML = numOpts;
    $("dupCol").innerHTML = `<option value="__ALL__">Semua Kolom (Baris Identik)</option>` + cols.map((c) => `<option value="${escapeHtml(c.name)}">${escapeHtml(c.name)}</option>`).join("");
    $("mgLeftKey").innerHTML = allOpts; $("ctWeight").innerHTML = `<option value="">(Tanpa Bobot)</option>` + numCols.map((c) => `<option value="${escapeHtml(c.name)}">${escapeHtml(c.name)}</option>`).join("");
    $("tsDateCol").innerHTML = allOpts; $("tsValCol").innerHTML = numOpts;
    window.RLTransform?.renderCastList?.(); window.RLStatsQA?.populateMultiX?.(); window.RLSqlLabs?.populateHelpers?.(); window.RLMlLab?.populateHelpers?.();

    $("numericColChips").innerHTML = numCols.map((c) => {
      const tok = /^[A-Za-z_][A-Za-z0-9_]*$/.test(c.name) ? c.name : `[${c.name}]`;
      return `<button type="button" class="btn btn-outline-secondary btn-sm py-0 px-2 expr-chip" data-token="${escapeHtml(tok)}">${escapeHtml(c.name)}</button>`;
    }).join("");
    document.querySelectorAll(".expr-chip").forEach((b) => b.addEventListener("click", () => {
      const inp = $("tfExpr"); inp.value = (inp.value ? inp.value + " " : "") + b.dataset.token; inp.focus();
    }));
  }

  async function onFileLoaded(resp) {
    const { $, state } = window.RL;
    state.viewMode = resp.view_mode;
    state.graph = resp.graph || null;
    state.map = resp.map || null;
    state.textDoc = resp.text_doc || null;
    state.imageDoc = resp.image_doc || null;
    $("emptyState").classList.add("d-none");
    $("blankProjectView").classList.add("d-none");

    if (resp.view_mode === "tabular" || resp.view_mode === "graph" || resp.view_mode === "map") {
      $("docWorkspace").classList.add("d-none");
      $("workspace").classList.remove("d-none");
      $("tabBtnGraphWrap").classList.toggle("d-none", resp.view_mode !== "graph");
      $("tabBtnMapWrap").classList.toggle("d-none", resp.view_mode !== "map");
      state.meta = resp.dataset; state.page = 1; state.sortCol = null; state.sortDir = "asc";
      state.filters = []; state.search = ""; $("globalSearch").value = ""; $("filterRowsContainer").innerHTML = "";
      window.RLTable.updateFilterSummaryBadge(); $("btnExport").disabled = false;
      window.RLTable.renderSidebarMeta(); populateColumnSelects(); window.RLCrosstab.init();
      window.RLIdeChrome?.openRightPanel?.("dataset", false);
      if (resp.dataset?.source_path) window.RLIdeFiles?.syncFolderFromFile?.(resp.dataset.source_path);
      if (!$("idePane").classList.contains("d-none")) window.RLIdeEditor?.setMode?.("split");
      if (resp.view_mode === "map" && resp.map) { window.RLSpatial.setupMap(resp.map); switchTab("map"); }
      else if (resp.view_mode === "graph" && resp.graph) { window.RLSpatial.setupGraph(resp.graph); switchTab("graph"); }
      else { switchTab("explorer"); }
      return;
    }

    state.meta = null; $("workspace").classList.add("d-none"); $("docWorkspace").classList.remove("d-none");
    $("btnExport").disabled = true; $("btnUndo").classList.add("d-none"); $("btnReset").classList.add("d-none");
    $("fileOptionsBox").classList.add("d-none"); $("truncatedAlert").classList.add("d-none");
    window.RLDocs.showDocMode(resp);
  }

  async function refreshActiveTab() {
    const { state, withBusy } = window.RL;
    // Only auto-compute safe lightweight views; Cross-Tab, Visuals & Stats wait for user selection
    const labels = { map: "Rendering Map...", graph: "Rendering Graph...", explorer: "Loading Table...", summary: "Computing Summary..." };
    await withBusy(labels[state.activeTab] || "Switching view...", async () => {
      if (state.activeTab === "map" && state.map) requestAnimationFrame(() => window.RLMap.draw());
      else if (state.activeTab === "graph" && state.graph) requestAnimationFrame(() => window.RLGraph.draw());
      else if (state.activeTab === "explorer") await window.RLTable.loadPage();
      else if (state.activeTab === "summary") await window.RLSummary.load();
    });
  }

  function switchTab(tab) {
    window.RL.state.activeTab = tab;
    document.querySelectorAll("#mainTabs .nav-link").forEach((b) => b.classList.toggle("active", b.dataset.tab === tab));
    document.querySelectorAll(".tab-pane-custom").forEach((s) => s.classList.toggle("d-none", s.id !== `tab-${tab}`));
    window.RLIdeChrome?.updateStatusBar?.();
    refreshActiveTab();
  }

  async function openFile(e) {
    if (e) e.preventDefault();
    const { invoke, getSelectedMaxRows, hideLoading, showToast } = window.RL;
    try { const resp = await invoke("open_file_dialog", { maxRows: getSelectedMaxRows() }); hideLoading(); if (resp) { await onFileLoaded(resp); showToast(`Loaded (${resp.view_mode})`, "success"); } }
    catch (err) { hideLoading(); showToast(String(err), "danger"); }
  }

  async function reloadFile() {
    const { $, invoke, state, getSelectedMaxRows, showLoading, hideLoading, showToast } = window.RL;
    if (!state.meta?.source_path) return;
    showLoading("Reloading...", "Applying file options...", true);
    try {
      const resp = await invoke("load_file_path", {
        path: state.meta.source_path, sheet: state.meta.sheet_names.length ? $("sheetSelect").value : null,
        hasHeader: $("chkHasHeader").checked, delimiter: null, maxRows: getSelectedMaxRows(),
      });
      hideLoading(); await onFileLoaded(resp);
    } catch (err) { hideLoading(); showToast(String(err), "danger"); }
  }

  function bootstrap() {
    const safe = (fn) => { try { fn(); } catch (e) { console.error("RustLab init:", e); } };
    [window.RLViewsShell, window.RLViewsData, window.RLViewsTools, window.RLViewsStats, window.RLViewsSql, window.RLViewsMl, window.RLViewsWorkflow, window.RLViewsIde, window.RLIdeChrome, window.RLModalsExtra].forEach((m) => safe(() => m.mount()));
    [window.RLSettings, window.RLAgent, window.RLSpatial, window.RLCrosstab, window.RLGroupBy, window.RLViz, window.RLStatsQA, window.RLSqlLabs, window.RLMlLab, window.RLWorkflow, window.RLIdeFiles, window.RLIdeEditor, window.RLIdeChrome, window.RLTransform, window.RLMerge, window.RLConverter, window.RLProject].forEach((m) => safe(() => m.bindEvents()));
    safe(() => window.RLDnd.bindAll());

    const { $, invoke, listen, state, activeFiltersPayload, showLoading, hideLoading, showToast } = window.RL;
    $("btnOpenFile").addEventListener("click", openFile);
    $("btnWelcomeOpen").addEventListener("click", openFile);
    $("btnBlankImport").addEventListener("click", openFile);
    document.querySelectorAll(".sample-btn").forEach((el) => el.addEventListener("click", async (e) => {
      e.preventDefault(); showLoading("Loading Sample...", "Preparing sample...", false);
      try { state.sampleName = el.dataset.sample; await onFileLoaded(await invoke("load_sample_dataset", { name: el.dataset.sample })); }
      catch (err) { showToast(String(err), "danger"); } finally { hideLoading(); }
    }));
    $("btnExport").addEventListener("click", async () => {
      try { const m = await invoke("export_data_dialog", { search: state.search || null, filters: activeFiltersPayload(), filterLogic: state.filterLogic }); if (m) showToast(m, "success"); } catch (e) { showToast(String(e), "danger"); }
    });
    $("btnUndo").addEventListener("click", async () => { try { state.meta = await invoke("undo_transform"); window.RLTable.renderSidebarMeta(); populateColumnSelects(); await refreshActiveTab(); } catch (e) { showToast(String(e), "danger"); } });
    $("btnReset").addEventListener("click", async () => { try { state.meta = await invoke("reset_dataset"); window.RLTable.renderSidebarMeta(); populateColumnSelects(); await refreshActiveTab(); } catch (e) { showToast(String(e), "danger"); } });
    $("btnTheme").addEventListener("click", () => {
      const order = ["light", "ocean", "dark", "nord", "monokai"];
      const cfg = window.RLSettings.load();
      cfg.theme = order[(order.indexOf(cfg.theme) + 1) % order.length];
      localStorage.setItem("rustlab_settings_v1", JSON.stringify(cfg));
      window.RLSettings.apply(cfg);
    });
    $("sheetSelect").addEventListener("change", reloadFile);
    $("chkHasHeader").addEventListener("change", reloadFile);
    $("loadLimitSelect").addEventListener("change", () => { if (state.meta?.source_path) reloadFile(); });

    document.querySelectorAll("#mainTabs .nav-link").forEach((b) => b.addEventListener("click", () => switchTab(b.dataset.tab)));
    $("globalSearch").addEventListener("input", (e) => { state.search = e.target.value; window.RLTable.debouncedFilter(); });
    $("btnAddFilter").addEventListener("click", window.RLTable.addFilter);
    $("filterLogic").addEventListener("change", (e) => { state.filterLogic = e.target.value; window.RLTable.onFilterChanged(); });
    $("btnClearFilters").addEventListener("click", () => { state.filters = []; state.search = ""; $("globalSearch").value = ""; $("filterRowsContainer").innerHTML = ""; window.RLTable.onFilterChanged(); });
    $("pageSizeSelect").addEventListener("change", (e) => { state.pageSize = Number(e.target.value); state.page = 1; window.RLTable.loadPage(); });
    $("btnPrevPage").addEventListener("click", () => { if (state.page > 1) { state.page--; window.RLTable.loadPage(); } });
    $("btnNextPage").addEventListener("click", () => { state.page++; window.RLTable.loadPage(); });
    $("btnRefreshSummary").addEventListener("click", window.RLSummary.load);
    $("btnExportSummary").addEventListener("click", window.RLSummary.exportSummary);
    $("btnExportHtmlReport").addEventListener("click", async () => {
      try { const m = await invoke("export_report_html_dialog", { search: state.search || null, filters: activeFiltersPayload(), filterLogic: state.filterLogic }); if (m) showToast(m, "success"); } catch (e) { showToast(String(e), "danger"); }
    });

    $("btnMdPreview").addEventListener("click", () => { $("docMarkdownView").classList.remove("d-none"); $("docTextView").classList.add("d-none"); $("btnMdPreview").className = "btn btn-primary btn-icon"; $("btnMdRaw").className = "btn btn-outline-secondary btn-icon"; });
    $("btnMdRaw").addEventListener("click", () => { $("docMarkdownView").classList.add("d-none"); $("docTextView").classList.remove("d-none"); $("btnMdRaw").className = "btn btn-primary btn-icon"; $("btnMdPreview").className = "btn btn-outline-secondary btn-icon"; });
    $("docSearchInput").addEventListener("input", (e) => { if (state.textDoc) window.RLDocs.renderCodeLines(state.textDoc.content, e.target.value); });
    $("btnCopyDoc").addEventListener("click", async () => { if (state.textDoc) { await navigator.clipboard.writeText(state.textDoc.content); showToast("Copied to clipboard.", "success"); } });
    $("btnImgZoomIn").addEventListener("click", () => { state.imgZoom = Math.min(5, state.imgZoom * 1.25); $("docImageEl").style.transform = `scale(${state.imgZoom})`; $("btnImgZoomReset").textContent = `${Math.round(state.imgZoom * 100)}%`; });
    $("btnImgZoomOut").addEventListener("click", () => { state.imgZoom = Math.max(0.2, state.imgZoom / 1.25); $("docImageEl").style.transform = `scale(${state.imgZoom})`; $("btnImgZoomReset").textContent = `${Math.round(state.imgZoom * 100)}%`; });
    $("btnImgZoomReset").addEventListener("click", () => { state.imgZoom = 1; $("docImageEl").style.transform = "scale(1)"; $("btnImgZoomReset").textContent = "100%"; });

    $("btnCancelLoad").addEventListener("click", async () => { $("loadingStage").textContent = "Cancelling..."; await invoke("cancel_load"); });
    listen("load-progress", ({ payload: p }) => {
      if (!p) return;
      $("loadingOverlay").classList.remove("d-none"); $("btnCancelLoad").classList.remove("d-none");
      $("loadingStage").textContent = p.stage || "Loading..."; $("loadingMessage").textContent = p.message || "";
      const pct = Math.max(0, Math.min(100, Math.round(p.percent || 0)));
      $("loadingBar").style.width = `${pct}%`; $("loadingRows").textContent = `${(p.rows_loaded || 0).toLocaleString()} rows`; $("loadingPercent").textContent = `${pct}%`;
    });
    listen("tauri://drag-enter", () => $("dropOverlay").classList.remove("d-none"));
    listen("tauri://drag-leave", () => $("dropOverlay").classList.add("d-none"));
    listen("tauri://drag-drop", async ({ payload }) => {
      $("dropOverlay").classList.add("d-none");
      const p = payload?.paths?.[0]; if (!p) return;
      if (p.toLowerCase().endsWith(".rlab")) { await window.RLProject.openByPath(p); return; }
      showLoading("Opening file...", "Starting streaming reader...", true);
      try { await onFileLoaded(await invoke("load_file_path", { path: p, sheet: null, hasHeader: null, delimiter: null, maxRows: window.RL.getSelectedMaxRows() })); }
      catch (err) { showToast(String(err), "danger"); } finally { hideLoading(); }
    });

    // Auto-open file passed via OS double-click / file association (.rlab, .csv, .xlsx)
    invoke("get_startup_file_cmd").then(async (p) => {
      if (!p) return;
      if (p.toLowerCase().endsWith(".rlab")) { await window.RLProject.openByPath(p); return; }
      try { await onFileLoaded(await invoke("load_file_path", { path: p, sheet: null, hasHeader: null, delimiter: null, maxRows: window.RL.getSelectedMaxRows() })); } catch (_) {}
    }).catch(() => {});
  }

  document.addEventListener("DOMContentLoaded", bootstrap);
  return { setTheme, populateColumnSelects, onFileLoaded, switchTab };
})();
