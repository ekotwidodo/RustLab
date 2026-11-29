// Data Table explorer, sidebar column schema, sorting, pagination, and Filter Builder.

window.RLTable = (() => {
  let filterTimer = null;

  function updateFilterSummaryBadge() {
    const { $, state, activeFiltersPayload } = window.RL;
    const count = activeFiltersPayload().length + (state.search.trim() ? 1 : 0);
    $("activeFilterSummary").innerHTML = count > 0 ? `<span class="badge text-bg-info">${count} filter(s)</span>` : "";
    $("btnClearFilters").classList.toggle("d-none", count === 0);
  }

  function renderSidebarMeta() {
    const { $, state, escapeHtml, fmtBytes } = window.RL;
    const m = state.meta;
    if (!m) return;
    $("datasetName").textContent = m.source_name;
    $("datasetName").title = m.source_path || m.source_name;
    const sz = m.file_size_bytes ? ` • ${fmtBytes(m.file_size_bytes)}` : "";
    $("datasetShape").textContent = `${m.row_count.toLocaleString()} rows × ${m.col_count} cols${sz}`;
    $("badgeFormat").textContent = m.file_format;
    $("badgeFormat").classList.remove("d-none");
    $("colCountBadge").textContent = m.col_count;
    $("btnUndo").classList.toggle("d-none", !m.can_undo);
    $("btnReset").classList.toggle("d-none", !m.is_modified);
    window.RLIdeChrome?.updateStatusBar?.();

    const trunc = $("truncatedAlert");
    if (m.is_truncated) {
      trunc.innerHTML = `<strong>Safe Mode:</strong> Hanya ${m.row_count.toLocaleString()} baris awal dimuat (${fmtBytes(m.file_size_bytes)}). Sebagian kategori di baris bawah mungkin belum terbaca. <button id="btnLoadAllNow" class="btn btn-warning btn-sm py-0 px-2 mt-1 w-100">Load Semua Baris</button>`;
      trunc.classList.remove("d-none");
      $("btnLoadAllNow").addEventListener("click", () => {
        $("loadLimitSelect").value = "0";
        $("loadLimitSelect").dispatchEvent(new Event("change"));
      });
    } else {
      trunc.classList.add("d-none");
    }

    if (m.source_path) {
      $("fileOptionsBox").classList.remove("d-none");
      $("chkHasHeader").checked = m.has_header;
      if (m.sheet_names?.length) {
        $("sheetSelectorWrap").classList.remove("d-none");
        $("sheetSelect").innerHTML = m.sheet_names.map((s) => `<option value="${escapeHtml(s)}" ${s === m.active_sheet ? "selected" : ""}>${escapeHtml(s)}</option>`).join("");
      } else {
        $("sheetSelectorWrap").classList.add("d-none");
      }
    } else {
      $("fileOptionsBox").classList.add("d-none");
    }

    $("sidebarColumns").innerHTML = m.columns.map((c) => `
      <div class="col-item d-flex align-items-center justify-content-between gap-1" draggable="true" data-col="${escapeHtml(c.name)}" title="Drag ke Cross-Tab / Grafik / GroupBy / Filter, atau klik untuk sort">
        <div class="text-truncate"><span class="fw-medium">${escapeHtml(c.name)}</span>${c.null_count ? `<span class="text-warning ms-1" style="font-size:0.74rem;">(${c.null_count})</span>` : ""}</div>
        <span class="dtype-badge dtype-${c.dtype} col-dtype-btn" data-col="${escapeHtml(c.name)}" data-dtype="${c.dtype}" title="Klik untuk ganti tipe data variabel" style="cursor:pointer;">${c.dtype}</span>
      </div>
    `).join("");

    document.querySelectorAll(".col-dtype-btn").forEach((badge) => {
      badge.addEventListener("pointerdown", (e) => e.stopPropagation());
      badge.addEventListener("click", (e) => {
        e.stopPropagation();
        const col = badge.dataset.col, cur = badge.dataset.dtype;
        const sel = document.createElement("select");
        sel.className = "form-select form-select-sm py-0 px-1";
        sel.style.cssText = "width:auto;font-size:0.74rem;height:22px;";
        sel.innerHTML = ["Text", "Integer", "Float", "Boolean", "Date"].map((t) => `<option value="${t}" ${t === cur ? "selected" : ""}>${t}</option>`).join("");
        sel.addEventListener("pointerdown", (ev) => ev.stopPropagation());
        sel.addEventListener("click", (ev) => ev.stopPropagation());
        sel.addEventListener("change", () => { if (sel.value !== cur) window.RLTransform.castColumn(col, sel.value); else renderSidebarMeta(); });
        sel.addEventListener("blur", () => renderSidebarMeta());
        badge.replaceWith(sel);
        sel.focus();
      });
    });

    document.querySelectorAll(".col-item").forEach((el) => {
      el.addEventListener("click", () => {
        if (window.RLDnd?.wasJustDragged()) return;
        const col = el.dataset.col;
        if (window.RLIdeEditor?.insertAtCursor?.(col)) return;
        if (state.activeTab === "explorer") toggleSort(col);
        else { navigator.clipboard?.writeText?.(col); window.RL.showToast(`Kolom '${col}' disalin (drag untuk meletakkan ke panel).`, "info"); }
      });
    });
  }

  async function loadPage() {
    const { invoke, state, activeFiltersPayload, withBusy, showToast } = window.RL;
    if (!state.meta) return;
    await withBusy(`Loading page ${state.page}...`, async () => {
      try {
        renderGrid(await invoke("query_table", {
          req: { search: state.search || null, filters: activeFiltersPayload(), filter_logic: state.filterLogic, sort_col: state.sortCol, sort_dir: state.sortDir, page: state.page, page_size: state.pageSize },
        }));
      } catch (err) { showToast(String(err), "danger"); }
    });
  }

  function renderGrid(res) {
    const { $, state, escapeHtml } = window.RL;
    $("tableHead").innerHTML = `<tr><th class="row-num-col">#</th>${res.headers.map((h, i) => {
      const arrow = state.sortCol === h ? (state.sortDir === "asc" ? " ▲" : " ▼") : "";
      return `<th data-col="${escapeHtml(h)}"><div class="d-flex align-items-center justify-content-between gap-2"><span>${escapeHtml(h)}${arrow}</span><span class="dtype-badge dtype-${res.dtypes[i]}">${res.dtypes[i]}</span></div></th>`;
    }).join("")}</tr>`;
    $("tableHead").querySelectorAll("th[data-col]").forEach((th) => th.addEventListener("click", () => toggleSort(th.dataset.col)));

    const isMap = state.viewMode === "map", fidIdx = res.headers.indexOf("feature_id");
    $("tableBody").innerHTML = res.rows.length
      ? res.rows.map((row, idx) => {
          const rnum = res.row_numbers[idx];
          const fidAttr = isMap && fidIdx >= 0 ? ` data-fid="${escapeHtml(row[fidIdx])}" style="cursor:pointer;" title="Klik baris untuk menuju poligon di Peta"` : "";
          return `<tr${fidAttr}><td class="row-num-col">${isMap ? `${window.RLIcons.get("map", 12)} ` : ""}${rnum.toLocaleString("en-US")}</td>${row.map((val, c) => {
            const isNum = res.dtypes[c] === "Integer" || res.dtypes[c] === "Float";
            const shown = val === "" ? "null" : (isNum ? window.RL.fmtThousands(val, res.headers[c]) : val);
            const cls = val === "" ? "null-cell" : (isNum ? "num-cell" : "");
            return `<td class="${cls}" data-rnum="${rnum}" data-col="${escapeHtml(res.headers[c])}" data-raw="${escapeHtml(val)}" title="${escapeHtml(val)} (Klik 2x untuk edit)">${escapeHtml(shown)}</td>`;
          }).join("")}</tr>`;
        }).join("")
      : `<tr><td colspan="${res.headers.length + 1}" class="text-center text-muted py-4">No matching rows found.</td></tr>`;

    if (isMap) {
      $("tableBody").querySelectorAll("tr[data-fid]").forEach((tr) => tr.addEventListener("click", () => window.RLSpatial.focusFeature(tr.dataset.fid)));
    }
    $("tableBody").querySelectorAll("td[data-col]").forEach((td) => {
      td.addEventListener("dblclick", (e) => {
        e.stopPropagation();
        if (td.querySelector("input")) return;
        const orig = td.dataset.raw || "", rnum = Number(td.dataset.rnum), col = td.dataset.col;
        const inp = document.createElement("input");
        inp.type = "text"; inp.value = orig; inp.className = "form-control form-control-sm py-0 px-1";
        td.textContent = ""; td.appendChild(inp); inp.focus(); inp.select();
        const commit = async (save) => {
          if (!save || inp.value === orig) { loadPage(); return; }
          try { state.meta = await window.RL.invoke("edit_cell_cmd", { rowNumber: rnum, colName: col, newValue: inp.value }); renderSidebarMeta(); loadPage(); }
          catch (err) { window.RL.showToast(String(err), "danger"); loadPage(); }
        };
        inp.addEventListener("keydown", (ev) => { if (ev.key === "Enter") commit(true); else if (ev.key === "Escape") commit(false); });
        inp.addEventListener("blur", () => commit(true));
      });
    });

    const totalPages = Math.max(1, Math.ceil(res.filtered_rows / res.page_size));
    const start = res.filtered_rows === 0 ? 0 : (res.page - 1) * res.page_size + 1;
    const end = Math.min(res.filtered_rows, res.page * res.page_size);
    $("paginationInfo").textContent = `Showing ${start.toLocaleString()}–${end.toLocaleString()} of ${res.filtered_rows.toLocaleString()} rows`;
    $("pageIndicator").textContent = `Page ${res.page} / ${totalPages}`;
    $("btnPrevPage").disabled = res.page <= 1;
    $("btnNextPage").disabled = res.page >= totalPages;
  }

  function toggleSort(col) {
    const { state } = window.RL;
    if (state.sortCol === col) { if (state.sortDir === "asc") state.sortDir = "desc"; else { state.sortCol = null; state.sortDir = "asc"; } }
    else { state.sortCol = col; state.sortDir = "asc"; }
    state.page = 1; loadPage();
  }

  function renderFilterRows() {
    const { $, state, escapeHtml } = window.RL;
    const colOpts = state.meta.columns.map((c) => `<option value="${escapeHtml(c.name)}">${escapeHtml(c.name)}</option>`).join("");
    $("filterRowsContainer").innerHTML = state.filters.map((f, idx) => {
      const noVal = f.operator === "is_null" || f.operator === "is_not_null";
      return `<div class="d-flex align-items-center gap-1 flex-wrap" data-idx="${idx}">
        <select class="form-select form-select-sm f-col" style="width:165px;">${colOpts}</select>
        <select class="form-select form-select-sm f-op" style="width:130px;">
          <option value="contains">contains</option><option value="not_contains">not contains</option><option value="eq">= equals</option><option value="neq">!= not equal</option>
          <option value="gt">&gt; greater</option><option value="gte">&gt;= greater/eq</option><option value="lt">&lt; less</option><option value="lte">&lt;= less/eq</option>
          <option value="between">between</option><option value="starts_with">starts with</option><option value="ends_with">ends with</option><option value="regex">regex</option>
          <option value="is_null">is null</option><option value="is_not_null">is not null</option>
        </select>
        ${!noVal ? `<input type="text" class="form-control form-control-sm f-val" style="width:155px;" placeholder="Value..." value="${escapeHtml(f.value)}" />` : ""}
        ${f.operator === "between" ? `<input type="text" class="form-control form-control-sm f-val2" style="width:115px;" placeholder="Max..." value="${escapeHtml(f.value2)}" />` : ""}
        <button class="btn btn-outline-danger btn-sm btn-icon-only f-del" title="Remove Filter">${window.RLIcons.get("x")}</button>
      </div>`;
    }).join("");

    $("filterRowsContainer").querySelectorAll("[data-idx]").forEach((row) => {
      const idx = Number(row.dataset.idx), f = state.filters[idx];
      row.querySelector(".f-col").value = f.column;
      row.querySelector(".f-op").value = f.operator;
      row.querySelector(".f-col").addEventListener("change", (e) => { f.column = e.target.value; onFilterChanged(); });
      row.querySelector(".f-op").addEventListener("change", (e) => { f.operator = e.target.value; renderFilterRows(); onFilterChanged(); });
      row.querySelector(".f-val")?.addEventListener("input", (e) => { f.value = e.target.value; debouncedFilter(); });
      row.querySelector(".f-val2")?.addEventListener("input", (e) => { f.value2 = e.target.value; debouncedFilter(); });
      row.querySelector(".f-del").addEventListener("click", () => { state.filters.splice(idx, 1); renderFilterRows(); onFilterChanged(); });
    });
  }

  function debouncedFilter() { clearTimeout(filterTimer); filterTimer = setTimeout(onFilterChanged, 200); }
  function onFilterChanged() { window.RL.state.page = 1; updateFilterSummaryBadge(); loadPage(); }
  function addFilter() {
    if (!window.RL.state.meta) return;
    window.RL.state.filters.push({ id: Date.now(), column: window.RL.state.meta.columns[0]?.name || "", operator: "contains", value: "", value2: "" });
    renderFilterRows();
  }

  return { renderSidebarMeta, loadPage, toggleSort, renderFilterRows, addFilter, onFilterChanged, debouncedFilter, updateFilterSummaryBadge };
})();
