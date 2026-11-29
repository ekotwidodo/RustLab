// Offline Markdown renderer, Code/Text viewer with search, and Image zoom viewer.

window.RLDocs = (() => {
  const esc = (s) => window.RL.escapeHtml(s);

  function inlineMd(text) {
    return esc(text)
      .replace(/`([^`]+)`/g, "<code>$1</code>")
      .replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>")
      .replace(/\*([^*]+)\*/g, "<em>$1</em>")
      .replace(/\[([^\]]+)\]\(([^)]+)\)/g, '<a href="$2" target="_blank" rel="noopener">$1</a>');
  }

  function renderMarkdown(md) {
    const lines = String(md || "").replace(/\r\n/g, "\n").split("\n");
    let html = "", inCode = false, codeBuf = [], inList = false, inTable = false, tableRows = [];
    const flushList = () => { if (inList) { html += "</ul>"; inList = false; } };
    const flushTable = () => {
      if (!inTable || !tableRows.length) return;
      html += '<div class="table-responsive my-3"><table class="table table-sm table-bordered">';
      tableRows.forEach((row, idx) => {
        if (idx === 1 && row.every((c) => /^:?-+:?$/.test(c.trim()))) return;
        const tag = idx === 0 ? "th" : "td";
        html += `<tr>${row.map((c) => `<${tag}>${inlineMd(c.trim())}</${tag}>`).join("")}</tr>`;
      });
      html += "</table></div>";
      inTable = false; tableRows = [];
    };

    for (const line of lines) {
      if (line.trim().startsWith("```")) {
        flushList(); flushTable();
        if (inCode) { html += `<pre class="md-code-block"><code>${esc(codeBuf.join("\n"))}</code></pre>`; codeBuf = []; inCode = false; }
        else { inCode = true; }
        continue;
      }
      if (inCode) { codeBuf.push(line); continue; }
      const t = line.trim();
      if (t.startsWith("|") && t.endsWith("|")) { flushList(); inTable = true; tableRows.push(t.slice(1, -1).split("|")); continue; }
      flushTable();
      if (!t) { flushList(); continue; }
      const hm = t.match(/^(#{1,6})\s+(.*)$/);
      if (hm) { flushList(); html += `<h${hm[1].length} class="mt-3 mb-2 fw-bold">${inlineMd(hm[2])}</h${hm[1].length}>`; continue; }
      if (/^---+$/.test(t) || /^\*\*\*+$/.test(t)) { flushList(); html += "<hr/>"; continue; }
      if (t.startsWith("> ")) { flushList(); html += `<blockquote class="md-blockquote">${inlineMd(t.slice(2))}</blockquote>`; continue; }
      if (/^[-*+]\s+/.test(t)) { if (!inList) { html += "<ul>"; inList = true; } html += `<li>${inlineMd(t.replace(/^[-*+]\s+/, ""))}</li>`; continue; }
      flushList();
      html += `<p class="mb-2">${inlineMd(t)}</p>`;
    }
    flushList(); flushTable();
    return html;
  }

  function renderCodeLines(content, query) {
    const q = (query || "").trim().toLowerCase();
    const lines = String(content || "").replace(/\r\n/g, "\n").split("\n");
    const shown = lines.slice(0, 6000);
    window.RL.$("docTextView").innerHTML =
      shown.map((line, i) => `<div class="code-line ${q && line.toLowerCase().includes(q) ? "match-highlight" : ""}"><span class="code-line-num">${i + 1}</span><span>${esc(line)}</span></div>`).join("") +
      (lines.length > 6000 ? `<div class="text-muted mt-2">... (${(lines.length - 6000).toLocaleString()} more lines omitted)</div>` : "");
  }

  function renderSidebarDocMeta(doc, fmt) {
    const { $, fmtBytes } = window.RL;
    $("datasetName").textContent = doc.source_name;
    $("datasetShape").textContent = `${doc.line_count.toLocaleString()} lines • ${fmtBytes(doc.file_size_bytes)}`;
    $("badgeFormat").textContent = fmt;
    $("badgeFormat").classList.remove("d-none");
    $("colCountBadge").textContent = "DOC";
    if (fmt === "MARKDOWN") {
      const hs = doc.content.split("\n").filter((l) => /^#{1,4}\s+/.test(l.trim())).map((l) => l.trim().replace(/^#+\s+/, ""));
      $("sidebarColumns").innerHTML = hs.length
        ? `<div class="tiny-label text-muted px-2 mb-1">Outline</div>` + hs.map((h) => `<div class="col-item text-truncate">${esc(h)}</div>`).join("")
        : `<div class="small text-muted p-2">Markdown • ${doc.word_count.toLocaleString()} words</div>`;
    } else {
      $("sidebarColumns").innerHTML = `<div class="small text-muted p-2">Lines: <strong>${doc.line_count.toLocaleString()}</strong><br/>Words: <strong>${doc.word_count.toLocaleString()}</strong><br/>Chars: <strong>${doc.char_count.toLocaleString()}</strong></div>`;
    }
  }

  function showDocMode(resp) {
    const { $, state, fmtBytes } = window.RL;
    ["docMarkdownView", "docTextView", "docImageView", "mdToggleGroup", "imgZoomGroup", "docSearchInput", "btnCopyDoc"]
      .forEach((id) => $(id).classList.add("d-none"));

    if (resp.view_mode === "markdown" && resp.text_doc) {
      renderSidebarDocMeta(resp.text_doc, "MARKDOWN");
      $("docModeBadge").textContent = "MARKDOWN";
      $("docMetaStats").textContent = `${resp.text_doc.line_count.toLocaleString()} lines • ${resp.text_doc.word_count.toLocaleString()} words • ${fmtBytes(resp.text_doc.file_size_bytes)}`;
      $("mdToggleGroup").classList.remove("d-none");
      $("btnCopyDoc").classList.remove("d-none");
      $("docMarkdownView").innerHTML = renderMarkdown(resp.text_doc.content);
      renderCodeLines(resp.text_doc.content, "");
      $("docMarkdownView").classList.remove("d-none");
    } else if (resp.view_mode === "text" && resp.text_doc) {
      renderSidebarDocMeta(resp.text_doc, resp.text_doc.file_format);
      $("docModeBadge").textContent = resp.text_doc.file_format || "TEXT";
      $("docMetaStats").textContent = `${resp.text_doc.line_count.toLocaleString()} lines • ${fmtBytes(resp.text_doc.file_size_bytes)}` + (resp.text_doc.is_truncated ? " (2 MB cap)" : "");
      $("docSearchInput").value = "";
      $("docSearchInput").classList.remove("d-none");
      $("btnCopyDoc").classList.remove("d-none");
      renderCodeLines(resp.text_doc.content, "");
      $("docTextView").classList.remove("d-none");
    } else if (resp.view_mode === "image" && resp.image_doc) {
      const img = resp.image_doc;
      $("datasetName").textContent = img.source_name;
      $("datasetShape").textContent = `Image • ${fmtBytes(img.file_size_bytes)}`;
      $("badgeFormat").textContent = img.file_format;
      $("badgeFormat").classList.remove("d-none");
      $("colCountBadge").textContent = "IMG";
      $("sidebarColumns").innerHTML = `<div class="small text-muted p-2">Format: <strong>${esc(img.file_format)}</strong><br/>Size: <strong>${fmtBytes(img.file_size_bytes)}</strong></div>`;
      $("docModeBadge").textContent = `IMAGE (${img.file_format})`;
      $("docMetaStats").textContent = fmtBytes(img.file_size_bytes);
      $("imgZoomGroup").classList.remove("d-none");
      state.imgZoom = 1;
      $("docImageEl").src = img.data_url;
      $("docImageEl").style.transform = "scale(1)";
      $("btnImgZoomReset").textContent = "100%";
      $("docImageView").classList.remove("d-none");
    }
  }

  return { showDocMode, renderCodeLines };
})();
