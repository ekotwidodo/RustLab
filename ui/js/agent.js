// Offline Data Analyst AI Agent UI controller (strictly scoped to active dataset).

window.RLAgent = (() => {
  const QUICK_PROMPTS = [
    "Ringkasan & insight utama data ini",
    "Cek korelasi terkuat",
    "Deteksi outlier (IQR)",
    "Audit kualitas data (null & duplikat)",
    "Rekomendasi grafik & Cross-Tab",
  ];

  function appendMsg(role, title, bodyMd, isBlocked = false) {
    const { $, escapeHtml } = window.RL;
    const log = $("agentChatLog");
    const div = document.createElement("div");
    div.className = `mb-2 p-2 rounded-3 small ${role === "user" ? "bg-primary text-white ms-5" : isBlocked ? "bg-warning-subtle border border-warning me-4" : "bg-body border me-4"}`;
    if (role === "user") {
      div.innerHTML = `<div class="fw-semibold" style="font-size:0.72rem;opacity:0.85;">Anda</div><div>${escapeHtml(bodyMd)}</div>`;
    } else {
      const rendered = escapeHtml(bodyMd)
        .replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>")
        .replace(/`([^`]+)`/g, "<code>$1</code>")
        .replace(/\n/g, "<br/>");
      div.innerHTML = `<div class="fw-bold mb-1 ${isBlocked ? "text-warning-emphasis" : "text-primary"}">${escapeHtml(title)}</div><div>${rendered}</div>`;
    }
    log.appendChild(div);
    log.scrollTop = log.scrollHeight;
  }

  function appendLoadingBubble() {
    const log = window.RL.$("agentChatLog");
    const div = document.createElement("div");
    div.className = "mb-2 p-2 rounded-3 small bg-body border me-4 d-flex align-items-center gap-2 text-muted";
    div.innerHTML = `<span class="spinner-border spinner-border-sm text-primary" role="status" style="width:0.9rem;height:0.9rem;"></span><span>Data Assistant sedang menganalisis dataset...</span>`;
    log.appendChild(div);
    log.scrollTop = log.scrollHeight;
    return div;
  }

  async function sendPrompt(text) {
    const { $, invoke, state, activeFiltersPayload, withBusy } = window.RL;
    const prompt = (text ?? $("agentPromptInput").value).trim();
    if (!prompt) return;
    $("agentPromptInput").value = "";
    appendMsg("user", "Anda", prompt);

    if (!state.meta) {
      appendMsg("agent", "Belum Ada Dataset Terbuka", "Silakan buka file data (CSV, Excel, JSON, TTL, Log) atau Template Project terlebih dahulu agar saya dapat menganalisis konteks datanya.", true);
      return;
    }

    const btn = $("btnAgentSend"), inp = $("agentPromptInput");
    btn.disabled = true; inp.disabled = true;
    const loader = appendLoadingBubble();
    await withBusy("Agent menganalisis data...", async () => {
      try {
        const res = await invoke("ask_data_agent", {
          prompt,
          search: state.search || null,
          filters: activeFiltersPayload(),
          filterLogic: state.filterLogic,
        });
        loader.remove();
        appendMsg("agent", res.title, res.answer, !res.allowed);
      } catch (err) {
        loader.remove();
        appendMsg("agent", "Error", String(err), true);
      } finally {
        btn.disabled = false; inp.disabled = false; inp.focus();
      }
    });
  }

  function bindEvents() {
    const { $, escapeHtml } = window.RL;
    $("agentQuickChips").innerHTML = QUICK_PROMPTS.map(
      (q) => `<button type="button" class="btn btn-outline-secondary btn-sm py-0 px-2 agent-chip" data-q="${escapeHtml(q)}" style="font-size:0.75rem;">${escapeHtml(q)}</button>`
    ).join("");
    document.querySelectorAll(".agent-chip").forEach((b) => b.addEventListener("click", () => sendPrompt(b.dataset.q)));
    $("btnAgentSend").addEventListener("click", () => sendPrompt());
    $("agentPromptInput").addEventListener("keydown", (e) => { if (e.key === "Enter") sendPrompt(); });
  }

  return { bindEvents };
})();
