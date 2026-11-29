// Multi-Tab Script Editor, Line Numbers Gutter, Console Runner (SQL/Python/R/JS),
// and RStudio-style draggable Split-Pane controller.

window.RLIdeEditor = (() => {
  let tabs = [], activeId = null, seq = 1, mode = "off", lastTable = null;

  const detectLang = (name) => {
    const ext = (name.split(".").pop() || "").toLowerCase();
    return { sql: "sql", py: "python", r: "r", js: "js", mjs: "js", md: "md" }[ext] || "txt";
  };

  const hasStudioContent = () => !window.RL.$("workspace").classList.contains("d-none") || !window.RL.$("docWorkspace").classList.contains("d-none");
  const preferredOpenMode = () => (hasStudioContent() ? "split" : "full");

  function setMode(next) {
    const { $ } = window.RL;
    mode = next;
    const pane = $("idePane"), res = $("ideResizer"), studio = $("studioWrap");
    const btnIde = $("btnToggleIde"), btnSplit = $("btnToggleSplit");
    pane.classList.toggle("d-none", mode === "off");
    pane.classList.toggle("ide-full", mode === "full");
    res.classList.toggle("d-none", mode !== "split");
    studio.classList.toggle("d-none", mode === "full");
    btnSplit.classList.toggle("d-none", mode === "off" || !hasStudioContent());
    btnIde.classList.toggle("active", mode !== "off");
    window.RLIdeChrome?.syncIdeActive?.(mode !== "off");
    if (mode !== "off" && !tabs.length) newTab("sql");
    if (window.RL.state.activeTab === "map" && window.RL.state.map) setTimeout(() => window.RLMap.draw(), 60);
  }

  function insertAtCursor(text) {
    const ta = window.RL.$("ideCodeArea");
    if (!ta || mode === "off") return false;
    const s = ta.selectionStart ?? ta.value.length, e = ta.selectionEnd ?? ta.value.length;
    ta.value = ta.value.slice(0, s) + text + ta.value.slice(e);
    ta.selectionStart = ta.selectionEnd = s + text.length;
    ta.focus();
    ta.dispatchEvent(new Event("input"));
    return true;
  }

  function currentTab() { return tabs.find((t) => t.id === activeId) || null; }

  function updateGutter() {
    const ta = window.RL.$("ideCodeArea"), gut = window.RL.$("ideGutter");
    const lines = (ta.value.match(/\n/g) || []).length + 1;
    let buf = ""; for (let i = 1; i <= lines; i++) buf += i + "\n";
    gut.textContent = buf; gut.scrollTop = ta.scrollTop;
  }

  function updateCursor() {
    const ta = window.RL.$("ideCodeArea"), pre = ta.value.slice(0, ta.selectionStart);
    window.RL.$("ideCursorInfo").textContent = `Ln ${(pre.match(/\n/g) || []).length + 1}, Col ${pre.length - pre.lastIndexOf("\n")}`;
  }

  function renderTabs() {
    const { $, escapeHtml } = window.RL;
    $("ideTabList").innerHTML = tabs.map((t) => `<div class="ide-tab ${t.id === activeId ? "active" : ""}" data-id="${t.id}" title="${escapeHtml(t.path || t.name)}"><span>${escapeHtml(t.name)}${t.dirty ? " &bull;" : ""}</span><button type="button" class="ide-tab-close" data-close="${t.id}">&times;</button></div>`).join("");
    $("ideTabList").querySelectorAll(".ide-tab").forEach((el) => el.addEventListener("click", (e) => { if (e.target.dataset.close) closeTab(Number(e.target.dataset.close)); else activateTab(Number(el.dataset.id)); }));
  }

  function activateTab(id) {
    const { $ } = window.RL; activeId = id; const t = currentTab();
    if (t) { $("ideCodeArea").value = t.content; $("ideLangSelect").value = t.lang; updateGutter(); updateCursor(); window.RLIdeHighlight?.render?.(); }
    renderTabs();
  }

  function newTab(lang = "sql") {
    const ext = { sql: "sql", python: "py", r: "R", js: "js", md: "md", txt: "txt" }[lang] || "sql";
    const starter = lang === "sql" ? "-- Run with Ctrl+Enter\nSELECT * FROM data LIMIT 25;\n"
      : lang === "python" ? "# Run with Ctrl+Enter (uses local Python)\nprint('Hello from RustLab IDE!')\n"
      : lang === "r" ? "# Run with Ctrl+Enter (uses local Rscript)\ncat('Hello from RustLab IDE!\\n')\n" : "";
    const id = seq++;
    tabs.push({ id, name: `script_${id}.${ext}`, path: null, lang, content: starter, dirty: false });
    if (mode === "off") setMode(preferredOpenMode());
    activateTab(id);
  }

  function newNamedTab(name) {
    const id = seq++;
    tabs.push({ id, name, path: null, lang: detectLang(name), content: "", dirty: true });
    if (mode === "off") setMode(preferredOpenMode());
    activateTab(id);
  }

  async function openFile(path, name) {
    const existing = tabs.find((t) => t.path === path);
    if (existing) { if (mode === "off") setMode(preferredOpenMode()); activateTab(existing.id); return; }
    try {
      const content = await window.RL.invoke("read_script_file", { path });
      const id = seq++;
      tabs.push({ id, name, path, lang: detectLang(name), content, dirty: false });
      if (mode === "off") setMode(preferredOpenMode());
      activateTab(id);
    } catch (err) { window.RL.showToast(String(err), "danger"); }
  }

  function closeByPath(path) { const t = tabs.find((x) => x.path === path); if (t) closeTab(t.id); }
  function closeTab(id) {
    const idx = tabs.findIndex((t) => t.id === id); if (idx < 0) return;
    tabs.splice(idx, 1);
    if (!tabs.length) { activeId = null; window.RL.$("ideCodeArea").value = ""; updateGutter(); renderTabs(); setMode("off"); return; }
    activateTab(tabs[Math.max(0, idx - 1)].id);
  }

  async function saveCurrent(forceSaveAs = false) {
    const t = currentTab(); if (!t) return;
    try {
      const saved = await window.RL.invoke("save_script_file", { path: forceSaveAs ? null : t.path, content: t.content, defaultName: t.name });
      if (!saved) return;
      t.path = saved; t.name = saved.split(/[\\/]/).pop(); t.dirty = false;
      renderTabs();
      window.RL.showToast(`Skrip tersimpan: ${t.name}`, "success");
    } catch (err) { window.RL.showToast(String(err), "danger"); }
  }

  async function runCurrent() {
    const { $, invoke, withBtn, escapeHtml, fmtThousands } = window.RL;
    const t = currentTab(); if (!t) return;
    const ta = $("ideCodeArea");
    const sel = ta.value.substring(ta.selectionStart, ta.selectionEnd).trim();
    const code = sel || t.content;
    if (!code.trim()) return;

    window.RLIdeChrome?.toggleBottomPanel?.(true);
    await withBtn("btnIdeRun", "Running...", async () => {
      try {
        const res = await invoke("run_script_cmd", { language: t.lang, code, cwd: window.RLIdeFiles.getRootFolder() });
        const badge = $("ideRunBadge");
        badge.classList.remove("d-none");
        badge.className = `badge ${res.ok ? "text-bg-success" : "text-bg-danger"}`;
        badge.textContent = `${res.ok ? "OK" : "ERR"} • ${res.duration_ms} ms`;

        const out = $("ideConsoleOut");
        lastTable = res.table || null;
        $("btnIdeExportOut").classList.toggle("d-none", !lastTable || !lastTable.rows.length);

        if (res.table && res.table.rows.length) {
          const ths = res.table.headers.map((h) => `<th>${escapeHtml(h)}</th>`).join("");
          const trs = res.table.rows.slice(0, 200).map((r) => `<tr>${r.map((c, i) => `<td>${escapeHtml(fmtThousands(c, res.table.headers[i]))}</td>`).join("")}</tr>`).join("");
          out.innerHTML = `<div class="text-success mb-1">${escapeHtml(res.stdout)}</div><div class="table-responsive"><table class="table table-sm table-striped table-bordered mb-0 small bg-body"><thead><tr>${ths}</tr></thead><tbody>${trs}</tbody></table></div>`;
        } else {
          const std = res.stdout ? `<div>${escapeHtml(res.stdout)}</div>` : "";
          const err = res.stderr ? `<div class="text-danger">${escapeHtml(res.stderr)}</div>` : "";
          out.innerHTML = std + err || `<span class="text-muted">(Selesai tanpa output)</span>`;
        }
      } catch (err) {
        $("ideConsoleOut").innerHTML = `<div class="text-danger">${escapeHtml(String(err))}</div>`;
      }
    });
  }

  function bindResizer() {
    const { $ } = window.RL;
    const res = $("ideResizer"), pane = $("idePane"), split = $("ideMainSplit");
    let dragging = false;
    res.addEventListener("pointerdown", (e) => { dragging = true; pane.classList.add("no-transition"); res.classList.add("dragging"); res.setPointerCapture(e.pointerId); });
    res.addEventListener("pointermove", (e) => {
      if (!dragging) return;
      const rect = split.getBoundingClientRect();
      const pct = Math.max(24, Math.min(76, ((e.clientX - rect.left) / rect.width) * 100));
      pane.style.width = `${pct}%`;
    });
    res.addEventListener("pointerup", () => { if (!dragging) return; dragging = false; pane.classList.remove("no-transition"); res.classList.remove("dragging"); window.RLMap?.draw?.(); });
  }

  function bindEvents() {
    const { $ } = window.RL;
    const ta = $("ideCodeArea");
    $("btnToggleIde").addEventListener("click", () => setMode(mode === "off" ? preferredOpenMode() : "off"));
    $("btnToggleSplit").addEventListener("click", () => setMode(mode === "split" ? "full" : "split"));
    $("btnIdeClosePane").addEventListener("click", () => setMode("off"));
    $("btnIdeNewTab").addEventListener("click", () => newTab($("ideLangSelect").value));
    $("btnIdeRun").addEventListener("click", runCurrent);
    $("btnIdeSave").addEventListener("click", () => saveCurrent(false));
    $("btnIdeSaveAs").addEventListener("click", () => saveCurrent(true));
    $("btnIdeClearConsole").addEventListener("click", () => { $("ideConsoleOut").textContent = ""; $("ideRunBadge").classList.add("d-none"); $("btnIdeExportOut").classList.add("d-none"); lastTable = null; });
    $("btnIdeExportOut").addEventListener("click", async () => {
      if (!lastTable) return;
      try { const m = await window.RL.invoke("export_table_dialog", { headers: lastTable.headers, rows: lastTable.rows }); if (m) window.RL.showToast(m, "success"); } catch (e) { window.RL.showToast(String(e), "danger"); }
    });
    $("ideLangSelect").addEventListener("change", (e) => { const t = currentTab(); if (t) { t.lang = e.target.value; } window.RLIdeHighlight?.render?.(); });
    $("btnIdeFindToggle").addEventListener("click", () => window.RLIdeHighlight?.toggleFind?.());
    ta.addEventListener("input", () => { const t = currentTab(); if (t) { t.content = ta.value; if (!t.dirty) { t.dirty = true; renderTabs(); } } updateGutter(); updateCursor(); window.RLIdeHighlight?.render?.(); });
    ta.addEventListener("scroll", () => { $("ideGutter").scrollTop = ta.scrollTop; const pre = $("ideHighlight"); if (pre) { pre.scrollTop = ta.scrollTop; pre.scrollLeft = ta.scrollLeft; } });
    ta.addEventListener("click", updateCursor); ta.addEventListener("keyup", updateCursor);
    ta.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") { e.preventDefault(); saveCurrent(false); }
      else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f") { e.preventDefault(); window.RLIdeHighlight?.toggleFind?.(true); }
      else if ((e.ctrlKey || e.metaKey) && e.key === "Enter") { e.preventDefault(); runCurrent(); }
      else if (e.key === "Tab") { e.preventDefault(); const s = ta.selectionStart, end = ta.selectionEnd; ta.value = ta.value.slice(0, s) + "  " + ta.value.slice(end); ta.selectionStart = ta.selectionEnd = s + 2; ta.dispatchEvent(new Event("input")); }
    });
    window.RLIdeHighlight?.bindFindEvents?.();
    bindResizer();
  }

  return { bindEvents, openFile, newTab, newNamedTab, closeByPath, setMode, insertAtCursor };
})();
