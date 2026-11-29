// Coordinates Knowledge Graph & GeoJSON Vector Map tabs, inspectors, and toolbar controls.

window.RLSpatial = (() => {
  function setupGraph(graph) {
    const { $, escapeHtml } = window.RL;
    $("graphSearch").value = "";
    $("graphInspector").classList.add("d-none");
    $("graphPredFilter").innerHTML = `<option value="">All Predicates (${graph.predicates.length})</option>` +
      graph.predicates.map((p) => `<option value="${escapeHtml(p)}">${escapeHtml(p)}</option>`).join("");
    $("graphStatsBadge").textContent = `${graph.total_nodes} nodes • ${graph.total_triples.toLocaleString()} triples`;

    requestAnimationFrame(() => window.RLGraph.init(graph, (node, edges) => {
      const outE = edges.filter((e) => e.src.id === node.id), inE = edges.filter((e) => e.tgt.id === node.id);
      $("graphInspector").classList.remove("d-none");
      $("graphInspectorBody").innerHTML = `<div class="fw-bold mb-1 text-break">${escapeHtml(node.label)}</div>
        <div class="mb-2"><span class="badge text-bg-secondary">${escapeHtml(node.kind)}</span> <span class="text-muted ms-1">deg: ${node.degree}</span></div>
        <div class="fw-semibold text-muted tiny-label text-uppercase mb-1">Outgoing (${outE.length})</div>
        <div class="mb-2">${outE.length ? outE.map((e) => `<div class="mb-1 text-break"><span class="text-primary">${escapeHtml(e.predicate)}</span> &rarr; ${escapeHtml(e.tgt.label)}</div>`).join("") : '<span class="text-muted">None</span>'}</div>
        <div class="fw-semibold text-muted tiny-label text-uppercase mb-1">Incoming (${inE.length})</div>
        <div>${inE.length ? inE.map((e) => `<div class="mb-1 text-break">${escapeHtml(e.src.label)} &rarr; <span class="text-primary">${escapeHtml(e.predicate)}</span></div>`).join("") : '<span class="text-muted">None</span>'}</div>`;
    }));
  }

  let mapJoinFile = null;

  function setupMap(mapPayload) {
    const { $, escapeHtml, fmtThousands } = window.RL;
    $("mapInspector").classList.add("d-none");
    $("mapColorBy").innerHTML = `<option value="">Satu Warna</option>` +
      mapPayload.property_keys.map((k) => `<option value="${escapeHtml(k)}">${escapeHtml(k)}</option>`).join("");
    $("mapJoinLeftKey").innerHTML = `<option value="">-- Kunci Peta --</option>` +
      mapPayload.property_keys.map((k) => `<option value="${escapeHtml(k)}">${escapeHtml(k)}</option>`).join("");
    if (mapPayload.property_keys.includes("region")) $("mapColorBy").value = "region";
    else if (mapPayload.property_keys[0]) $("mapColorBy").value = mapPayload.property_keys[0];
    $("mapStatsBadge").textContent = `${mapPayload.total_features.toLocaleString("en-US")} fitur` + (mapPayload.is_sampled ? " (maks 5000)" : "");

    requestAnimationFrame(() => window.RLMap.init(mapPayload, (feat) => {
      if (!feat) { $("mapInspector").classList.add("d-none"); return; }
      $("mapInspector").classList.remove("d-none");
      const title = feat.properties.name || feat.properties.NAMOBJ || feat.properties.WADMKK || feat.properties.WADMPR || `Fitur #${feat.id}`;
      const rows = Object.entries(feat.properties)
        .map(([k, v]) => `<tr><th class="text-muted pe-2 text-nowrap">${escapeHtml(k)}</th><td class="text-break">${escapeHtml(fmtThousands(v, k))}</td></tr>`)
        .join("");
      $("mapInspectorBody").innerHTML = `
        <div class="fw-semibold mb-1 text-break">${escapeHtml(title)}</div>
        <div class="d-flex align-items-center justify-content-between mb-2">
          <div><span class="badge text-bg-primary">${escapeHtml(feat.geom_type)}</span> <span class="text-muted ms-1">#${feat.id}</span></div>
          <button id="btnZoomSelectedFeat" type="button" class="btn btn-outline-primary btn-sm py-0 px-2 btn-icon">${window.RLIcons.get("zoomIn", 12)} Zoom</button>
        </div>
        <table class="table table-sm table-striped table-borderless mb-0">${rows || '<tr><td class="text-muted">Tidak ada atribut</td></tr>'}</table>`;
      $("btnZoomSelectedFeat")?.addEventListener("click", () => window.RLMap.focusFeature(feat.id));
    }));
  }

  function focusFeature(featureId) {
    if (!window.RL.state.map) return;
    window.RLMain.switchTab("map");
    setTimeout(() => window.RLMap.focusFeature(featureId), 80);
  }

  function bindEvents() {
    const { $ } = window.RL;
    $("graphSearch").addEventListener("input", (e) => window.RLGraph.setSearch(e.target.value));
    $("graphPredFilter").addEventListener("change", (e) => window.RLGraph.setFilter(e.target.value));
    $("btnGraphReset").addEventListener("click", window.RLGraph.resetView);
    $("btnCloseInspector").addEventListener("click", () => $("graphInspector").classList.add("d-none"));
    $("btnGraphPng").addEventListener("click", () => { const a = document.createElement("a"); a.href = $("graphCanvas").toDataURL("image/png"); a.download = "rustlab-graph.png"; a.click(); });

    $("mapBasemap").addEventListener("change", (e) => window.RLMap.setBasemap(e.target.value));
    $("mapColorBy").addEventListener("change", (e) => window.RLMap.setColorBy(e.target.value));
    $("btnMapReset").addEventListener("click", window.RLMap.resetView);
    $("btnCloseMapInspector").addEventListener("click", () => $("mapInspector").classList.add("d-none"));
    $("btnMapJoinToggle").addEventListener("click", () => $("mapJoinBar").classList.toggle("d-none"));
    $("btnMapPickTable").addEventListener("click", async () => {
      try {
        const meta = await window.RL.invoke("pick_second_dataset_dialog");
        if (!meta) return;
        mapJoinFile = meta;
        $("mapJoinFileLbl").textContent = `${meta.name} (${meta.row_count} baris)`;
        $("mapJoinRightKey").innerHTML = `<option value="">-- Kolom Tabel --</option>` + meta.headers.map((h) => `<option value="${window.RL.escapeHtml(h)}">${window.RL.escapeHtml(h)}</option>`).join("");
        $("btnMapJoinRun").disabled = false;
      } catch (err) { window.RL.showToast(String(err), "danger"); }
    });
    $("btnMapJoinRun").addEventListener("click", async () => {
      const { invoke, state, withBtn, showToast } = window.RL;
      const lk = $("mapJoinLeftKey").value, rk = $("mapJoinRightKey").value;
      if (!mapJoinFile || !lk || !rk || !state.map) { showToast("Pilih file tabel serta kunci peta dan kunci tabel.", "warning"); return; }
      await withBtn("btnMapJoinRun", "Menggabungkan...", async () => {
        try {
          const [meta, nextMap, msg] = await invoke("join_table_to_map_cmd", { rightPath: mapJoinFile.path, leftKey: lk, rightKey: rk, mapPayload: state.map });
          state.meta = meta; state.map = nextMap;
          window.RLTable.renderSidebarMeta(); window.RLMain.populateColumnSelects();
          setupMap(nextMap); $("mapJoinBar").classList.add("d-none");
          showToast(msg, "success");
        } catch (err) { showToast(String(err), "danger"); }
      });
    });
  }

  return { setupGraph, setupMap, focusFeature, bindEvents };
})();
