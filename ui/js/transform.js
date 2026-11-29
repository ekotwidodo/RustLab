// Transform & Clean tab: computed columns, fill/drop nulls, deduplicate, batch cast type, rename/drop columns.

window.RLTransform = (() => {
  const selectedCastCols = new Set();

  function updateCastBadge() {
    const el = window.RL.$("tfCastSelectedBadge");
    if (el) el.textContent = `${selectedCastCols.size} dipilih`;
  }

  function renderCastList(query = null) {
    const { $, state, escapeHtml } = window.RL;
    const box = $("tfCastColList");
    if (!box || !state.meta) return;
    const validNames = new Set(state.meta.columns.map((c) => c.name));
    for (const k of [...selectedCastCols]) if (!validNames.has(k)) selectedCastCols.delete(k);

    const q = (query !== null ? query : ($("tfCastSearch")?.value || "")).trim().toLowerCase();
    const matched = q ? state.meta.columns.filter((c) => c.name.toLowerCase().includes(q)) : state.meta.columns;
    box.innerHTML = matched.slice(0, 150).map((c) => `
      <label class="d-inline-flex align-items-center gap-1 px-2 py-1 rounded border bg-body small" style="cursor:pointer;user-select:none;">
        <input type="checkbox" class="form-check-input m-0 tf-cast-chk" value="${escapeHtml(c.name)}" ${selectedCastCols.has(c.name) ? "checked" : ""} />
        <span>${escapeHtml(c.name)}</span>
        <span class="dtype-badge dtype-${c.dtype}">${c.dtype}</span>
      </label>
    `).join("") + (matched.length > 150 ? `<div class="w-100 small text-muted mt-1">Menampilkan 150 dari ${matched.length} variabel — gunakan pencarian di atas.</div>` : "");

    box.querySelectorAll(".tf-cast-chk").forEach((chk) => {
      chk.addEventListener("change", () => {
        if (chk.checked) selectedCastCols.add(chk.value);
        else selectedCastCols.delete(chk.value);
        updateCastBadge();
      });
    });
    updateCastBadge();
  }

  async function run(btnId, req) {
    const { invoke, state, withBtn, withBusy, showToast } = window.RL;
    const exec = async () => {
      try {
        const [meta, result] = await invoke("apply_transform_cmd", { req });
        state.meta = meta;
        window.RLTable.renderSidebarMeta();
        window.RLMain.populateColumnSelects();
        window.RLCrosstab?.renderPalette?.($("ctVarSearch")?.value || "");
        window.RLCrosstab?.renderShelves?.();
        showToast(result.message, "success");
        await window.RLTable.loadPage();
      } catch (err) {
        showToast(String(err), "danger");
      }
    };
    if (btnId) await withBtn(btnId, "Memproses...", exec);
    else await withBusy("Mengubah tipe data...", exec);
  }

  async function castColumn(column, targetType, btnId = null) {
    if (!column) { window.RL.showToast("Pilih kolom terlebih dahulu.", "warning"); return; }
    await run(btnId, { action: "cast_column", column, columns: null, new_name: null, strategy: null, value: targetType, expression: null });
  }

  async function castColumns(columns, targetType, btnId = "btnCastCol") {
    if (!columns.length) { window.RL.showToast("Centang minimal 1 variabel yang ingin diubah tipe datanya.", "warning"); return; }
    await run(btnId, { action: "cast_column", column: null, columns, new_name: null, strategy: null, value: targetType, expression: null });
    selectedCastCols.clear();
    renderCastList();
  }

  function bindEvents() {
    const { $, state } = window.RL;
    $("tfFillStrategy").addEventListener("change", (e) => { $("tfFillCustom").disabled = e.target.value !== "custom"; });
    $("tfCastSearch").addEventListener("input", (e) => renderCastList(e.target.value));
    $("btnCastSelectAll").addEventListener("click", () => {
      if (!state.meta) return;
      const q = ($("tfCastSearch")?.value || "").trim().toLowerCase();
      state.meta.columns.filter((c) => !q || c.name.toLowerCase().includes(q)).forEach((c) => selectedCastCols.add(c.name));
      renderCastList();
    });
    $("btnCastClearAll").addEventListener("click", () => { selectedCastCols.clear(); renderCastList(); });
    $("btnAddComputedCol").addEventListener("click", () => run("btnAddComputedCol", { action: "add_column", column: null, columns: null, new_name: $("tfNewColName").value, strategy: null, value: null, expression: $("tfExpr").value }));
    $("btnFillNulls").addEventListener("click", () => run("btnFillNulls", { action: "fill_nulls", column: $("tfFillCol").value, columns: null, new_name: null, strategy: $("tfFillStrategy").value, value: $("tfFillCustom").value, expression: null }));
    $("btnDropNulls").addEventListener("click", () => run("btnDropNulls", { action: "drop_nulls", column: $("tfDropNullCol").value, columns: null, new_name: null, strategy: null, value: null, expression: null }));
    $("btnDropDups").addEventListener("click", () => run("btnDropDups", { action: "drop_duplicates", column: null, columns: null, new_name: null, strategy: null, value: null, expression: null }));
    $("btnCastCol").addEventListener("click", () => castColumns([...selectedCastCols], $("tfCastType").value, "btnCastCol"));
    $("btnRenameCol").addEventListener("click", () => run("btnRenameCol", { action: "rename_column", column: $("tfManageCol").value, columns: null, new_name: $("tfRenameVal").value, strategy: null, value: null, expression: null }));
    $("btnDropCol").addEventListener("click", () => run("btnDropCol", { action: "drop_column", column: $("tfManageCol").value, columns: null, new_name: null, strategy: null, value: null, expression: null }));
  }

  async function dropDuplicatesNow() {
    await run(null, { action: "drop_duplicates", column: null, columns: null, new_name: null, strategy: null, value: null, expression: null });
  }

  return { bindEvents, castColumn, renderCastList, dropDuplicatesNow };
})();
