// File Converter & Size Optimizer modal controller (Excel/CSV/JSON/PDF/Images/Gzip).

window.RLConverter = (() => {
  function updateVisibility() {
    const { $ } = window.RL;
    const fmt = $("convTargetFormat").value;
    $("convMaxWidthWrap").classList.toggle("d-none", !["jpg", "png", "webp"].includes(fmt));
  }

  function bindEvents() {
    const { $, invoke, fmtBytes, escapeHtml, showToast } = window.RL;
    $("convTargetFormat").addEventListener("change", updateVisibility);

    $("btnConvPick").addEventListener("click", async () => {
      try {
        const info = await invoke("pick_convert_input_dialog");
        if (!info) return;
        $("convInputPath").value = info.path;
        $("convInputInfo").textContent = `${info.name} • ${fmtBytes(info.size_bytes)} (${info.ext.toUpperCase() || "FILE"})`;
        $("btnRunConvert").disabled = false;
        $("convResultBox").classList.add("d-none");

        const ext = info.ext;
        if (ext === "pdf") $("convTargetFormat").value = "pdf_opt";
        else if (["xlsx", "xls", "xlsb", "ods"].includes(ext)) $("convTargetFormat").value = "csv";
        else if (["csv", "tsv"].includes(ext)) $("convTargetFormat").value = "csv.gz";
        else if (["json", "jsonl", "ndjson"].includes(ext)) $("convTargetFormat").value = "json.gz";
        else if (["ttl", "nt", "rdf", "owl", "dot"].includes(ext)) $("convTargetFormat").value = "csv";
        else if (["png", "jpg", "jpeg", "bmp", "gif", "webp"].includes(ext)) $("convTargetFormat").value = "webp";
        else if (ext === "gz") $("convTargetFormat").value = "ungz";
        else $("convTargetFormat").value = "gz";
        updateVisibility();
      } catch (err) {
        showToast(String(err), "danger");
      }
    });

    $("btnRunConvert").addEventListener("click", async () => {
      const inputPath = $("convInputPath").value;
      if (!inputPath) return;
      const mwRaw = $("convMaxWidth").value.trim();
      await window.RL.withBtn("btnRunConvert", "Mengonversi...", async () => {
        try {
          const res = await invoke("convert_file_dialog_cmd", {
            inputPath, targetFormat: $("convTargetFormat").value,
            quality: $("convQuality").value, maxWidth: mwRaw ? Number(mwRaw) : null,
          });
          if (res) {
            const box = $("convResultBox");
            const sign = res.savings_pct >= 0 ? "-" : "+", pct = Math.abs(res.savings_pct).toFixed(1);
            box.className = `alert ${res.savings_pct >= 0 ? "alert-success" : "alert-info"} mb-0 small`;
            box.innerHTML = `<div class="fw-bold mb-1">Conversion Complete (${res.elapsed_ms} ms)</div>
              <div><strong>Size:</strong> ${fmtBytes(res.input_bytes)} &rarr; <strong>${fmtBytes(res.output_bytes)}</strong> (${sign}${pct}%)</div>
              <div><strong>Algorithm:</strong> ${escapeHtml(res.algorithm)}</div>
              <div><strong>Details:</strong> ${escapeHtml(res.details)}</div>
              <div class="text-truncate mt-1"><strong>Saved:</strong> ${escapeHtml(res.output_path)}</div>`;
            box.classList.remove("d-none");
            showToast(`Converted (${sign}${pct}% size)`, "success");
          }
        } catch (err) {
          showToast(String(err), "danger");
        }
      });
    });
  }

  return { bindEvents };
})();
