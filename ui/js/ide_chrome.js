// Renders & wires the VS Code Activity Bar, Native IDE Menu Bar, Bottom Console Drawer,
// Right Dataset/Assistant Panel, and Live Status Bar.

window.RLIdeChrome = (() => {
  const ic = (name, sz = 18) => window.RLIcons.get(name, sz);
  const VIEW_NAMES = {
    explorer: "Data Table", summary: "Summary (df.describe)", crosstab: "Multi-Variable Cross-Tab",
    groupby: "GroupBy & Pivot", viz: "Visualizations & Correlation", stats: "Stats & QA",
    sql: "SQL & Labs", ml: "Data Engineering & ML Lab", workflow: "End-to-End Workflow Studio", transform: "Transform & Merge", map: "GeoJSON Map", graph: "Knowledge Graph",
  };
  let rightTab = "dataset";

  function openModal(id) {
    const el = document.getElementById(id);
    if (el && window.bootstrap?.Modal) window.bootstrap.Modal.getOrCreateInstance(el).show();
  }

  function mount() {
    const bar = document.getElementById("activityBar");
    if (!bar) return;
    bar.innerHTML = `
      <button id="actFiles" type="button" class="act-btn" title="Workspace Explorer (Toggle Left Sidebar)">${ic("folder")}</button>
      <button id="actCols" type="button" class="act-btn" title="Active Dataset & Columns (Right Panel)">${ic("table")}</button>
      <button id="actIde" type="button" class="act-btn" title="Script Editor (Ctrl+E)">${ic("edit")}</button>
      <button id="actConsole" type="button" class="act-btn" title="Console & Output (Ctrl+\`)">${ic("code")}</button>
      <button id="actAgent" type="button" class="act-btn" title="Local Data Assistant (Ctrl+L)">${ic("bot")}</button>
      <button id="actConvert" type="button" class="act-btn" title="File Converter & Optimizer">${ic("convert")}</button>
      <div class="mt-auto w-100 d-flex flex-column align-items-center gap-1">
        <button id="actSettings" type="button" class="act-btn" title="Settings & Language">${ic("settings")}</button>
        <button id="actAbout" type="button" class="act-btn" title="About RustLab">${ic("info")}</button>
      </div>
    `;
  }

  function toggleLeftSidebar(forceOpen) {
    const { $ } = window.RL;
    const sb = $("appSidebar");
    const open = forceOpen !== undefined ? forceOpen : sb.classList.contains("collapsed");
    sb.classList.toggle("collapsed", !open);
    $("actFiles")?.classList.toggle("active", open);
    $("btnTbLeftSide")?.classList.toggle("active", open);
    if (window.RL.state.activeTab === "map" && window.RL.state.map) setTimeout(() => window.RLMap.draw(), 50);
  }

  function openRightPanel(tab, allowCollapse = false) {
    const { $ } = window.RL;
    const pane = $("rightAssistantPane");
    const isCollapsed = pane.classList.contains("collapsed");
    if (allowCollapse && !isCollapsed && rightTab === tab) {
      pane.classList.add("collapsed");
      $("actCols")?.classList.remove("active");
      $("actAgent")?.classList.remove("active");
      $("btnTbRightPane")?.classList.remove("active");
      return;
    }
    pane.classList.remove("collapsed");
    rightTab = tab;
    const isAssist = tab === "assistant";
    $("rightDatasetBody").classList.toggle("d-none", isAssist);
    $("rightAssistantBody").classList.toggle("d-none", !isAssist);
    $("rightTabDataset").classList.toggle("active", !isAssist);
    $("rightTabAssistant").classList.toggle("active", isAssist);
    $("actCols")?.classList.toggle("active", !isAssist);
    $("actAgent")?.classList.toggle("active", isAssist);
    $("btnTbRightPane")?.classList.add("active");
    if (isAssist) setTimeout(() => $("agentPromptInput")?.focus(), 40);
    if (window.RL.state.activeTab === "map" && window.RL.state.map) setTimeout(() => window.RLMap.draw(), 50);
  }

  function toggleBottomPanel(forceOpen) {
    const { $ } = window.RL;
    const bp = $("bottomPanel"), res = $("bottomResizer");
    const open = forceOpen !== undefined ? forceOpen : bp.classList.contains("collapsed");
    bp.classList.toggle("collapsed", !open);
    res.classList.toggle("d-none", !open);
    $("actConsole")?.classList.toggle("active", open);
    $("btnTbBottomPane")?.classList.toggle("active", open);
    if (window.RL.state.activeTab === "map" && window.RL.state.map) setTimeout(() => window.RLMap.draw(), 220);
  }

  function syncIdeActive(isOpen) {
    window.RL.$("actIde")?.classList.toggle("active", !!isOpen);
    window.RL.$("btnToggleIde")?.classList.toggle("active", !!isOpen);
  }

  function updateStatusBar() {
    const { $, state } = window.RL;
    const title = state.meta ? `${state.meta.source_name} — RustLab IDE` : (state.projectName ? `${state.projectName}.rlab — RustLab IDE` : "RustLab IDE");
    if ($("wbCenterTitle")) $("wbCenterTitle").textContent = title;
    if ($("activeViewBreadcrumb")) $("activeViewBreadcrumb").textContent = VIEW_NAMES[state.activeTab] || state.activeTab;
    if ($("sbProject")) $("sbProject").textContent = state.projectName ? `${state.projectName}.rlab` : "RustLab IDE";
    if ($("sbShape")) $("sbShape").textContent = state.meta ? `${state.meta.row_count.toLocaleString("en-US")} rows × ${state.meta.col_count} cols` : "Ready";
    if ($("sbFormat")) $("sbFormat").textContent = state.meta?.file_format || "";
    if ($("sbLang")) $("sbLang").textContent = (window.RLI18n?.getLang?.() || "en").toUpperCase();
  }

  function bindNativeMenus() {
    const dds = [...document.querySelectorAll("#ideMenuBar .ide-menu-dd")];
    const closeAll = () => dds.forEach((d) => d.classList.remove("open"));
    dds.forEach((dd) => {
      const btn = dd.querySelector(".ide-menu-btn");
      btn.addEventListener("click", (e) => { e.stopPropagation(); const open = dd.classList.contains("open"); closeAll(); if (!open) dd.classList.add("open"); });
      btn.addEventListener("mouseenter", () => { if (dds.some((x) => x.classList.contains("open"))) { closeAll(); dd.classList.add("open"); } });
      dd.querySelectorAll(".dropdown-item").forEach((a) => a.addEventListener("click", () => closeAll()));
    });
    document.addEventListener("click", (e) => { if (!e.target.closest("#ideMenuBar")) closeAll(); });
    document.addEventListener("keydown", (e) => { if (e.key === "Escape") closeAll(); });
    document.querySelectorAll(".ide-theme-pick").forEach((a) => a.addEventListener("click", (e) => {
      e.preventDefault(); const cfg = window.RLSettings.load(); cfg.theme = a.dataset.theme;
      localStorage.setItem("rustlab_settings_v1", JSON.stringify(cfg)); window.RLSettings.apply(cfg);
    }));
    document.querySelectorAll(".ide-analyze-pick").forEach((a) => a.addEventListener("click", (e) => {
      e.preventDefault();
      if (!window.RL.state.meta) { window.RL.showToast("Open a dataset first to use Analyze views.", "warning"); return; }
      window.RLMain.switchTab(a.dataset.tab);
      updateStatusBar();
    }));
  }

  function bindBottomResizer() {
    const { $ } = window.RL;
    const res = $("bottomResizer"), bp = $("bottomPanel");
    let drag = false, startY = 0, startH = 220;
    res?.addEventListener("pointerdown", (e) => { drag = true; startY = e.clientY; startH = bp.offsetHeight; bp.classList.add("no-transition"); res.classList.add("dragging"); res.setPointerCapture(e.pointerId); });
    res?.addEventListener("pointermove", (e) => { if (drag) bp.style.height = `${Math.max(110, Math.min(520, startH + (startY - e.clientY)))}px`; });
    res?.addEventListener("pointerup", () => { if (!drag) return; drag = false; bp.classList.remove("no-transition"); res.classList.remove("dragging"); window.RLMap?.draw?.(); });
  }

  function bindEvents() {
    bindNativeMenus(); bindBottomResizer();
    const { $ } = window.RL;
    const on = (id, fn) => $(id)?.addEventListener("click", (e) => { e.preventDefault(); fn(); });

    $("actFiles")?.addEventListener("click", () => toggleLeftSidebar());
    $("actCols")?.addEventListener("click", () => openRightPanel("dataset", true));
    $("actIde")?.addEventListener("click", () => $("btnToggleIde")?.click());
    $("actConsole")?.addEventListener("click", () => toggleBottomPanel());
    $("actAgent")?.addEventListener("click", () => openRightPanel("assistant", true));
    $("actConvert")?.addEventListener("click", () => openModal("converterModal"));
    $("actSettings")?.addEventListener("click", () => openModal("settingsModal"));
    $("actAbout")?.addEventListener("click", () => openModal("aboutModal"));

    $("btnTbLeftSide")?.addEventListener("click", () => toggleLeftSidebar());
    $("btnTbBottomPane")?.addEventListener("click", () => toggleBottomPanel());
    $("btnTbRightPane")?.addEventListener("click", () => openRightPanel(rightTab, true));
    $("btnIdeCloseBottom")?.addEventListener("click", () => toggleBottomPanel(false));
    $("btnCloseRightPane")?.addEventListener("click", () => openRightPanel(rightTab, true));
    $("rightTabDataset")?.addEventListener("click", () => openRightPanel("dataset", false));
    $("rightTabAssistant")?.addEventListener("click", () => openRightPanel("assistant", false));

    on("menuOpenFolder", () => { toggleLeftSidebar(true); window.RLIdeFiles.openFolder(); });
    on("menuOpenSettings", () => openModal("settingsModal"));
    on("menuOpenConverter", () => openModal("converterModal"));
    on("menuOpenAgent", () => openRightPanel("assistant", false));
    on("menuOpenAbout", () => openModal("aboutModal"));
    on("menuEditUndo", () => $("btnUndo")?.click());
    on("menuEditReset", () => $("btnReset")?.click());
    on("menuEditFind", () => { if ($("idePane").classList.contains("d-none")) window.RLIdeEditor.setMode("split"); window.RLIdeHighlight?.toggleFind?.(true); });
    on("menuEditSaveScript", () => $("btnIdeSave")?.click());
    on("menuViewCols", () => openRightPanel("dataset", false));
    on("menuViewFiles", () => toggleLeftSidebar(true));
    on("menuViewIdeSplit", () => window.RLIdeEditor.setMode("split"));
    on("menuViewIdeFull", () => window.RLIdeEditor.setMode("full"));
    on("menuRunScript", () => { if ($("idePane").classList.contains("d-none")) window.RLIdeEditor.setMode("split"); $("btnIdeRun")?.click(); });
    on("menuNewSql", () => window.RLIdeEditor.newTab("sql"));
    on("menuNewPy", () => window.RLIdeEditor.newTab("python"));
    on("menuNewR", () => window.RLIdeEditor.newTab("r"));

    document.addEventListener("keydown", (e) => {
      if (!(e.ctrlKey || e.metaKey)) return;
      const k = e.key.toLowerCase();
      if (k === "l") { e.preventDefault(); openRightPanel("assistant", true); }
      else if (k === "`") { e.preventDefault(); toggleBottomPanel(); }
      else if (k === "o") { e.preventDefault(); $("btnOpenFile")?.click(); }
      else if (k === "e" && document.activeElement?.tagName !== "TEXTAREA") { e.preventDefault(); $("btnToggleIde")?.click(); }
    });

    $("sbLang")?.addEventListener("click", () => {
      const cfg = window.RLSettings.load();
      cfg.lang = (window.RLI18n?.getLang?.() || "en") === "en" ? "id" : "en";
      localStorage.setItem("rustlab_settings_v1", JSON.stringify(cfg));
      window.RLSettings.apply(cfg);
    });
    const obs = new MutationObserver(() => { if ($("sbCursor") && $("ideCursorInfo")) $("sbCursor").textContent = $("ideCursorInfo").textContent; });
    if ($("ideCursorInfo")) obs.observe($("ideCursorInfo"), { childList: true, characterData: true, subtree: true });
    updateStatusBar();
  }

  return { mount, bindEvents, updateStatusBar, syncIdeActive, toggleLeftSidebar, toggleBottomPanel, openRightPanel };
})();
