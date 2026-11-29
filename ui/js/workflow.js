// End-to-End Workflow Studio controller: manages stages, step config, crawler engine check, and sequential runner.

window.RLWorkflow = (() => {
  let wf = { name: "", description: "", steps: [], edges: [] };
  let selectedId = null;

  function openStudio(tplKey = null) {
    const { $ } = window.RL;
    if (tplKey && window.RLWorkflowDefs.TEMPLATES[tplKey]) loadWorkflowObj(window.RLWorkflowDefs.TEMPLATES[tplKey]());
    else if (!wf.steps.length) loadWorkflowObj(window.RLWorkflowDefs.TEMPLATES.etl_ml_pipeline());
    $("emptyState")?.classList.add("d-none");
    $("blankProjectView")?.classList.add("d-none");
    $("docWorkspace")?.classList.add("d-none");
    $("workspace")?.classList.remove("d-none");
    window.RLMain.switchTab("workflow");
    renderSteps();
  }

  function loadWorkflowObj(obj) {
    const { $ } = window.RL;
    wf = { name: obj.name || "Untitled Workflow", description: obj.description || "", steps: obj.steps || [], edges: obj.edges };
    window.RLWorkflowDefs.ensureGraph(wf);
    selectedId = wf.steps[0]?.id || null;
    if ($("wfName")) $("wfName").value = wf.name;
    if ($("wfDesc")) $("wfDesc").value = wf.description;
    renderSteps(); renderConfig();
  }

  function renderSteps() {
    window.RLWorkflowGraph?.render(window.RL.$("wfGraphCanvas"), {
      getWf: () => wf,
      getSel: () => selectedId,
      onSelect: (id) => { selectedId = id; renderConfig(); },
      onChange: () => { renderSteps(); renderConfig(); },
    });
  }

  function renderConfig() {
    const { $, escapeHtml } = window.RL;
    const box = $("wfStepConfig"), runBtn = $("btnWfRunOne");
    const step = wf.steps.find((s) => s.id === selectedId);
    if (!step) { box.innerHTML = "Pilih salah satu langkah di sebelah kiri untuk mengatur parameter."; runBtn?.classList.add("d-none"); return; }
    runBtn?.classList.remove("d-none");
    const c = step.cfg;
    let fields = `<div class="mb-2"><label class="form-label tiny-label text-muted mb-1">Catatan / Tujuan Langkah</label><input class="form-control form-control-sm wf-inp" data-k="__note" value="${escapeHtml(step.note || "")}" placeholder="Misal: Ambil artikel berita utama..." /></div>`;
    if (step.type === "crawl_web") {
      fields += `<div class="mb-2"><label class="form-label tiny-label text-muted mb-1">Crawler Engine (Open-Source)</label><select class="form-select form-select-sm wf-inp" data-k="engine">
        <option value="native_article" ${c.engine === "native_article" ? "selected" : ""}>Built-in Native Crawler — Article &amp; Clean Text (Zero Setup)</option>
        <option value="native_table" ${c.engine === "native_table" ? "selected" : ""}>Built-in Native Crawler — Extract HTML &lt;table&gt;</option>
        <option value="native_json" ${c.engine === "native_json" ? "selected" : ""}>Built-in Native Crawler — REST JSON API</option>
        <option value="trafilatura" ${c.engine === "trafilatura" ? "selected" : ""}>Trafilatura (Open-Source Python — pip install trafilatura)</option>
        <option value="crawl4ai" ${c.engine === "crawl4ai" ? "selected" : ""}>Crawl4AI (Open-Source Python — pip install crawl4ai)</option>
      </select></div><div class="mb-1"><label class="form-label tiny-label text-muted mb-1">Daftar URL (1 URL per baris)</label><textarea class="form-control form-control-sm font-monospace wf-inp" data-k="urls" rows="3" placeholder="https://...">${escapeHtml(c.urls || "")}</textarea></div>`;
    } else if (step.type === "load_file") {
      fields += `<div class="mb-1"><label class="form-label tiny-label text-muted mb-1">Path File Lokal (CSV / Excel / JSON)</label><input class="form-control form-control-sm wf-inp" data-k="path" value="${escapeHtml(c.path || "")}" placeholder="Kosongkan untuk buka File Dialog saat dijalankan" /></div>`;
    } else if (step.type === "load_sample") {
      fields += `<select class="form-select form-select-sm wf-inp" data-k="sample"><option value="sales" ${c.sample === "sales" ? "selected" : ""}>Retail Sales Dataset (CSV)</option><option value="employees" ${c.sample === "employees" ? "selected" : ""}>Employees Dataset (JSON)</option></select>`;
    } else if (step.type === "sql_query") {
      fields += `<textarea class="form-control form-control-sm font-monospace wf-inp" data-k="sql" rows="3">${escapeHtml(c.sql || "")}</textarea>`;
    } else if (step.type === "ml_pareto") {
      fields += `<div class="row g-2"><div class="col-6"><label class="tiny-label text-muted">Kolom Kategori</label><input class="form-control form-control-sm wf-inp" data-k="category_col" value="${escapeHtml(c.category_col || "")}" /></div><div class="col-6"><label class="tiny-label text-muted">Kolom Nilai Numerik</label><input class="form-control form-control-sm wf-inp" data-k="value_col" value="${escapeHtml(c.value_col || "")}" /></div></div>`;
    } else if (["ml_kmeans", "ml_pca", "ml_logreg"].includes(step.type)) {
      if (step.type === "ml_logreg") fields += `<div class="mb-2"><label class="tiny-label text-muted">Kolom Target Biner (2 kelas)</label><input class="form-control form-control-sm wf-inp" data-k="target_col" value="${escapeHtml(c.target_col || "")}" /></div>`;
      fields += `<div class="mb-2"><label class="tiny-label text-muted">Fitur Numerik (pisahkan koma)</label><input class="form-control form-control-sm wf-inp" data-k="columns" value="${escapeHtml(c.columns || "")}" /></div>`;
      if (step.type === "ml_kmeans") fields += `<div><label class="tiny-label text-muted">Jumlah Cluster (K)</label><input type="number" min="2" max="10" class="form-control form-control-sm wf-inp" data-k="k" value="${c.k || 3}" /></div>`;
      if (step.type === "ml_pca") fields += `<div><label class="tiny-label text-muted">Jumlah Komponen (2-4)</label><input type="number" min="2" max="4" class="form-control form-control-sm wf-inp" data-k="n_components" value="${c.n_components || 2}" /></div>`;
    } else if (step.type !== "drop_duplicates" && step.type !== "summary") {
      if (step.type !== "eng_train_test") fields += `<div class="mb-2"><label class="tiny-label text-muted">Kolom Target (kosong = semua kolom utk drop_nulls)</label><input class="form-control form-control-sm wf-inp" data-k="column" value="${escapeHtml(c.column || "")}" /></div>`;
      if (["eng_text_clean", "eng_bin", "eng_train_test"].includes(step.type)) {
        fields += `<div><label class="tiny-label text-muted">Parameter (mode: trim/lower/upper/title/squish, atau jumlah bin / % train)</label><input class="form-control form-control-sm wf-inp" data-k="param" value="${escapeHtml(c.param || "")}" /></div>`;
      }
    }
    box.innerHTML = fields;
    box.querySelectorAll(".wf-inp").forEach((inp) => inp.addEventListener("input", () => {
      if (inp.dataset.k === "__note") step.note = inp.value; else step.cfg[inp.dataset.k] = inp.value;
      renderSteps();
    }));
  }

  async function syncMeta(meta) {
    window.RL.state.meta = meta;
    window.RL.$("btnExport").disabled = false;
    window.RLTable.renderSidebarMeta(); window.RLMain.populateColumnSelects();
    window.RLIdeChrome?.openRightPanel?.("dataset", false); window.RLIdeChrome?.updateStatusBar?.();
    window.RL.$("btnWfViewData")?.classList.remove("d-none");
  }

  function showPreview(headers, rows) {
    const { $, escapeHtml } = window.RL;
    const w = $("wfPreviewWrap");
    if (!headers?.length) { w.classList.add("d-none"); return; }
    w.classList.remove("d-none");
    w.innerHTML = `<table class="table table-sm table-bordered small mb-0"><thead><tr>${headers.map((h) => `<th>${escapeHtml(h)}</th>`).join("")}</tr></thead><tbody>${rows.slice(0, 15).map((r) => `<tr>${r.map((v) => `<td>${escapeHtml(String(v))}</td>`).join("")}</tr>`).join("")}</tbody></table>`;
  }

  async function runSteps(list) {
    const { $, escapeHtml, showToast } = window.RL;
    const log = $("wfRunLog");
    log.innerHTML = ""; $("wfPreviewWrap").classList.add("d-none");
    for (const s of list) {
      s.status = "running"; renderSteps();
      const t0 = performance.now();
      try {
        const res = await window.RLWorkflowDefs.execStep(s, syncMeta);
        s.status = "done"; renderSteps();
        const ms = Math.round(performance.now() - t0);
        log.insertAdjacentHTML("beforeend", `<div class="mb-1 text-success">&#10003; <strong>${escapeHtml(window.RLWorkflowDefs.META[s.type]?.label || s.type)}</strong> (${ms} ms): ${escapeHtml(res.msg)}</div>`);
        if (res.headers) showPreview(res.headers, res.rows);
      } catch (err) {
        s.status = "error"; renderSteps();
        log.insertAdjacentHTML("beforeend", `<div class="mb-1 text-danger">&#10007; <strong>${escapeHtml(window.RLWorkflowDefs.META[s.type]?.label || s.type)}</strong>: ${escapeHtml(String(err))}</div>`);
        showToast(`Workflow berhenti di tahap '${s.type}': ${err}`, "danger");
        return;
      }
    }
    showToast("End-to-End Workflow selesai dijalankan!", "success");
  }

  function bindEvents() {
    const { $, invoke, showToast } = window.RL;
    const on = (id, fn) => $(id)?.addEventListener("click", (e) => { e.preventDefault(); fn(); });
    on("menuWfStudio", () => openStudio());
    on("menuWfTplCrawl", () => openStudio("crawl_clean_analyze"));
    on("menuWfTplMl", () => openStudio("etl_ml_pipeline"));
    on("btnWfTplCrawl", () => loadWorkflowObj(window.RLWorkflowDefs.TEMPLATES.crawl_clean_analyze()));
    on("btnWfTplMl", () => loadWorkflowObj(window.RLWorkflowDefs.TEMPLATES.etl_ml_pipeline()));
    $("wfName")?.addEventListener("input", () => { wf.name = $("wfName").value; });
    $("wfDesc")?.addEventListener("input", () => { wf.description = $("wfDesc").value; });
    on("btnWfAddStep", () => {
      const anchor = wf.steps.find((x) => x.id === selectedId) || wf.steps[wf.steps.length - 1];
      const s = window.RLWorkflowDefs.createStep($("wfAddType").value, {
        x: anchor ? anchor.x + 235 : 32, y: anchor ? anchor.y : 32,
      });
      wf.steps.push(s);
      if (anchor) wf.edges.push({ from: anchor.id, to: s.id });
      selectedId = s.id; renderSteps(); renderConfig();
    });
    on("btnWfAutoLayout", () => { window.RLWorkflowDefs.autoLayout(wf.steps, wf.edges); renderSteps(); });
    on("btnWfClearEdges", () => { wf.edges = []; renderSteps(); });
    on("btnWfRunAll", () => {
      wf.steps.forEach((s) => (s.status = "pending"));
      runSteps(window.RLWorkflowDefs.topoSort(wf.steps, wf.edges));
    });
    on("btnWfRunOne", () => { const s = wf.steps.find((x) => x.id === selectedId); if (s) runSteps([s]); });
    on("btnWfClearLog", () => { $("wfRunLog").innerHTML = "Log dibersihkan."; $("wfPreviewWrap").classList.add("d-none"); });
    on("btnWfViewData", () => window.RLMain.switchTab("explorer"));
    on("btnWfCheckEng", async () => {
      const st = await invoke("check_crawl_engines_cmd");
      const el = $("wfEngineStatus"); el.classList.remove("d-none");
      const b = (ok, lbl) => `<span class="badge ${ok ? "text-bg-success" : "text-bg-secondary"} me-1">${ok ? "&#10003;" : "&times;"} ${lbl}</span>`;
      el.innerHTML = `${b(st.native_curl, "Native Crawler (curl)")}${b(st.trafilatura, "Trafilatura (Python)")}${b(st.crawl4ai, "Crawl4AI (Python)")}` +
        (!st.trafilatura || !st.crawl4ai ? `<span class="text-muted ms-1">Opsional: <code>pip install trafilatura crawl4ai</code></span>` : "");
    });
    const doSave = async () => {
      const p = await invoke("save_workflow_dialog_cmd", { name: wf.name || "workflow", jsonContent: JSON.stringify(wf, null, 2) });
      if (p) showToast(`Workflow disimpan ke ${p}`, "success");
    };
    const doOpen = async () => {
      const res = await invoke("open_workflow_dialog_cmd");
      if (!res) return;
      loadWorkflowObj(JSON.parse(res[1])); openStudio(); showToast("Workflow dimuat!", "success");
    };
    on("btnWfSave", doSave); on("menuWfSave", doSave);
    on("btnWfOpen", doOpen); on("menuWfOpen", doOpen);
  }

  return { openStudio, bindEvents };
})();
