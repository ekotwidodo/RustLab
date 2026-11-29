// Multi-Dataset Merge / Join (Inner, Left, Outer) and Append (Union) UI controller.

window.RLMerge = (() => {
  let secondFile = null;

  async function pickSecond() {
    const { $, invoke, escapeHtml, showToast } = window.RL;
    try {
      const meta = await invoke("pick_second_dataset_dialog");
      if (!meta) return;
      secondFile = meta;
      $("mgFilePath").value = `${meta.name} (${meta.row_count.toLocaleString("en-US")} baris × ${meta.headers.length} kolom)`;
      $("mgRightKey").innerHTML = `<option value="">-- Pilih Kolom Kunci --</option>` +
        meta.headers.map((h) => `<option value="${escapeHtml(h)}">${escapeHtml(h)}</option>`).join("");
      $("btnRunMerge").disabled = false;
    } catch (err) { showToast(String(err), "danger"); }
  }

  async function runMerge() {
    const { $, invoke, state, withBtn, showToast } = window.RL;
    if (!secondFile) { showToast("Pilih file dataset kedua terlebih dahulu.", "warning"); return; }
    const mode = $("mgMode").value;
    const left_key = mode === "append" ? null : $("mgLeftKey").value;
    const right_key = mode === "append" ? null : $("mgRightKey").value;
    if (mode !== "append" && (!left_key || !right_key)) {
      showToast("Pilih kolom kunci (Left Key dan Right Key) untuk Join.", "warning");
      return;
    }
    await withBtn("btnRunMerge", "Menggabungkan...", async () => {
      try {
        const [meta, result] = await invoke("merge_dataset_cmd", {
          req: { mode, right_path: secondFile.path, left_key, right_key },
        });
        state.meta = meta;
        window.RLTable.renderSidebarMeta();
        window.RLMain.populateColumnSelects();
        window.RLCrosstab?.renderPalette?.($("ctVarSearch")?.value || "");
        showToast(result.message, "success");
        await window.RLTable.loadPage();
      } catch (err) { showToast(String(err), "danger"); }
    });
  }

  function bindEvents() {
    const { $ } = window.RL;
    $("btnMgPickFile").addEventListener("click", pickSecond);
    $("btnRunMerge").addEventListener("click", runMerge);
    $("mgMode").addEventListener("change", (e) => {
      const isApp = e.target.value === "append";
      $("mgLeftKey").disabled = isApp;
      $("mgRightKey").disabled = isApp;
    });
  }

  return { bindEvents };
})();
