// Renders Settings, About RustLab, and Offline Data Analyst AI Agent modals.

window.RLModalsExtra = (() => {
  const ic = (name, sz = 14) => window.RLIcons.get(name, sz);

  function mount() {
    const wrap = document.createElement("div");
    wrap.innerHTML = `
      <!-- Settings & Customization Modal -->
      <div class="modal fade" id="settingsModal" tabindex="-1" aria-hidden="true">
        <div class="modal-dialog modal-dialog-centered"><div class="modal-content">
          <div class="modal-header">
            <h5 class="modal-title fw-bold d-flex align-items-center gap-2">${ic("settings", 18)} Pengaturan &amp; Kustomisasi</h5>
            <button type="button" class="btn-close" data-bs-dismiss="modal"></button>
          </div>
          <div class="modal-body">
            <div class="row g-3">
              <div class="col-12">
                <label class="form-label small text-muted">Bahasa Antarmuka</label>
                <select id="setLang" class="form-select form-select-sm"><option value="en" selected>English (Default)</option><option value="id">Bahasa Indonesia</option></select>
              </div>
              <div class="col-6">
                <label class="form-label small text-muted">Tema Tampilan</label>
                <select id="setTheme" class="form-select form-select-sm"><option value="light">Light Modern</option><option value="ocean">Deep Teal (Ocean IDE)</option><option value="dark">Dark+ (VS Code)</option><option value="nord">Nord Dark</option><option value="monokai">Monokai Pro</option></select>
              </div>
              <div class="col-6">
                <label class="form-label small text-muted">Warna Aksen</label>
                <select id="setAccent" class="form-select form-select-sm">
                  <option value="#2563eb">Blue (Default)</option>
                  <option value="#c2410c">Rust</option>
                  <option value="#0d9488">Teal</option>
                  <option value="#475569">Graphite</option>
                  <option value="#15803d">Green</option>
                </select>
              </div>
              <div class="col-6">
                <label class="form-label small text-muted">Font Aplikasi &amp; Tabel</label>
                <select id="setFont" class="form-select form-select-sm">
                  <option value="segoe">Segoe UI / System</option>
                  <option value="calibri">Calibri / Helvetica</option>
                  <option value="arial">Arial / Liberation Sans</option>
                  <option value="verdana">Verdana / Geneva</option>
                  <option value="tahoma">Tahoma / DejaVu Sans</option>
                  <option value="trebuchet">Trebuchet MS</option>
                  <option value="consolas">Consolas / Monospace</option>
                  <option value="georgia">Georgia / Serif</option>
                </select>
              </div>
              <div class="col-6">
                <label class="form-label small text-muted">Ukuran Font</label>
                <select id="setFontSize" class="form-select form-select-sm">
                  <option value="13px">13 px (Kecil)</option>
                  <option value="14.5px" selected>14.5 px (Default)</option>
                  <option value="16px">16 px (Besar)</option>
                  <option value="18px">18 px (Sangat Besar)</option>
                </select>
              </div>
              <div class="col-6">
                <label class="form-label small text-muted">Kepadatan Tabel</label>
                <select id="setDensity" class="form-select form-select-sm">
                  <option value="comfortable">Nyaman (Default)</option>
                  <option value="compact">Rapat (Compact)</option>
                </select>
              </div>
              <div class="col-6">
                <label class="form-label small text-muted">Baris Default / Halaman</label>
                <select id="setPageSize" class="form-select form-select-sm">
                  <option value="25">25 rows</option><option value="50" selected>50 rows</option>
                  <option value="100">100 rows</option><option value="250">250 rows</option>
                </select>
              </div>
            </div>
          </div>
          <div class="modal-footer">
            <button id="btnResetSettings" type="button" class="btn btn-outline-danger btn-sm btn-icon me-auto">${ic("reset")} Reset Default</button>
            <button type="button" class="btn btn-primary btn-sm btn-icon" data-bs-dismiss="modal">${ic("save")} Selesai</button>
          </div>
        </div></div>
      </div>

      <!-- About RustLab Modal -->
      <div class="modal fade" id="aboutModal" tabindex="-1" aria-hidden="true">
        <div class="modal-dialog modal-dialog-centered"><div class="modal-content">
          <div class="modal-header">
            <h5 class="modal-title fw-semibold d-flex align-items-center gap-2">${ic("info", 18)} About RustLab</h5>
            <button type="button" class="btn-close" data-bs-dismiss="modal"></button>
          </div>
          <div class="modal-body text-center py-4">
            <h4 class="fw-bold mb-1">RustLab <span class="badge text-bg-secondary fs-6">v0.1.0</span></h4>
            <p class="text-muted small mb-3">Lightweight Offline Data Science IDE</p>
            <div class="text-start small border rounded-2 p-3 bg-body-tertiary mb-3">
              <div class="mb-1"><strong>Pembuat:</strong> Eko Teguh Widodo</div>
              <div class="mb-1"><strong>Engine:</strong> Rust + Tauri v2 (Native WebView)</div>
              <div class="mb-1"><strong>Mode:</strong> Offline (seluruh aset tersimpan lokal)</div>
              <div class="mb-1"><strong>Format Proyek:</strong> <code>.rlab</code></div>
              <div><strong>Platform:</strong> Windows, Linux, macOS</div>
            </div>
            <div class="text-muted" style="font-size:0.75rem;">&copy; 2026 RustLab</div>
          </div>
          <div class="modal-footer">
            <button type="button" class="btn btn-outline-secondary btn-sm btn-icon" data-bs-dismiss="modal">${ic("x")} Tutup</button>
          </div>
        </div></div>
      </div>
    `;
    document.getElementById("overlaysMount").appendChild(wrap);

    // Dock Local Data Assistant into Right Sidebar's Assistant Tab (Ctrl+L)
    const rightBody = document.getElementById("rightAssistantBody");
    if (rightBody) {
      rightBody.innerHTML = `
        <div class="p-2 border-bottom">
          <div id="agentQuickChips" class="d-flex flex-wrap gap-1"></div>
        </div>
        <div id="agentChatLog" class="flex-grow-1 overflow-auto p-3 small">
          <div class="text-muted small">Open a dataset and ask anything about your data (summary, correlation, outliers, duplicates, chart advice).</div>
        </div>
        <div class="p-2 border-top" style="background:var(--ide-tabbar-bg);">
          <div class="input-group input-group-sm">
            <input id="agentPromptInput" type="text" class="form-control" placeholder="Ask about active dataset..." />
            <button id="btnAgentSend" class="btn btn-primary btn-icon" type="button">${ic("send", 13)} Send</button>
          </div>
        </div>
      `;
    }
  }

  return { mount };
})();
