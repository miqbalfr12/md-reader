(() => {
  const postIpc = (payload) => {
    if (window.ipc && window.ipc.postMessage) {
      window.ipc.postMessage(JSON.stringify(payload));
    }
  };

  const MD_ICON_SVG =
    '<svg viewBox="24 22 167 84" xmlns="http://www.w3.org/2000/svg" aria-hidden="true"><path fill="currentColor" d="M30 98V30h20l20 25 20-25h20v68H90V59L70 84 50 59v39H30zm125 0-30-33h20V30h20v35h20l-30 33z"/></svg>';

  const PDF_ICON_SVG =
    '<svg fill="#D40F13" viewBox="-2.4 -2.4 28.8 28.8" xmlns="http://www.w3.org/2000/svg" aria-hidden="true"><g><path d="M11,20H7v-8h4c1.6,0,3,1.5,3,3.2v1.6C14,18.5,12.6,20,11,20z M9,18h2c0.5,0,1-0.6,1-1.2v-1.6c0-0.6-0.5-1.2-1-1.2H9V18z M2,20H0v-8h3c1.7,0,3,1.3,3,3s-1.3,3-3,3H2V20z M2,16h1c0.6,0,1-0.4,1-1s-0.4-1-1-1H2V16z"></path><rect x="15" y="12" width="6" height="2"></rect><rect x="15" y="12" width="2" height="8"></rect><rect x="15" y="16" width="5" height="2"></rect><polygon points="24,24 4,24 4,22 22,22 22,6.4 17.6,2 6,2 6,9 4,9 4,0 18.4,0 24,5.6"></polygon><polygon points="23,8 16,8 16,2 18,2 18,6 23,6"></polygon></g></svg>';

  const IMAGE_ICON_SVG =
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="3" width="18" height="18" rx="2" ry="2"/><circle cx="8.5" cy="8.5" r="1.5"/><polyline points="21 15 16 10 5 21"/></svg>';

  const AUDIO_ICON_SVG =
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>';

  const VIDEO_ICON_SVG =
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="2" y="4" width="20" height="16" rx="2" ry="2"/><polygon points="10 9 16 12 10 15 10 9"/></svg>';

  function isPdfPath(pathOrName) {
    return /\.pdf$/i.test((pathOrName || "").trim());
  }

  function getMediaKindFromPath(pathOrName) {
    const clean = (pathOrName || "").trim();
    if (/\.(png|jpe?g|gif|webp|svg|bmp|ico)$/i.test(clean)) return "image";
    if (/\.(mp3|wav|ogg|m4a|aac|flac|opus)$/i.test(clean)) return "audio";
    if (/\.(mp4|webm|mkv|mov)$/i.test(clean)) return "video";
    return null;
  }

  function createFileTypeIcon(pathOrName) {
    const span = document.createElement("span");
    span.setAttribute("aria-hidden", "true");
    if (isPdfPath(pathOrName)) {
      span.className = "file-type-icon is-pdf";
      span.innerHTML = PDF_ICON_SVG;
      return span;
    }
    const mediaKind = getMediaKindFromPath(pathOrName);
    if (mediaKind === "image") {
      span.className = "file-type-icon is-image";
      span.innerHTML = IMAGE_ICON_SVG;
    } else if (mediaKind === "audio") {
      span.className = "file-type-icon is-audio";
      span.innerHTML = AUDIO_ICON_SVG;
    } else if (mediaKind === "video") {
      span.className = "file-type-icon is-video";
      span.innerHTML = VIDEO_ICON_SVG;
    } else {
      span.className = "file-type-icon is-md";
      span.innerHTML = MD_ICON_SVG;
    }
    return span;
  }

  const state = {
    theme: "system",
    resolvedTheme: "light",
    typography: { font_family: "sans", font_size: 16, reading_width: "medium" },
    tocVisible: true,
    sidebarWidth: 245,
    mediaPanelWidth: 380,
    mediaOpen: false,
    mediaKind: "",
    mediaPath: "",
    mediaZoomMode: "fit",
    mediaZoom: 1,
    printPresets: {
      paper_size: "a4",
      orientation: "portrait",
      margin_preset: "normal",
      scale: "pct100",
      show_header_footer: true,
      match_screen_theme: false,
    },
    recentFiles: [],
    recentFolders: [],
    currentFilePath: "",
    currentFileStem: "",
    resolvedDocTitle: "MD Reader",
    sidebarTab: "outline",
    folderTree: null,
    folderExpanded: new Set(),
    mode: "read",
    hasDoc: false,
    docKind: "none",
    pdfReadingEnabled: true,
    mediaViewingEnabled: true,
    isDirty: false,
    lastSavedRaw: "",
    findMatches: [],
    findIndex: -1,
    tocObserver: null,
    autoCheckUpdates: true,
    skippedVersion: null,
    latestUpdateResult: null,
    integrationStatus: null,
    integrationBusy: false,
    syncIntCheckboxesOnStatus: false,
  };

  const els = {
    docTypeIcon: document.getElementById("docTypeIcon"),
    docTitleLabel: document.getElementById("docTitleLabel"),
    dirtyDot: document.getElementById("dirtyDot"),
    livePill: document.getElementById("livePill"),
    btnCloseDoc: document.getElementById("btnCloseDoc"),
    modeSegmented: document.getElementById("modeSegmented"),
    btnToc: document.getElementById("btnToc"),
    btnOpen: document.getElementById("btnOpen"),
    btnOpenFolder: document.getElementById("btnOpenFolder"),
    btnRecent: document.getElementById("btnRecent"),
    recentPopover: document.getElementById("recentPopover"),
    recentPopoverList: document.getElementById("recentPopoverList"),
    btnClearRecent: document.getElementById("btnClearRecent"),
    btnSave: document.getElementById("btnSave"),
    btnFind: document.getElementById("btnFind"),
    btnAppearance: document.getElementById("btnAppearance"),
    appearancePopover: document.getElementById("appearancePopover"),
    btnUpdateBadge: document.getElementById("btnUpdateBadge"),
    updateBadgeText: document.getElementById("updateBadgeText"),
    btnExportPdf: document.getElementById("btnExportPdf"),
    fontSizeValue: document.getElementById("fontSizeValue"),
    btnFontMinus: document.getElementById("btnFontMinus"),
    btnFontPlus: document.getElementById("btnFontPlus"),
    typographyPrefsGroup: document.getElementById("typographyPrefsGroup"),
    chkPdfReading: document.getElementById("chkPdfReading"),
    chkMediaViewing: document.getElementById("chkMediaViewing"),
    chkAutoUpdate: document.getElementById("chkAutoUpdate"),
    appVersionLabel: document.getElementById("appVersionLabel"),
    btnCheckUpdates: document.getElementById("btnCheckUpdates"),
    conflictBanner: document.getElementById("conflictBanner"),
    btnConflictReload: document.getElementById("btnConflictReload"),
    btnConflictKeep: document.getElementById("btnConflictKeep"),
    findBar: document.getElementById("findBar"),
    findInput: document.getElementById("findInput"),
    findCount: document.getElementById("findCount"),
    btnFindPrev: document.getElementById("btnFindPrev"),
    btnFindNext: document.getElementById("btnFindNext"),
    btnFindClose: document.getElementById("btnFindClose"),
    workspace: document.getElementById("workspace"),
    tocSidebar: document.getElementById("tocSidebar"),
    sidebarResizer: document.getElementById("sidebarResizer"),
    tocList: document.getElementById("tocList"),
    tabBtnOutline: document.getElementById("tabBtnOutline"),
    tabBtnFiles: document.getElementById("tabBtnFiles"),
    filesCountBadge: document.getElementById("filesCountBadge"),
    sidebarPanelOutline: document.getElementById("sidebarPanelOutline"),
    sidebarPanelFiles: document.getElementById("sidebarPanelFiles"),
    folderEmptyState: document.getElementById("folderEmptyState"),
    folderEmptyText: document.getElementById("folderEmptyText"),
    folderActiveState: document.getElementById("folderActiveState"),
    folderRootLabel: document.getElementById("folderRootLabel"),
    btnSidebarOpenFolder: document.getElementById("btnSidebarOpenFolder"),
    btnRefreshFolder: document.getElementById("btnRefreshFolder"),
    btnCloseFolder: document.getElementById("btnCloseFolder"),
    folderFilterInput: document.getElementById("folderFilterInput"),
    folderTree: document.getElementById("folderTree"),
    editorPane: document.getElementById("editorPane"),
    splitResizer: document.getElementById("splitResizer"),
    readerPane: document.getElementById("readerPane"),
    editorTextarea: document.getElementById("editorTextarea"),
    welcomeView: document.getElementById("welcomeView"),
    welcomeDropHint: document.getElementById("welcomeDropHint"),
    welcomeRecentWrap: document.getElementById("welcomeRecentWrap"),
    welcomeRecentList: document.getElementById("welcomeRecentList"),
    btnWelcomeOpen: document.getElementById("btnWelcomeOpen"),
    btnWelcomeFolder: document.getElementById("btnWelcomeFolder"),
    btnWelcomeNew: document.getElementById("btnWelcomeNew"),
    docContainer: document.getElementById("docContainer"),
    frontmatterBar: document.getElementById("frontmatterBar"),
    markdownBody: document.getElementById("markdownBody"),
    pdfContainer: document.getElementById("pdfContainer"),
    mediaResizer: document.getElementById("mediaResizer"),
    mediaPanel: document.getElementById("mediaPanel"),
    mediaTypeIcon: document.getElementById("mediaTypeIcon"),
    mediaFileName: document.getElementById("mediaFileName"),
    btnOpenMediaInMain: document.getElementById("btnOpenMediaInMain"),
    btnCloseMedia: document.getElementById("btnCloseMedia"),
    mediaImageToolbar: document.getElementById("mediaImageToolbar"),
    btnMediaZoomOut: document.getElementById("btnMediaZoomOut"),
    mediaZoomLabel: document.getElementById("mediaZoomLabel"),
    btnMediaZoomIn: document.getElementById("btnMediaZoomIn"),
    btnMediaFit: document.getElementById("btnMediaFit"),
    btnMediaReset: document.getElementById("btnMediaReset"),
    mediaViewport: document.getElementById("mediaViewport"),
    printModal: document.getElementById("printModal"),
    btnClosePrintModal: document.getElementById("btnClosePrintModal"),
    btnCancelPdf: document.getElementById("btnCancelPdf"),
    btnConfirmPdf: document.getElementById("btnConfirmPdf"),
    pdfPaperSize: document.getElementById("pdfPaperSize"),
    pdfOrientation: document.getElementById("pdfOrientation"),
    pdfMargins: document.getElementById("pdfMargins"),
    pdfScale: document.getElementById("pdfScale"),
    pdfHeaderFooter: document.getElementById("pdfHeaderFooter"),
    pdfMatchTheme: document.getElementById("pdfMatchTheme"),
    dirtyModal: document.getElementById("dirtyModal"),
    btnDirtyCancel: document.getElementById("btnDirtyCancel"),
    btnDirtyDiscard: document.getElementById("btnDirtyDiscard"),
    btnDirtySave: document.getElementById("btnDirtySave"),
    updateModal: document.getElementById("updateModal"),
    updateModalTitle: document.getElementById("updateModalTitle"),
    updatePrereleasePill: document.getElementById("updatePrereleasePill"),
    btnCloseUpdateModal: document.getElementById("btnCloseUpdateModal"),
    updateCurrentVer: document.getElementById("updateCurrentVer"),
    updateLatestVer: document.getElementById("updateLatestVer"),
    updatePublishedAt: document.getElementById("updatePublishedAt"),
    updateNotesBody: document.getElementById("updateNotesBody"),
    updateAssetsSection: document.getElementById("updateAssetsSection"),
    btnDownloadInstaller: document.getElementById("btnDownloadInstaller"),
    installerSizeLabel: document.getElementById("installerSizeLabel"),
    btnDownloadPortable: document.getElementById("btnDownloadPortable"),
    portableSizeLabel: document.getElementById("portableSizeLabel"),
    btnDownloadChecksums: document.getElementById("btnDownloadChecksums"),
    checksumsSizeLabel: document.getElementById("checksumsSizeLabel"),
    btnSkipUpdate: document.getElementById("btnSkipUpdate"),
    btnOpenReleasePage: document.getElementById("btnOpenReleasePage"),
    btnCloseUpdateFooter: document.getElementById("btnCloseUpdateFooter"),
    integrationStatusPill: document.getElementById("integrationStatusPill"),
    integrationModeHint: document.getElementById("integrationModeHint"),
    btnManageIntegration: document.getElementById("btnManageIntegration"),
    firstRunIntegrationModal: document.getElementById("firstRunIntegrationModal"),
    btnCloseFirstRunInt: document.getElementById("btnCloseFirstRunInt"),
    btnFirstRunDontAsk: document.getElementById("btnFirstRunDontAsk"),
    btnFirstRunLater: document.getElementById("btnFirstRunLater"),
    btnFirstRunSetup: document.getElementById("btnFirstRunSetup"),
    integrationModal: document.getElementById("integrationModal"),
    intModalModeBadge: document.getElementById("intModalModeBadge"),
    btnCloseIntModal: document.getElementById("btnCloseIntModal"),
    intModalStatusPill: document.getElementById("intModalStatusPill"),
    intCurrentExePath: document.getElementById("intCurrentExePath"),
    intOtherPathRow: document.getElementById("intOtherPathRow"),
    intRegisteredExePath: document.getElementById("intRegisteredExePath"),
    intUserChoiceAlert: document.getElementById("intUserChoiceAlert"),
    intUserChoiceOwner: document.getElementById("intUserChoiceOwner"),
    btnOpenDefaultApps: document.getElementById("btnOpenDefaultApps"),
    chkIntDefaultMd: document.getElementById("chkIntDefaultMd"),
    chkIntOpenWithFolder: document.getElementById("chkIntOpenWithFolder"),
    intWin11Card: document.getElementById("intWin11Card"),
    chkIntWin11Menu: document.getElementById("chkIntWin11Menu"),
    intWin11Desc: document.getElementById("intWin11Desc"),
    btnIntUnregisterAll: document.getElementById("btnIntUnregisterAll"),
    btnIntClose: document.getElementById("btnIntClose"),
    btnIntApply: document.getElementById("btnIntApply"),
    toastHost: document.getElementById("toastHost"),
  };

  const sysDarkQuery = window.matchMedia("(prefers-color-scheme: dark)");
  sysDarkQuery.addEventListener("change", () => {
    if (state.theme === "system") applyPrefsToDom();
  });

  function resolveTheme(mode) {
    if (mode === "system") return sysDarkQuery.matches ? "dark" : "light";
    return mode;
  }

  function applyPrefsToDom() {
    const resolved = resolveTheme(state.theme);
    const themeChanged = state.resolvedTheme !== resolved;
    state.resolvedTheme = resolved;

    const root = document.documentElement;
    root.setAttribute("data-theme", resolved);
    root.setAttribute("data-font", state.typography.font_family);
    root.setAttribute("data-width", state.typography.reading_width);
    root.style.setProperty("--doc-size", `${state.typography.font_size}px`);
    els.fontSizeValue.textContent = `${state.typography.font_size}px`;

    els.tocSidebar.classList.toggle("collapsed", !state.tocVisible);
    els.tocSidebar.style.width = `${clampSidebarWidth(state.sidebarWidth)}px`;
    if (els.mediaPanel) {
      els.mediaPanel.style.width = `${clampMediaPanelWidth(state.mediaPanelWidth)}px`;
    }

    document.querySelectorAll("[data-theme-opt]").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.themeOpt === state.theme);
    });
    document.querySelectorAll("[data-font-opt]").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.fontOpt === state.typography.font_family);
    });
    document.querySelectorAll("[data-width-opt]").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.widthOpt === state.typography.reading_width);
    });

    if (themeChanged && window.mermaid) {
      rerenderMermaidForTheme(resolved === "dark" ? "dark" : "default").catch(() => {});
    }
  }

  function syncPrefs() {
    applyPrefsToDom();
    postIpc({
      cmd: "set_prefs",
      theme: state.theme,
      typography: state.typography,
      toc_visible: state.tocVisible,
      sidebar_width: state.sidebarWidth,
      media_panel_width: state.mediaPanelWidth,
    });
  }

  function clampSidebarWidth(px) {
    const workspaceWidth = els.workspace?.getBoundingClientRect().width || window.innerWidth || 1200;
    const maxAllowed = Math.max(240, Math.min(640, Math.floor(workspaceWidth - 280)));
    return Math.max(180, Math.min(maxAllowed, Math.round(px)));
  }

  function clampMediaPanelWidth(px) {
    const splitWidth = document.getElementById("splitContainer")?.getBoundingClientRect().width || window.innerWidth || 1200;
    const maxAllowed = Math.max(260, Math.min(720, Math.floor(splitWidth - 260)));
    return Math.max(240, Math.min(maxAllowed, Math.round(px)));
  }

  function updateDocTypeBadgeIcon(kind) {
    if (!els.docTypeIcon) return;
    if (kind === "pdf") {
      els.docTypeIcon.className = "file-type-icon is-pdf";
      els.docTypeIcon.innerHTML = PDF_ICON_SVG;
    } else if (kind === "markdown") {
      els.docTypeIcon.className = "file-type-icon is-md";
      els.docTypeIcon.innerHTML = MD_ICON_SVG;
    } else {
      els.docTypeIcon.className = "file-type-icon hidden";
      els.docTypeIcon.innerHTML = "";
    }
  }

  function syncDocKindUi() {
    const isPdf = state.docKind === "pdf";
    els.modeSegmented.classList.toggle("hidden", isPdf);
    els.btnFind.classList.toggle("hidden", isPdf);
    els.btnExportPdf.classList.toggle("hidden", isPdf);
    els.typographyPrefsGroup.classList.toggle("is-disabled", isPdf);
    els.typographyPrefsGroup.querySelectorAll("button").forEach((btn) => {
      btn.disabled = isPdf;
    });
    els.btnSave.classList.toggle("hidden", isPdf || (state.mode === "read" && !state.isDirty));
    updateDocTypeBadgeIcon(state.docKind);
  }

  function updatePdfEnabledCopy() {
    const enabled = state.pdfReadingEnabled;
    const mediaEnabled = state.mediaViewingEnabled;
    els.chkPdfReading.checked = enabled;
    els.chkMediaViewing.checked = mediaEnabled;
    els.folderEmptyText.innerHTML = enabled
      ? "Open a folder to browse all <code>.md</code> and <code>.pdf</code> files inside subfolders."
      : "Open a folder to browse all <code>.md</code> files inside subfolders.";
    if (enabled && mediaEnabled) {
      els.folderFilterInput.placeholder = "Filter .md / .pdf / media...";
    } else if (enabled) {
      els.folderFilterInput.placeholder = "Filter .md / .pdf...";
    } else if (mediaEnabled) {
      els.folderFilterInput.placeholder = "Filter .md / media...";
    } else {
      els.folderFilterInput.placeholder = "Filter .md...";
    }
    els.btnWelcomeOpen.textContent = enabled ? "Open File" : "Open Markdown File";
    els.welcomeDropHint.innerHTML = enabled
      ? "Or drag &amp; drop any <code>.md</code> or <code>.pdf</code> file or folder into this window"
      : "Or drag &amp; drop any <code>.md</code> file or folder into this window";
    if (state.folderTree) renderFolderTree();
  }

  function setMode(nextMode) {
    if (state.docKind === "pdf" && nextMode !== "read") {
      return;
    }
    state.mode = nextMode;
    els.workspace.classList.remove("mode-read", "mode-split", "mode-edit");
    els.workspace.classList.add(`mode-${nextMode}`);
    document.querySelectorAll(".seg-btn").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.mode === nextMode);
    });
    els.btnSave.classList.toggle("hidden", state.docKind === "pdf" || (nextMode === "read" && !state.isDirty));
    if (nextMode !== "read" && !state.hasDoc) {
      state.docKind = "markdown";
      showDocumentShell();
    }
    if (nextMode === "split" || nextMode === "edit") {
      els.editorTextarea.focus();
    }
  }

  function teardownPdfViewer() {
    els.pdfContainer.innerHTML = "";
    els.pdfContainer.classList.add("hidden");
    els.readerPane.classList.remove("is-pdf");
  }

  function mountPdfIframe(url) {
    els.pdfContainer.innerHTML = "";
    const iframe = document.createElement("iframe");
    iframe.className = "pdf-frame";
    iframe.title = "PDF Document";
    iframe.src = url;
    els.pdfContainer.appendChild(iframe);
  }

  function showDocumentShell() {
    teardownPdfViewer();
    state.hasDoc = true;
    state.docKind = "markdown";
    els.welcomeView.classList.add("hidden");
    els.docContainer.classList.remove("hidden");
    els.btnCloseDoc.classList.remove("hidden");
    syncDocKindUi();
  }

  function showPdfShell(url) {
    clearFindHighlights();
    closeFindBar();
    if (state.tocObserver) {
      state.tocObserver.disconnect();
      state.tocObserver = null;
    }
    state.hasDoc = true;
    state.docKind = "pdf";
    setMode("read");
    els.welcomeView.classList.add("hidden");
    els.docContainer.classList.add("hidden");
    els.markdownBody.innerHTML = "";
    els.frontmatterBar.innerHTML = "";
    els.frontmatterBar.classList.add("hidden");
    els.editorTextarea.value = "";
    state.lastSavedRaw = "";
    setDirty(false);
    els.tocList.innerHTML = '<div class="toc-empty">Outline is available for Markdown files.</div>';
    els.readerPane.classList.add("is-pdf");
    mountPdfIframe(url);
    els.pdfContainer.classList.remove("hidden");
    els.btnCloseDoc.classList.remove("hidden");
    syncDocKindUi();
  }

  function showWelcomeShell() {
    clearFindHighlights();
    closeFindBar();
    teardownPdfViewer();
    state.hasDoc = false;
    state.docKind = "none";
    state.currentFilePath = "";
    state.currentFileStem = "";
    state.resolvedDocTitle = "MD Reader";
    state.lastSavedRaw = "";
    document.title = "MD Reader";
    els.conflictBanner.classList.add("hidden");
    els.docTitleLabel.textContent = "No file open";
    els.docTitleLabel.title = "";
    els.livePill.classList.add("hidden");
    els.btnCloseDoc.classList.add("hidden");
    els.editorTextarea.value = "";
    els.markdownBody.innerHTML = "";
    els.frontmatterBar.innerHTML = "";
    els.frontmatterBar.classList.add("hidden");
    renderToc([]);
    setDirty(false);
    setMode("read");
    syncDocKindUi();
    els.docContainer.classList.add("hidden");
    els.welcomeView.classList.remove("hidden");
    if (state.folderTree) renderFolderTree();
  }

  function setDirty(flag) {
    if (state.isDirty === flag) return;
    state.isDirty = flag;
    els.dirtyDot.classList.toggle("hidden", !flag);
    els.btnSave.classList.toggle("is-dirty-save", flag);
    els.btnSave.classList.toggle("hidden", state.mode === "read" && !flag);
    postIpc({ cmd: "set_dirty", dirty: flag });
  }

  let katexPromise = null;
  function ensureKatex() {
    if (window.katex) return Promise.resolve();
    if (!katexPromise) {
      katexPromise = loadScript("/vendor/katex/katex.min.js");
    }
    return katexPromise;
  }

  let mermaidPromise = null;
  function ensureMermaid() {
    if (window.mermaid) return Promise.resolve();
    if (!mermaidPromise) {
      mermaidPromise = loadScript("/vendor/mermaid/mermaid.min.js");
    }
    return mermaidPromise;
  }

  function loadScript(src) {
    return new Promise((resolve, reject) => {
      const s = document.createElement("script");
      s.src = src;
      s.onload = () => resolve();
      s.onerror = (e) => reject(e);
      document.head.appendChild(s);
    });
  }

  async function enhanceMathAndDiagrams(hasMath, hasMermaid) {
    if (hasMath) {
      try {
        await ensureKatex();
        els.markdownBody.querySelectorAll(".md-math-inline, .md-math-display").forEach((node) => {
          const tex = node.dataset.tex || "";
          const displayMode = node.classList.contains("md-math-display");
          window.katex.render(tex, node, { displayMode, throwOnError: false });
        });
      } catch (err) {
        console.warn("KaTeX load error", err);
      }
    }

    if (hasMermaid) {
      try {
        await ensureMermaid();
        const nodes = Array.from(els.markdownBody.querySelectorAll("pre.mermaid"));
        nodes.forEach((node) => {
          if (!node.dataset.mermaidSrc) {
            node.dataset.mermaidSrc = node.textContent;
          }
        });
        const mermaidTheme = state.resolvedTheme === "dark" ? "dark" : "default";
        await runMermaidOnNodes(nodes, mermaidTheme);
      } catch (err) {
        console.warn("Mermaid render error", err);
      }
    }
  }

  async function runMermaidOnNodes(nodes, themeName) {
    if (!nodes.length || !window.mermaid) return;
    nodes.forEach((node) => {
      node.removeAttribute("data-processed");
      node.textContent = node.dataset.mermaidSrc || node.textContent;
    });
    window.mermaid.initialize({
      startOnLoad: false,
      theme: themeName,
      securityLevel: "loose",
    });
    await window.mermaid.run({ nodes });
    els.markdownBody.querySelectorAll(".mermaid-wrap svg").forEach((svg) => {
      svg.style.maxWidth = "100%";
      svg.style.height = "auto";
    });
  }

  async function rerenderMermaidForTheme(themeName) {
    const nodes = Array.from(els.markdownBody.querySelectorAll(".mermaid-wrap .mermaid"));
    if (!nodes.length) return;
    await runMermaidOnNodes(nodes, themeName);
  }

  function renderFrontmatter(fields) {
    els.frontmatterBar.innerHTML = "";
    if (!fields || !fields.length) {
      els.frontmatterBar.classList.add("hidden");
      return;
    }
    fields.forEach((item) => {
      const pill = document.createElement("span");
      pill.className = "fm-pill";
      const k = document.createElement("span");
      k.className = "fm-key";
      k.textContent = `${item.key}:`;
      const v = document.createElement("span");
      v.className = "fm-val";
      v.textContent = item.value;
      pill.appendChild(k);
      pill.appendChild(v);
      els.frontmatterBar.appendChild(pill);
    });
    els.frontmatterBar.classList.remove("hidden");
  }

  function renderToc(entries) {
    if (state.tocObserver) {
      state.tocObserver.disconnect();
      state.tocObserver = null;
    }
    els.tocList.innerHTML = "";
    if (!entries || !entries.length) {
      const empty = document.createElement("div");
      empty.className = "toc-empty";
      empty.textContent = "No headings";
      els.tocList.appendChild(empty);
      return;
    }

    const buttonsById = new Map();
    entries.forEach((entry) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = `toc-item lvl-${entry.level}`;
      btn.textContent = entry.text;
      btn.title = entry.text;
      btn.addEventListener("click", () => {
        const target = document.getElementById(entry.id);
        if (target) target.scrollIntoView({ behavior: "smooth", block: "start" });
      });
      els.tocList.appendChild(btn);
      buttonsById.set(entry.id, btn);
    });

    const headings = entries
      .map((e) => document.getElementById(e.id))
      .filter(Boolean);

    if (headings.length) {
      state.tocObserver = new IntersectionObserver(
        (items) => {
          const visible = items.find((i) => i.isIntersecting);
          if (!visible) return;
          buttonsById.forEach((b) => b.classList.remove("active"));
          const activeBtn = buttonsById.get(visible.target.id);
          if (activeBtn) activeBtn.classList.add("active");
        },
        { root: els.readerPane, rootMargin: "0px 0px -75% 0px", threshold: 0.1 }
      );
      headings.forEach((h) => state.tocObserver.observe(h));
    }
  }

  function resolveDocumentTitle(frontmatter, toc, fallbackStem) {
    if (Array.isArray(frontmatter)) {
      const fmTitle = frontmatter.find(
        (f) => f.key && f.key.toLowerCase() === "title" && f.value && f.value.trim()
      );
      if (fmTitle) return fmTitle.value.trim();
    }
    if (Array.isArray(toc)) {
      const h1 = toc.find((entry) => entry.level === 1 && entry.text && entry.text.trim());
      if (h1) return h1.text.trim();
    }
    if (fallbackStem && fallbackStem.trim()) return fallbackStem.trim();
    return "Untitled Markdown";
  }

  function stripExtension(name) {
    return (name || "").replace(/\.[^./\\]+$/, "");
  }

  async function applyRenderedContent(payload, preserveScroll) {
    const ratio = preserveScroll && els.readerPane.scrollHeight > 0
      ? els.readerPane.scrollTop / els.readerPane.scrollHeight
      : 0;

    clearFindHighlights();
    showDocumentShell();
    renderFrontmatter(payload.frontmatter);
    els.markdownBody.innerHTML = payload.html;
    renderToc(payload.toc);

    state.resolvedDocTitle = resolveDocumentTitle(
      payload.frontmatter,
      payload.toc,
      state.currentFileStem
    );
    document.title = state.resolvedDocTitle;

    await enhanceMathAndDiagrams(payload.has_math, payload.has_mermaid);

    if (preserveScroll && els.readerPane.scrollHeight > 0) {
      els.readerPane.scrollTop = ratio * els.readerPane.scrollHeight;
    } else if (!preserveScroll) {
      els.readerPane.scrollTop = 0;
    }

    if (!els.findBar.classList.contains("hidden") && els.findInput.value.trim()) {
      runFind(els.findInput.value, false);
    }
  }

  function renderRecentLists(files, folders) {
    state.recentFiles = files || [];
    if (folders !== undefined) state.recentFolders = folders || [];

    els.recentPopoverList.innerHTML = "";
    if (!state.recentFiles.length && !state.recentFolders.length) {
      const empty = document.createElement("div");
      empty.className = "toc-empty";
      empty.textContent = "No recent files or folders";
      els.recentPopoverList.appendChild(empty);
    } else {
      if (state.recentFolders.length) {
        const hdr = document.createElement("div");
        hdr.className = "recent-section-title";
        hdr.textContent = "Folders";
        els.recentPopoverList.appendChild(hdr);
        state.recentFolders.forEach((folderPath) => {
          const parts = folderPath.split(/[/\\]/);
          const name = parts.pop() || folderPath;
          const row = document.createElement("div");
          row.className = "recent-item";
          const main = document.createElement("div");
          main.className = "recent-item-main";
          const title = document.createElement("div");
          title.className = "recent-item-name";
          title.textContent = `📁 ${name}`;
          const sub = document.createElement("div");
          sub.className = "recent-item-path";
          sub.textContent = folderPath;
          main.appendChild(title);
          main.appendChild(sub);
          row.appendChild(main);
          row.addEventListener("click", () => {
            closePopovers();
            postIpc({ cmd: "open_folder_path", path: folderPath });
          });
          els.recentPopoverList.appendChild(row);
        });
      }

      if (state.recentFiles.length) {
        const hdr = document.createElement("div");
        hdr.className = "recent-section-title";
        hdr.textContent = "Files";
        els.recentPopoverList.appendChild(hdr);
      }
      state.recentFiles.forEach((fullPath) => {
        const parts = fullPath.split(/[/\\]/);
        const name = parts.pop() || fullPath;
        const dir = parts.join("\\");

        const row = document.createElement("div");
        row.className = "recent-item";
        const main = document.createElement("div");
        main.className = "recent-item-main";
        const titleRow = document.createElement("div");
        titleRow.className = "recent-item-title-row";
        titleRow.appendChild(createFileTypeIcon(name));
        const title = document.createElement("div");
        title.className = "recent-item-name";
        title.textContent = name;
        titleRow.appendChild(title);
        const sub = document.createElement("div");
        sub.className = "recent-item-path";
        sub.textContent = dir;
        main.appendChild(titleRow);
        main.appendChild(sub);

        const remove = document.createElement("button");
        remove.className = "recent-remove";
        remove.type = "button";
        remove.textContent = "✕";
        remove.title = "Remove from list";
        remove.addEventListener("click", (e) => {
          e.stopPropagation();
          postIpc({ cmd: "remove_recent", path: fullPath });
        });

        row.appendChild(main);
        row.appendChild(remove);
        row.addEventListener("click", () => {
          closePopovers();
          postIpc({ cmd: "open_path", path: fullPath });
        });
        els.recentPopoverList.appendChild(row);
      });
    }

    els.welcomeRecentList.innerHTML = "";
    if (!state.recentFiles.length) {
      els.welcomeRecentWrap.classList.add("hidden");
    } else {
      els.welcomeRecentWrap.classList.remove("hidden");
      state.recentFiles.slice(0, 6).forEach((fullPath) => {
        const parts = fullPath.split(/[/\\]/);
        const name = parts.pop() || fullPath;
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "welcome-recent-btn";
        const left = document.createElement("span");
        left.className = "welcome-recent-name";
        left.appendChild(createFileTypeIcon(name));
        const s1 = document.createElement("span");
        s1.textContent = name;
        left.appendChild(s1);
        const s2 = document.createElement("span");
        s2.textContent = fullPath;
        btn.appendChild(left);
        btn.appendChild(s2);
        btn.addEventListener("click", () => postIpc({ cmd: "open_path", path: fullPath }));
        els.welcomeRecentList.appendChild(btn);
      });
    }
  }

  function setSidebarTab(tab) {
    state.sidebarTab = tab;
    const isOutline = tab === "outline";
    els.tabBtnOutline.classList.toggle("active", isOutline);
    els.tabBtnFiles.classList.toggle("active", !isOutline);
    els.sidebarPanelOutline.classList.toggle("hidden", !isOutline);
    els.sidebarPanelFiles.classList.toggle("hidden", isOutline);
  }

  function renderFolderTree() {
    els.folderTree.innerHTML = "";
    if (!state.folderTree) {
      els.folderEmptyState.classList.remove("hidden");
      els.folderActiveState.classList.add("hidden");
      els.filesCountBadge.classList.add("hidden");
      return;
    }

    els.folderEmptyState.classList.add("hidden");
    els.folderActiveState.classList.remove("hidden");

    const filter = els.folderFilterInput.value.trim().toLowerCase();
    const rootChildren = state.folderTree.children || [];

    if (!rootChildren.length) {
      const empty = document.createElement("div");
      empty.className = "toc-empty";
      if (state.pdfReadingEnabled && state.mediaViewingEnabled) {
        empty.textContent = "No .md, .pdf, or media files found in this folder.";
      } else if (state.pdfReadingEnabled) {
        empty.textContent = "No .md or .pdf files found in this folder.";
      } else if (state.mediaViewingEnabled) {
        empty.textContent = "No .md or media files found in this folder.";
      } else {
        empty.textContent = "No .md files found in this folder.";
      }
      els.folderTree.appendChild(empty);
      return;
    }

    const renderNodes = (nodes, depth) => {
      let renderedCount = 0;
      nodes.forEach((node) => {
        if (node.is_dir) {
          const matchingKids = filterNodeMatches(node, filter);
          if (filter && !matchingKids) return;

          const isExpanded = filter ? true : state.folderExpanded.has(node.path);
          const row = document.createElement("button");
          row.type = "button";
          row.className = "tree-row dir-row";
          row.style.paddingLeft = `${6 + depth * 14}px`;
          row.title = node.path;

          const caret = document.createElement("span");
          caret.className = "tree-caret";
          caret.textContent = isExpanded ? "▾" : "▸";

          const label = document.createElement("span");
          label.className = "tree-label";
          label.textContent = node.name;

          row.appendChild(caret);
          row.appendChild(label);
          row.addEventListener("click", () => {
            if (state.folderExpanded.has(node.path)) {
              state.folderExpanded.delete(node.path);
            } else {
              state.folderExpanded.add(node.path);
            }
            renderFolderTree();
          });
          els.folderTree.appendChild(row);
          renderedCount++;

          if (isExpanded) {
            renderNodes(node.children || [], depth + 1);
          }
        } else {
          if (filter && !node.name.toLowerCase().includes(filter) && !node.path.toLowerCase().includes(filter)) {
            return;
          }
          const row = document.createElement("button");
          row.type = "button";
          const mediaKind = getMediaKindFromPath(node.name);
          const isCurrent = state.currentFilePath &&
            state.currentFilePath.toLowerCase() === node.path.toLowerCase();
          const isCurrentMedia = state.mediaOpen && state.mediaPath &&
            state.mediaPath.toLowerCase() === node.path.toLowerCase();
          row.className = `tree-row${isCurrent || isCurrentMedia ? " active" : ""}`;
          row.style.paddingLeft = `${20 + depth * 14}px`;
          row.title = node.path;

          const icon = createFileTypeIcon(node.name);
          const label = document.createElement("span");
          label.className = "tree-label";
          label.textContent = node.name;

          row.appendChild(icon);
          row.appendChild(label);
          row.addEventListener("click", () => {
            if (mediaKind) {
              postIpc({ cmd: "open_media", path: node.path });
            } else {
              postIpc({ cmd: "open_path", path: node.path });
            }
          });
          els.folderTree.appendChild(row);
          renderedCount++;
        }
      });
      return renderedCount;
    };

    const count = renderNodes(rootChildren, 0);
    if (filter && count === 0) {
      const empty = document.createElement("div");
      empty.className = "toc-empty";
      if (state.pdfReadingEnabled && state.mediaViewingEnabled) {
        empty.textContent = "No matching .md, .pdf, or media files";
      } else if (state.pdfReadingEnabled) {
        empty.textContent = "No matching .md or .pdf files";
      } else if (state.mediaViewingEnabled) {
        empty.textContent = "No matching .md or media files";
      } else {
        empty.textContent = "No matching .md files";
      }
      els.folderTree.appendChild(empty);
    }
  }

  function filterNodeMatches(node, filter) {
    if (!filter) return true;
    if (!node.is_dir) {
      return node.name.toLowerCase().includes(filter) || node.path.toLowerCase().includes(filter);
    }
    return (node.children || []).some((child) => filterNodeMatches(child, filter));
  }

  function expandDefaultFolderLevel(tree) {
    if (!tree || !tree.children) return;
    tree.children.forEach((child) => {
      if (child.is_dir) state.folderExpanded.add(child.path);
    });
  }

  /* Copy Code & Anchor Links inside Markdown Body */
  els.markdownBody.addEventListener("click", async (e) => {
    const copyBtn = e.target.closest(".copy-code-btn");
    if (copyBtn) {
      const codeEl = copyBtn.closest(".code-block-wrap")?.querySelector("pre code");
      if (codeEl) {
        try {
          await navigator.clipboard.writeText(codeEl.textContent || "");
          copyBtn.textContent = "Copied!";
          setTimeout(() => { copyBtn.textContent = "Copy"; }, 1400);
        } catch {
          showToast("Failed to copy to clipboard", "error");
        }
      }
      return;
    }

    const clickedImg = e.target.closest("img");
    if (clickedImg) {
      const parentLink = clickedImg.closest("a");
      const linkHref = parentLink ? (parentLink.getAttribute("href") || "").trim() : "";
      const isLocalImageLink =
        parentLink &&
        getMediaKindFromPath(linkHref) === "image" &&
        !/^(https?|mailto|tel):/i.test(linkHref);
      if (!parentLink || (!isLocalImageLink && getMediaKindFromPath(linkHref) === "image")) {
        e.preventDefault();
        if (state.mediaViewingEnabled) {
          openInlineImageInMediaPanel(clickedImg);
        }
        return;
      }
    }

    const link = e.target.closest("a");
    if (!link) return;
    const href = (link.getAttribute("href") || "").trim();
    if (!href || href === "#") {
      e.preventDefault();
      return;
    }
    if (href.startsWith("#")) {
      e.preventDefault();
      scrollToAnchorId(href.slice(1));
    } else if (/^(https?|mailto|tel):/i.test(href)) {
      e.preventDefault();
      postIpc({ cmd: "open_external_url", url: href });
    } else {
      e.preventDefault();
      postIpc({ cmd: "open_link", href });
    }
  });

  function scrollToAnchorId(rawId) {
    if (!rawId) return;
    let decoded = rawId;
    try {
      decoded = decodeURIComponent(rawId);
    } catch {
      // Keep rawId if malformed percent encoding
    }
    const target = document.getElementById(decoded) || document.getElementById(rawId);
    if (target) target.scrollIntoView({ behavior: "smooth", block: "start" });
  }

  /* Find in Document */
  function clearFindHighlights() {
    els.markdownBody.querySelectorAll("mark.md-find-hit").forEach((mark) => {
      const parent = mark.parentNode;
      if (!parent) return;
      parent.replaceChild(document.createTextNode(mark.textContent || ""), mark);
      parent.normalize();
    });
    state.findMatches = [];
    state.findIndex = -1;
    els.findCount.textContent = "0 / 0";
  }

  function runFind(query, jumpFirst = true) {
    clearFindHighlights();
    const q = query.trim();
    if (!q) return;

    const lowerQ = q.toLowerCase();
    const walker = document.createTreeWalker(els.markdownBody, NodeFilter.SHOW_TEXT, {
      acceptNode(node) {
        if (!node.nodeValue || !node.nodeValue.trim()) return NodeFilter.FILTER_REJECT;
        const p = node.parentElement;
        if (!p || p.closest(".katex, .mermaid-wrap, .copy-code-btn, script, style")) {
          return NodeFilter.FILTER_REJECT;
        }
        return NodeFilter.FILTER_ACCEPT;
      },
    });

    const textNodes = [];
    let current;
    while ((current = walker.nextNode())) textNodes.push(current);

    textNodes.forEach((node) => {
      const text = node.nodeValue;
      const lower = text.toLowerCase();
      let idx = lower.indexOf(lowerQ);
      if (idx === -1) return;

      const frag = document.createDocumentFragment();
      let last = 0;
      while (idx !== -1) {
        if (idx > last) frag.appendChild(document.createTextNode(text.slice(last, idx)));
        const mark = document.createElement("mark");
        mark.className = "md-find-hit";
        mark.textContent = text.slice(idx, idx + q.length);
        frag.appendChild(mark);
        state.findMatches.push(mark);
        last = idx + q.length;
        idx = lower.indexOf(lowerQ, last);
      }
      if (last < text.length) frag.appendChild(document.createTextNode(text.slice(last)));
      node.parentNode.replaceChild(frag, node);
    });

    if (state.findMatches.length) {
      state.findIndex = 0;
      updateCurrentFindHit(jumpFirst);
    }
  }

  function stepFind(delta) {
    if (!state.findMatches.length) return;
    state.findIndex = (state.findIndex + delta + state.findMatches.length) % state.findMatches.length;
    updateCurrentFindHit(true);
  }

  function updateCurrentFindHit(scroll) {
    state.findMatches.forEach((m, i) => m.classList.toggle("md-find-current", i === state.findIndex));
    els.findCount.textContent = `${state.findIndex + 1} / ${state.findMatches.length}`;
    if (scroll && state.findMatches[state.findIndex]) {
      state.findMatches[state.findIndex].scrollIntoView({ behavior: "smooth", block: "center" });
    }
  }

  function openFindBar() {
    if (state.docKind === "pdf") return;
    els.findBar.classList.remove("hidden");
    els.findInput.focus();
    els.findInput.select();
  }

  function closeFindBar() {
    els.findBar.classList.add("hidden");
    clearFindHighlights();
  }

  /* Editor Debounce & Tab Support */
  let previewTimer = null;
  els.editorTextarea.addEventListener("input", () => {
    const val = els.editorTextarea.value;
    setDirty(val !== state.lastSavedRaw);
    clearTimeout(previewTimer);
    previewTimer = setTimeout(() => {
      postIpc({ cmd: "render_preview", content: val });
    }, 150);
  });

  els.editorTextarea.addEventListener("keydown", (e) => {
    if (e.key === "Tab") {
      e.preventDefault();
      const start = els.editorTextarea.selectionStart;
      const end = els.editorTextarea.selectionEnd;
      els.editorTextarea.setRangeText("  ", start, end, "end");
      els.editorTextarea.dispatchEvent(new Event("input"));
    }
  });

  /* Right-Side Media Panel */
  function extractLocalPathFromAppUrl(rawSrc) {
    try {
      const parsed = new URL(rawSrc, window.location.origin);
      if (parsed.pathname === "/__local" || parsed.pathname === "/__media") {
        return parsed.searchParams.get("path") || "";
      }
    } catch {
      // Ignore invalid URL
    }
    return "";
  }

  function inferImageName(imgEl, localPath) {
    if (localPath) {
      const parts = localPath.split(/[/\\]/);
      const tail = parts.pop();
      if (tail) return tail;
    }
    const alt = (imgEl.getAttribute("alt") || "").trim();
    if (alt) return alt;
    try {
      const parsed = new URL(imgEl.src, window.location.origin);
      const seg = parsed.pathname.split("/").filter(Boolean).pop();
      if (seg) return decodeURIComponent(seg);
    } catch {
      // Ignore
    }
    return "Image";
  }

  function openInlineImageInMediaPanel(imgEl) {
    if (!state.mediaViewingEnabled) return;
    const rawSrc = imgEl.getAttribute("src") || imgEl.src || "";
    if (!rawSrc) return;
    const localPath = extractLocalPathFromAppUrl(rawSrc);
    if (localPath) {
      postIpc({ cmd: "open_media", path: localPath });
      return;
    }
    openMediaPanel({
      kind: "image",
      url: imgEl.src || rawSrc,
      fileName: inferImageName(imgEl, ""),
      path: imgEl.src || rawSrc,
    });
  }

  function stopActiveMediaPlayback() {
    els.mediaViewport.querySelectorAll("audio, video").forEach((el) => {
      try {
        el.pause();
        el.removeAttribute("src");
        el.load();
      } catch {
        // Ignore teardown errors
      }
    });
  }

  function setMediaHeaderIcon(kind) {
    if (kind === "audio") {
      els.mediaTypeIcon.className = "file-type-icon is-audio";
      els.mediaTypeIcon.innerHTML = AUDIO_ICON_SVG;
    } else if (kind === "video") {
      els.mediaTypeIcon.className = "file-type-icon is-video";
      els.mediaTypeIcon.innerHTML = VIDEO_ICON_SVG;
    } else if (kind === "pdf") {
      els.mediaTypeIcon.className = "file-type-icon is-pdf";
      els.mediaTypeIcon.innerHTML = PDF_ICON_SVG;
    } else {
      els.mediaTypeIcon.className = "file-type-icon is-image";
      els.mediaTypeIcon.innerHTML = IMAGE_ICON_SVG;
    }
  }

  function applyImageZoom() {
    const img = els.mediaViewport.querySelector(".media-image-preview");
    if (!img) return;

    const isFit = state.mediaZoomMode === "fit";
    els.mediaViewport.classList.toggle("is-zoomed", !isFit);
    els.btnMediaFit.classList.toggle("active", isFit);
    els.btnMediaReset.classList.toggle("active", !isFit && Math.abs(state.mediaZoom - 1) < 0.01);

    if (isFit) {
      img.style.maxWidth = "100%";
      img.style.maxHeight = "100%";
      img.style.width = "auto";
      img.style.height = "auto";
      els.mediaZoomLabel.textContent = "Fit";
    } else {
      img.style.maxWidth = "none";
      img.style.maxHeight = "none";
      const baseWidth = img.naturalWidth > 0 ? img.naturalWidth : 480;
      img.style.width = `${Math.max(24, Math.round(baseWidth * state.mediaZoom))}px`;
      img.style.height = "auto";
      els.mediaZoomLabel.textContent = `${Math.round(state.mediaZoom * 100)}%`;
    }
  }

  function setImageFit() {
    state.mediaZoomMode = "fit";
    state.mediaZoom = 1;
    applyImageZoom();
  }

  function setImageReset() {
    state.mediaZoomMode = "manual";
    state.mediaZoom = 1;
    applyImageZoom();
  }

  function stepImageZoom(factor) {
    const img = els.mediaViewport.querySelector(".media-image-preview");
    if (!img) return;
    let current = state.mediaZoom;
    if (state.mediaZoomMode === "fit") {
      if (img.naturalWidth > 0 && img.clientWidth > 0) {
        current = img.clientWidth / img.naturalWidth;
      } else {
        current = 1;
      }
    }
    state.mediaZoomMode = "manual";
    state.mediaZoom = Math.max(0.1, Math.min(8, current * factor));
    applyImageZoom();
  }

  function renderMediaError(message) {
    els.mediaViewport.innerHTML = "";
    const msg = document.createElement("div");
    msg.className = "media-error-msg";
    msg.textContent = message;
    els.mediaViewport.appendChild(msg);
  }

  function openMediaPanel({ kind, url, fileName, path }) {
    stopActiveMediaPlayback();
    state.mediaOpen = true;
    state.mediaKind = kind;
    state.mediaPath = path || "";

    els.mediaPanel.style.width = `${clampMediaPanelWidth(state.mediaPanelWidth)}px`;
    els.mediaPanel.classList.remove("hidden");
    els.mediaResizer.classList.remove("hidden");
    setMediaHeaderIcon(kind);
    els.mediaFileName.textContent = fileName || "Media";
    els.mediaFileName.title = path || fileName || "";
    els.btnOpenMediaInMain.classList.toggle("hidden", kind !== "pdf");

    els.mediaViewport.innerHTML = "";
    els.mediaViewport.classList.remove("is-zoomed", "is-pdf");

    if (kind === "image") {
      els.mediaImageToolbar.classList.remove("hidden");
      const img = document.createElement("img");
      img.className = "media-image-preview";
      img.alt = fileName || "Image preview";
      img.src = url;
      img.draggable = false;
      img.addEventListener("dblclick", () => {
        if (state.mediaZoomMode === "fit") {
          setImageReset();
        } else {
          setImageFit();
        }
      });
      img.addEventListener("error", () => {
        renderMediaError("Unable to display this image in WebView2.");
      });
      els.mediaViewport.appendChild(img);
      setImageFit();
    } else if (kind === "audio") {
      els.mediaImageToolbar.classList.add("hidden");
      const stage = document.createElement("div");
      stage.className = "media-audio-stage";

      const badge = document.createElement("div");
      badge.className = "media-audio-badge";
      badge.innerHTML = AUDIO_ICON_SVG;

      const title = document.createElement("div");
      title.className = "media-audio-title";
      title.textContent = fileName || "Audio";

      const audio = document.createElement("audio");
      audio.className = "media-audio-player";
      audio.controls = true;
      audio.autoplay = true;
      audio.preload = "metadata";
      audio.src = url;
      audio.addEventListener("error", () => {
        renderMediaError("Unable to play this audio format in WebView2.");
      });

      stage.appendChild(badge);
      stage.appendChild(title);
      stage.appendChild(audio);
      els.mediaViewport.appendChild(stage);
    } else if (kind === "video") {
      els.mediaImageToolbar.classList.add("hidden");
      const video = document.createElement("video");
      video.className = "media-video-player";
      video.controls = true;
      video.autoplay = true;
      video.preload = "metadata";
      video.src = url;
      video.addEventListener("error", () => {
        renderMediaError("Unable to play this video format/codec in WebView2.");
      });
      els.mediaViewport.appendChild(video);
    } else if (kind === "pdf") {
      els.mediaImageToolbar.classList.add("hidden");
      els.mediaViewport.classList.add("is-pdf");
      const iframe = document.createElement("iframe");
      iframe.className = "media-pdf-frame";
      iframe.title = fileName || "PDF Document";
      iframe.src = url;
      els.mediaViewport.appendChild(iframe);
    }

    if (state.folderTree) renderFolderTree();
  }

  function closeMediaPanel() {
    if (!state.mediaOpen) return;
    stopActiveMediaPlayback();
    state.mediaOpen = false;
    state.mediaKind = "";
    state.mediaPath = "";
    els.mediaViewport.innerHTML = "";
    els.mediaViewport.classList.remove("is-zoomed", "is-pdf");
    els.mediaImageToolbar.classList.add("hidden");
    els.btnOpenMediaInMain.classList.add("hidden");
    els.mediaPanel.classList.add("hidden");
    els.mediaResizer.classList.add("hidden");
    postIpc({ cmd: "close_media" });
    if (state.folderTree) renderFolderTree();
  }

  els.btnOpenMediaInMain.addEventListener("click", () => {
    if (!state.mediaOpen || state.mediaKind !== "pdf" || !state.mediaPath) return;
    postIpc({ cmd: "open_path", path: state.mediaPath });
  });
  els.btnCloseMedia.addEventListener("click", closeMediaPanel);
  els.btnMediaZoomIn.addEventListener("click", () => stepImageZoom(1.25));
  els.btnMediaZoomOut.addEventListener("click", () => stepImageZoom(0.8));
  els.btnMediaFit.addEventListener("click", setImageFit);
  els.btnMediaReset.addEventListener("click", setImageReset);
  els.mediaViewport.addEventListener("wheel", (e) => {
    if (!state.mediaOpen || state.mediaKind !== "image") return;
    if (!e.ctrlKey && state.mediaZoomMode === "fit") {
      // Allow wheel zoom directly on image preview when user scrolls over it
    }
    e.preventDefault();
    stepImageZoom(e.deltaY < 0 ? 1.15 : 1 / 1.15);
  }, { passive: false });

  /* Sidebar Resizer */
  let sidebarResizing = false;
  els.sidebarResizer.addEventListener("mousedown", (e) => {
    e.preventDefault();
    sidebarResizing = true;
    els.sidebarResizer.classList.add("dragging");
    document.body.classList.add("resizing-col");
  });
  els.sidebarResizer.addEventListener("dblclick", () => {
    state.sidebarWidth = 245;
    syncPrefs();
  });

  /* Split Resizer */
  let resizing = false;
  els.splitResizer.addEventListener("mousedown", (e) => {
    e.preventDefault();
    resizing = true;
    els.splitResizer.classList.add("dragging");
    document.body.classList.add("resizing-col");
  });

  /* Media Panel Resizer */
  let mediaResizing = false;
  els.mediaResizer.addEventListener("mousedown", (e) => {
    e.preventDefault();
    mediaResizing = true;
    els.mediaResizer.classList.add("dragging");
    document.body.classList.add("resizing-col");
  });
  els.mediaResizer.addEventListener("dblclick", () => {
    state.mediaPanelWidth = 380;
    els.mediaPanel.style.width = "380px";
    syncPrefs();
  });

  window.addEventListener("mousemove", (e) => {
    if (sidebarResizing) {
      const rect = els.workspace.getBoundingClientRect();
      const width = clampSidebarWidth(e.clientX - rect.left);
      state.sidebarWidth = width;
      els.tocSidebar.style.width = `${width}px`;
      return;
    }
    if (mediaResizing) {
      const rect = document.getElementById("splitContainer").getBoundingClientRect();
      const width = clampMediaPanelWidth(rect.right - e.clientX);
      state.mediaPanelWidth = width;
      els.mediaPanel.style.width = `${width}px`;
      return;
    }
    if (!resizing) return;
    const rect = document.getElementById("splitContainer").getBoundingClientRect();
    const pct = ((e.clientX - rect.left) / rect.width) * 100;
    const clamped = Math.max(22, Math.min(78, pct));
    els.editorPane.style.width = `${clamped}%`;
  });
  window.addEventListener("mouseup", () => {
    if (sidebarResizing) {
      sidebarResizing = false;
      els.sidebarResizer.classList.remove("dragging");
      document.body.classList.remove("resizing-col");
      syncPrefs();
    }
    if (mediaResizing) {
      mediaResizing = false;
      els.mediaResizer.classList.remove("dragging");
      document.body.classList.remove("resizing-col");
      syncPrefs();
    }
    if (!resizing) return;
    resizing = false;
    els.splitResizer.classList.remove("dragging");
    document.body.classList.remove("resizing-col");
  });
  window.addEventListener("resize", () => {
    if (state.tocVisible) {
      els.tocSidebar.style.width = `${clampSidebarWidth(state.sidebarWidth)}px`;
    }
    if (state.mediaOpen) {
      els.mediaPanel.style.width = `${clampMediaPanelWidth(state.mediaPanelWidth)}px`;
    }
  });

  /* Popovers & Modals */
  function closePopovers() {
    els.recentPopover.classList.add("hidden");
    els.appearancePopover.classList.add("hidden");
  }

  document.addEventListener("click", (e) => {
    if (!e.target.closest(".popover-anchor")) {
      closePopovers();
    }
  });

  els.btnRecent.addEventListener("click", (e) => {
    e.stopPropagation();
    const wasHidden = els.recentPopover.classList.contains("hidden");
    closePopovers();
    if (wasHidden) els.recentPopover.classList.remove("hidden");
  });

  els.btnAppearance.addEventListener("click", (e) => {
    e.stopPropagation();
    const wasHidden = els.appearancePopover.classList.contains("hidden");
    closePopovers();
    if (wasHidden) els.appearancePopover.classList.remove("hidden");
  });

  els.btnClearRecent.addEventListener("click", () => postIpc({ cmd: "clear_recent" }));

  document.querySelectorAll("[data-theme-opt]").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.theme = btn.dataset.themeOpt;
      syncPrefs();
    });
  });
  document.querySelectorAll("[data-font-opt]").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.typography.font_family = btn.dataset.fontOpt;
      syncPrefs();
    });
  });
  document.querySelectorAll("[data-width-opt]").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.typography.reading_width = btn.dataset.widthOpt;
      syncPrefs();
    });
  });

  function adjustFontSize(delta) {
    state.typography.font_size = Math.max(13, Math.min(22, state.typography.font_size + delta));
    syncPrefs();
  }
  els.btnFontMinus.addEventListener("click", () => adjustFontSize(-1));
  els.btnFontPlus.addEventListener("click", () => adjustFontSize(1));
  els.chkPdfReading.addEventListener("change", () => {
    state.pdfReadingEnabled = els.chkPdfReading.checked;
    updatePdfEnabledCopy();
    if (!state.pdfReadingEnabled && state.mediaOpen && state.mediaKind === "pdf") {
      closeMediaPanel();
    }
    postIpc({ cmd: "set_pdf_reading", enabled: state.pdfReadingEnabled });
  });
  els.chkMediaViewing.addEventListener("change", () => {
    state.mediaViewingEnabled = els.chkMediaViewing.checked;
    updatePdfEnabledCopy();
    if (!state.mediaViewingEnabled && state.mediaOpen && state.mediaKind !== "pdf") {
      closeMediaPanel();
    }
    postIpc({ cmd: "set_media_viewing", enabled: state.mediaViewingEnabled });
  });
  els.chkAutoUpdate.addEventListener("change", () => {
    state.autoCheckUpdates = els.chkAutoUpdate.checked;
    postIpc({ cmd: "set_auto_update", enabled: state.autoCheckUpdates });
  });
  els.btnCheckUpdates.addEventListener("click", () => {
    els.btnCheckUpdates.disabled = true;
    els.btnCheckUpdates.textContent = "Checking...";
    postIpc({ cmd: "check_for_updates" });
  });
  els.btnUpdateBadge.addEventListener("click", () => {
    if (state.latestUpdateResult) {
      openUpdateModal(state.latestUpdateResult);
    } else {
      postIpc({ cmd: "check_for_updates" });
    }
  });

  els.btnToc.addEventListener("click", () => {
    state.tocVisible = !state.tocVisible;
    syncPrefs();
  });

  document.querySelectorAll(".seg-btn").forEach((btn) => {
    btn.addEventListener("click", () => setMode(btn.dataset.mode));
  });

  els.btnOpen.addEventListener("click", () => postIpc({ cmd: "open_file_dialog" }));
  els.btnCloseDoc.addEventListener("click", () => postIpc({ cmd: "close_document" }));
  els.btnOpenFolder.addEventListener("click", () => postIpc({ cmd: "open_folder_dialog" }));
  els.btnSidebarOpenFolder.addEventListener("click", () => postIpc({ cmd: "open_folder_dialog" }));
  els.btnRefreshFolder.addEventListener("click", () => postIpc({ cmd: "refresh_folder" }));
  els.btnCloseFolder.addEventListener("click", () => postIpc({ cmd: "close_folder" }));
  els.tabBtnOutline.addEventListener("click", () => setSidebarTab("outline"));
  els.tabBtnFiles.addEventListener("click", () => setSidebarTab("files"));
  els.folderFilterInput.addEventListener("input", () => renderFolderTree());
  els.btnWelcomeOpen.addEventListener("click", () => postIpc({ cmd: "open_file_dialog" }));
  els.btnWelcomeFolder.addEventListener("click", () => postIpc({ cmd: "open_folder_dialog" }));
  els.btnWelcomeNew.addEventListener("click", () => {
    teardownPdfViewer();
    state.docKind = "markdown";
    syncDocKindUi();
    els.editorTextarea.value = "# New Document\n\nWrite Markdown here and press `Ctrl+S` to save, or click **Export PDF**.\n";
    state.lastSavedRaw = "";
    state.currentFileStem = "Scratchpad";
    els.docTitleLabel.textContent = "Scratchpad.md";
    setDirty(true);
    setMode("split");
    postIpc({ cmd: "render_preview", content: els.editorTextarea.value });
  });

  els.btnSave.addEventListener("click", () => {
    if (state.docKind === "pdf") return;
    postIpc({ cmd: "save_file", content: els.editorTextarea.value });
  });

  els.btnFind.addEventListener("click", openFindBar);
  els.btnFindClose.addEventListener("click", closeFindBar);
  els.btnFindNext.addEventListener("click", () => stepFind(1));
  els.btnFindPrev.addEventListener("click", () => stepFind(-1));
  els.findInput.addEventListener("input", () => runFind(els.findInput.value, true));
  els.findInput.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      stepFind(e.shiftKey ? -1 : 1);
    } else if (e.key === "Escape") {
      closeFindBar();
    }
  });

  els.btnConflictReload.addEventListener("click", () => {
    els.conflictBanner.classList.add("hidden");
    postIpc({ cmd: "resolve_conflict", action: "reload" });
  });
  els.btnConflictKeep.addEventListener("click", () => {
    els.conflictBanner.classList.add("hidden");
    postIpc({ cmd: "resolve_conflict", action: "keep" });
  });

  /* Print Modal */
  function openPrintModal() {
    if (state.docKind === "pdf") {
      showToast("Export PDF is only available for Markdown documents.", "info");
      return;
    }
    if (!state.hasDoc && !els.editorTextarea.value.trim()) {
      showToast("Open or write a Markdown document first.", "error");
      return;
    }
    const p = state.printPresets;
    els.pdfPaperSize.value = p.paper_size;
    els.pdfOrientation.value = p.orientation;
    els.pdfMargins.value = p.margin_preset;
    els.pdfScale.value = p.scale;
    els.pdfHeaderFooter.checked = p.show_header_footer;
    els.pdfMatchTheme.checked = p.match_screen_theme;
    els.printModal.classList.remove("hidden");
  }

  function closePrintModal() {
    els.printModal.classList.add("hidden");
  }

  els.btnExportPdf.addEventListener("click", openPrintModal);
  els.btnClosePrintModal.addEventListener("click", closePrintModal);
  els.btnCancelPdf.addEventListener("click", closePrintModal);
  els.btnConfirmPdf.addEventListener("click", () => {
    state.printPresets = {
      paper_size: els.pdfPaperSize.value,
      orientation: els.pdfOrientation.value,
      margin_preset: els.pdfMargins.value,
      scale: els.pdfScale.value,
      show_header_footer: els.pdfHeaderFooter.checked,
      match_screen_theme: els.pdfMatchTheme.checked,
    };
    closePrintModal();
    postIpc({ cmd: "prepare_pdf_export", presets: state.printPresets });
  });

  /* Dirty Confirm Modal */
  els.btnDirtyCancel.addEventListener("click", () => {
    els.dirtyModal.classList.add("hidden");
    postIpc({ cmd: "close_confirm_result", action: "cancel", content: null });
  });
  els.btnDirtyDiscard.addEventListener("click", () => {
    els.dirtyModal.classList.add("hidden");
    postIpc({ cmd: "close_confirm_result", action: "discard", content: null });
  });
  els.btnDirtySave.addEventListener("click", () => {
    els.dirtyModal.classList.add("hidden");
    postIpc({ cmd: "close_confirm_result", action: "save", content: els.editorTextarea.value });
  });

  /* Update Info / What's New Modal */
  function formatBytes(bytes) {
    if (!bytes || bytes <= 0) return "";
    const mb = bytes / (1024 * 1024);
    if (mb >= 1) return `${mb.toFixed(1)} MB`;
    const kb = Math.max(1, Math.round(bytes / 1024));
    return `${kb} KB`;
  }

  function formatReleaseDate(isoStr) {
    if (!isoStr) return "";
    const d = new Date(isoStr);
    if (Number.isNaN(d.getTime())) return isoStr;
    return d.toLocaleDateString(undefined, { year: "numeric", month: "short", day: "numeric" });
  }

  function normalizeVer(v) {
    return (v || "").trim().replace(/^v/i, "");
  }

  function updateToolbarBadge(result) {
    const latestNorm = normalizeVer(result?.latest_version);
    const skippedNorm = normalizeVer(state.skippedVersion);
    const isSkipped = Boolean(latestNorm && skippedNorm && skippedNorm === latestNorm);

    if (result && result.update_available && latestNorm && !isSkipped) {
      els.updateBadgeText.textContent = `v${result.latest_version}`;
      els.btnUpdateBadge.title = `Update available: v${result.latest_version} — click to view release notes`;
      els.btnUpdateBadge.classList.remove("hidden");
    } else {
      els.btnUpdateBadge.classList.add("hidden");
    }
  }

  function openUpdateModal(result) {
    if (!result || !result.latest_version) return;
    closePopovers();
    state.latestUpdateResult = result;

    els.updateModalTitle.textContent = result.release_title || `What's New in v${result.latest_version}`;
    els.updatePrereleasePill.classList.toggle("hidden", !result.prerelease);
    els.updateCurrentVer.textContent = `v${result.current_version}`;
    els.updateLatestVer.textContent = `v${result.latest_version}`;
    els.updatePublishedAt.textContent = result.published_at
      ? `Released ${formatReleaseDate(result.published_at)}`
      : "";

    if (result.release_notes_html) {
      els.updateNotesBody.innerHTML = result.release_notes_html;
    } else {
      els.updateNotesBody.innerHTML = `<p class="update-notes-empty">No release notes provided for this version.</p>`;
    }

    const hasInst = Boolean(result.installer_asset && result.installer_asset.download_url);
    const hasPort = Boolean(result.portable_asset && result.portable_asset.download_url);
    const hasSums = Boolean(result.checksums_asset && result.checksums_asset.download_url);
    els.updateAssetsSection.classList.toggle("hidden", !hasInst && !hasPort && !hasSums);

    els.btnDownloadInstaller.classList.toggle("hidden", !hasInst);
    if (hasInst) {
      els.installerSizeLabel.textContent = formatBytes(result.installer_asset.size_bytes);
    }

    els.btnDownloadPortable.classList.toggle("hidden", !hasPort);
    if (hasPort) {
      els.portableSizeLabel.textContent = formatBytes(result.portable_asset.size_bytes);
    }

    els.btnDownloadChecksums.classList.toggle("hidden", !hasSums);
    if (hasSums) {
      els.checksumsSizeLabel.textContent = formatBytes(result.checksums_asset.size_bytes);
    }

    els.updateModal.classList.remove("hidden");
  }

  function closeUpdateModal() {
    els.updateModal.classList.add("hidden");
  }

  els.btnCloseUpdateModal.addEventListener("click", closeUpdateModal);
  els.btnCloseUpdateFooter.addEventListener("click", closeUpdateModal);
  els.updateModal.addEventListener("click", (e) => {
    if (e.target === els.updateModal) closeUpdateModal();
  });

  els.updateNotesBody.addEventListener("click", async (e) => {
    const copyBtn = e.target.closest(".copy-code-btn");
    if (copyBtn) {
      const codeEl = copyBtn.closest(".code-block-wrap")?.querySelector("pre code");
      if (codeEl) {
        try {
          await navigator.clipboard.writeText(codeEl.textContent || "");
          copyBtn.textContent = "Copied!";
          setTimeout(() => { copyBtn.textContent = "Copy"; }, 1400);
        } catch {
          showToast("Failed to copy to clipboard", "error");
        }
      }
      return;
    }

    const clickedImg = e.target.closest("img");
    if (clickedImg) {
      const parentLink = clickedImg.closest("a");
      const linkHref = parentLink ? (parentLink.getAttribute("href") || "").trim() : "";
      const isLocalImageLink =
        parentLink &&
        getMediaKindFromPath(linkHref) === "image" &&
        !/^(https?|mailto|tel):/i.test(linkHref);
      if (!parentLink || (!isLocalImageLink && getMediaKindFromPath(linkHref) === "image")) {
        e.preventDefault();
        if (state.mediaViewingEnabled) {
          openInlineImageInMediaPanel(clickedImg);
        }
        return;
      }
    }

    const link = e.target.closest("a");
    if (!link) return;
    const href = (link.getAttribute("href") || "").trim();
    e.preventDefault();
    if (/^https?:\/\//i.test(href)) {
      postIpc({ cmd: "open_external_url", url: href });
    } else if (href.startsWith("#") && href.length > 1) {
      const rawId = href.slice(1);
      let decoded = rawId;
      try {
        decoded = decodeURIComponent(rawId);
      } catch {
        // Keep rawId
      }
      const target =
        els.updateNotesBody.querySelector(`[id="${CSS.escape(decoded)}"]`) ||
        els.updateNotesBody.querySelector(`[id="${CSS.escape(rawId)}"]`);
      if (target) target.scrollIntoView({ behavior: "smooth", block: "start" });
    }
  });

  els.btnDownloadInstaller.addEventListener("click", () => {
    const url = state.latestUpdateResult?.installer_asset?.download_url;
    if (url) postIpc({ cmd: "open_external_url", url });
  });

  els.btnDownloadPortable.addEventListener("click", () => {
    const url = state.latestUpdateResult?.portable_asset?.download_url;
    if (url) postIpc({ cmd: "open_external_url", url });
  });

  els.btnDownloadChecksums.addEventListener("click", () => {
    const url = state.latestUpdateResult?.checksums_asset?.download_url;
    if (url) postIpc({ cmd: "open_external_url", url });
  });

  els.btnOpenReleasePage.addEventListener("click", () => {
    const url = state.latestUpdateResult?.release_url;
    if (url) postIpc({ cmd: "open_external_url", url });
  });

  els.btnSkipUpdate.addEventListener("click", () => {
    const ver = state.latestUpdateResult?.latest_version;
    if (ver) {
      state.skippedVersion = ver;
      postIpc({ cmd: "skip_update_version", version: ver });
      updateToolbarBadge(state.latestUpdateResult);
      closeUpdateModal();
      showToast(`Skipped update v${ver}.`, "info");
    }
  });

  /* Windows Integration Onboarding & Settings Modal */
  function formatExecutionModeLabel(mode) {
    if (mode === "installed") return "Installed";
    if (mode === "dev") return "Dev Build";
    return "Portable";
  }

  function applyOwnerPill(el, ownerStatus) {
    el.classList.remove("status-ok", "status-warn", "status-muted");
    if (ownerStatus === "active") {
      el.textContent = "Active";
      el.classList.add("status-ok");
    } else if (ownerStatus === "other_path") {
      el.textContent = "Other Path";
      el.classList.add("status-warn");
    } else {
      el.textContent = "Not Set";
      el.classList.add("status-muted");
    }
  }

  function updateIntegrationBadge(status) {
    if (!status) return;
    state.integrationStatus = status;
    applyOwnerPill(els.integrationStatusPill, status.owner_status);
    els.integrationModeHint.textContent = formatExecutionModeLabel(status.execution_mode);
  }

  function populateIntegrationModal(status, syncCheckboxes, preselectRecommended = false) {
    if (!status) return;
    const modeLabel = formatExecutionModeLabel(status.execution_mode);
    els.intModalModeBadge.textContent = modeLabel;
    applyOwnerPill(els.intModalStatusPill, status.owner_status);

    els.intCurrentExePath.textContent = status.current_exe || "";
    els.intCurrentExePath.title = status.current_exe || "";

    if (status.owner_status === "other_path" && status.registered_exe) {
      els.intRegisteredExePath.textContent = status.registered_exe;
      els.intRegisteredExePath.title = status.registered_exe;
      els.intOtherPathRow.classList.remove("hidden");
    } else {
      els.intOtherPathRow.classList.add("hidden");
      els.intRegisteredExePath.textContent = "";
    }

    if (status.user_choice_locked_to_other) {
      const ownerName = status.user_choice_app_name
        ? `${status.user_choice_app_name} (${status.user_choice_prog_id})`
        : (status.user_choice_prog_id || "another app");
      els.intUserChoiceOwner.textContent = ownerName;
      els.intUserChoiceAlert.classList.remove("hidden");
    } else {
      els.intUserChoiceAlert.classList.add("hidden");
    }

    const win11 = status.win11_menu || {};
    const win11Supported = Boolean(win11.supported_os && win11.bundle_present);
    const canToggleWin11 = win11Supported || Boolean(win11.installed_for_current);
    els.chkIntWin11Menu.disabled = !canToggleWin11;
    els.intWin11Card.classList.toggle("is-disabled", !canToggleWin11);

    if (!win11Supported) {
      els.intWin11Desc.textContent = win11.reason || "Unavailable for this executable.";
    } else {
      els.intWin11Desc.textContent =
        "Uses the companion Sparse MSIX bundle beside this app. Shows a one-time UAC prompt to trust the local signing certificate.";
    }

    if (syncCheckboxes) {
      if (preselectRecommended && status.owner_status === "not_set") {
        els.chkIntDefaultMd.checked = true;
        els.chkIntOpenWithFolder.checked = true;
        els.chkIntWin11Menu.checked = false;
      } else {
        els.chkIntDefaultMd.checked = Boolean(status.default_md_enabled);
        els.chkIntOpenWithFolder.checked = Boolean(status.open_with_folder_enabled);
        els.chkIntWin11Menu.checked = Boolean(win11.installed_for_current);
      }
    }
  }

  function setIntegrationBusy(busy, action = "") {
    state.integrationBusy = busy;
    els.btnIntApply.disabled = busy;
    els.btnIntUnregisterAll.disabled = busy;
    els.btnIntClose.disabled = busy;
    els.btnCloseIntModal.disabled = busy;
    els.btnIntApply.textContent = busy && action === "apply" ? "Applying..." : "Apply";
    els.btnIntUnregisterAll.textContent =
      busy && action === "unregister" ? "Removing..." : "Unregister All";
  }

  function closeFirstRunIntegrationModal(permanent) {
    if (els.firstRunIntegrationModal.classList.contains("hidden")) return;
    els.firstRunIntegrationModal.classList.add("hidden");
    postIpc({ cmd: "dismiss_integration_prompt", permanent: Boolean(permanent) });
  }

  function openIntegrationModal(preselectRecommended = false) {
    closePopovers();
    state.syncIntCheckboxesOnStatus = !preselectRecommended;
    if (state.integrationStatus) {
      populateIntegrationModal(state.integrationStatus, true, preselectRecommended);
    }
    els.integrationModal.classList.remove("hidden");
    if (!preselectRecommended) {
      postIpc({ cmd: "get_integration_status" });
    }
  }

  function closeIntegrationModal() {
    if (state.integrationBusy) return;
    els.integrationModal.classList.add("hidden");
  }

  els.btnManageIntegration.addEventListener("click", () => openIntegrationModal(false));
  els.btnCloseFirstRunInt.addEventListener("click", () => closeFirstRunIntegrationModal(false));
  els.btnFirstRunLater.addEventListener("click", () => closeFirstRunIntegrationModal(false));
  els.btnFirstRunDontAsk.addEventListener("click", () => closeFirstRunIntegrationModal(true));
  els.btnFirstRunSetup.addEventListener("click", () => {
    els.firstRunIntegrationModal.classList.add("hidden");
    openIntegrationModal(true);
  });
  els.firstRunIntegrationModal.addEventListener("click", (e) => {
    if (e.target === els.firstRunIntegrationModal) closeFirstRunIntegrationModal(false);
  });

  els.btnCloseIntModal.addEventListener("click", closeIntegrationModal);
  els.btnIntClose.addEventListener("click", closeIntegrationModal);
  els.integrationModal.addEventListener("click", (e) => {
    if (e.target === els.integrationModal) closeIntegrationModal();
  });
  els.btnOpenDefaultApps.addEventListener("click", () => {
    postIpc({ cmd: "open_default_apps_settings" });
  });
  els.btnIntApply.addEventListener("click", () => {
    if (state.integrationBusy) return;
    setIntegrationBusy(true, "apply");
    postIpc({
      cmd: "apply_integration",
      default_md: els.chkIntDefaultMd.checked,
      open_with_and_folder: els.chkIntOpenWithFolder.checked,
      win11_menu: els.chkIntWin11Menu.checked,
    });
  });
  els.btnIntUnregisterAll.addEventListener("click", () => {
    if (state.integrationBusy) return;
    setIntegrationBusy(true, "unregister");
    postIpc({ cmd: "unregister_all_integration" });
  });
  window.addEventListener("focus", () => {
    if (!els.integrationModal.classList.contains("hidden") && !state.integrationBusy) {
      state.syncIntCheckboxesOnStatus = false;
      postIpc({ cmd: "get_integration_status" });
    }
  });

  /* Pre-PDF DOM Preparation & Restore */
  let savedPrintThemeRestore = false;
  async function beginPdfPrep(msg) {
    const presets = msg.presets;
    closeFindBar();
    savedPrintThemeRestore = false;

    const exportTitle = state.resolvedDocTitle && state.resolvedDocTitle !== "MD Reader"
      ? state.resolvedDocTitle
      : (msg.fallback_title || "Untitled Markdown");
    document.title = exportTitle;

    if (presets.match_screen_theme) {
      document.body.setAttribute("data-print-theme", "match");
    } else {
      document.body.removeAttribute("data-print-theme");
      if (state.resolvedTheme === "dark" && window.mermaid) {
        savedPrintThemeRestore = true;
        await rerenderMermaidForTheme("default").catch(() => {});
      }
    }

    if (document.fonts && document.fonts.ready) {
      await document.fonts.ready;
    }

    const imgs = Array.from(els.markdownBody.querySelectorAll("img"));
    await Promise.all(
      imgs.map((img) => {
        if (img.complete) return Promise.resolve();
        return new Promise((res) => {
          img.addEventListener("load", res, { once: true });
          img.addEventListener("error", res, { once: true });
          setTimeout(res, 1500);
        });
      })
    );

    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
    postIpc({ cmd: "execute_pdf_export", doc_title: exportTitle });
  }

  async function finishPdfPrep(payload) {
    document.body.removeAttribute("data-print-theme");
    if (savedPrintThemeRestore && window.mermaid) {
      savedPrintThemeRestore = false;
      const screenTheme = state.resolvedTheme === "dark" ? "dark" : "default";
      await rerenderMermaidForTheme(screenTheme).catch(() => {});
    }

    if (payload.ok) {
      showToast("PDF exported cleanly.", "success", [
        { label: "Open PDF", onClick: () => postIpc({ cmd: "open_native_file", path: payload.path }) },
        { label: "Show Folder", onClick: () => postIpc({ cmd: "reveal_in_folder", path: payload.path }) },
      ]);
    } else {
      showToast(payload.error || "PDF export failed.", "error");
    }
  }

  /* Toasts */
  function showToast(message, kind = "info", actions = []) {
    const toast = document.createElement("div");
    toast.className = `toast ${kind}`;
    const span = document.createElement("span");
    span.textContent = message;
    toast.appendChild(span);

    if (actions.length) {
      const actWrap = document.createElement("div");
      actWrap.className = "toast-actions";
      actions.forEach((a) => {
        const b = document.createElement("button");
        b.type = "button";
        b.className = "btn btn-sm btn-ghost";
        b.textContent = a.label;
        b.addEventListener("click", () => {
          toast.remove();
          a.onClick();
        });
        actWrap.appendChild(b);
      });
      toast.appendChild(actWrap);
    }

    els.toastHost.appendChild(toast);
    setTimeout(() => {
      toast.remove();
    }, actions.length ? 6500 : 2800);
  }

  /* Global Keyboard Shortcuts */
  window.addEventListener("keydown", (e) => {
    if (!e.ctrlKey && !e.metaKey) {
      if (e.key === "Escape") {
        const hadFind = !els.findBar.classList.contains("hidden");
        const hadModal =
          !els.printModal.classList.contains("hidden") ||
          !els.updateModal.classList.contains("hidden") ||
          !els.firstRunIntegrationModal.classList.contains("hidden") ||
          !els.integrationModal.classList.contains("hidden");
        closePopovers();
        closePrintModal();
        closeUpdateModal();
        closeFirstRunIntegrationModal(false);
        closeIntegrationModal();
        if (hadFind) closeFindBar();
        if (!hadModal && !hadFind && state.mediaOpen) {
          closeMediaPanel();
        }
      }
      return;
    }

    const key = e.key.toLowerCase();
    if (key === "o") {
      e.preventDefault();
      if (e.shiftKey) {
        postIpc({ cmd: "open_folder_dialog" });
      } else {
        postIpc({ cmd: "open_file_dialog" });
      }
    } else if (key === "s") {
      e.preventDefault();
      if (state.docKind === "pdf") return;
      if (state.hasDoc || els.editorTextarea.value.length > 0) {
        if (e.shiftKey) {
          postIpc({ cmd: "save_file_as", content: els.editorTextarea.value });
        } else {
          postIpc({ cmd: "save_file", content: els.editorTextarea.value });
        }
      }
    } else if (key === "w") {
      if (state.hasDoc || state.isDirty) {
        e.preventDefault();
        postIpc({ cmd: "close_document" });
      }
    } else if (key === "e") {
      e.preventDefault();
      if (state.docKind === "pdf") return;
      setMode(state.mode === "read" ? "split" : "read");
    } else if (key === "p") {
      e.preventDefault();
      if (state.docKind === "pdf") return;
      openPrintModal();
    } else if (key === "f") {
      e.preventDefault();
      if (state.docKind === "pdf") return;
      openFindBar();
    } else if (e.key === "\\") {
      e.preventDefault();
      state.tocVisible = !state.tocVisible;
      syncPrefs();
    } else if (e.key === "=" || e.key === "+") {
      e.preventDefault();
      adjustFontSize(1);
    } else if (e.key === "-") {
      e.preventDefault();
      adjustFontSize(-1);
    }
  });

  /* Rust -> JS Receiver (serialized async queue to prevent race conditions) */
  let receiveQueue = Promise.resolve();
  window.__appReceive = (msg) => {
    receiveQueue = receiveQueue
      .then(() => handleAppMessage(msg))
      .catch((err) => console.error("UI message error:", err));
  };

  async function handleAppMessage(msg) {
    switch (msg.type) {
      case "init_state": {
        const s = msg.state;
        if (msg.app_version) {
          els.appVersionLabel.textContent = `v${msg.app_version}`;
        }
        state.theme = s.theme || "system";
        state.typography = s.typography || state.typography;
        state.tocVisible = s.toc_visible !== false;
        state.sidebarWidth = clampSidebarWidth(s.sidebar_width || 245);
        state.mediaPanelWidth = clampMediaPanelWidth(s.media_panel_width || 380);
        state.printPresets = s.print_presets || state.printPresets;
        state.autoCheckUpdates = s.auto_check_updates !== false;
        state.pdfReadingEnabled = s.pdf_reading_enabled !== false;
        state.mediaViewingEnabled = s.media_viewing_enabled !== false;
        state.skippedVersion = s.skipped_version || null;
        els.chkAutoUpdate.checked = state.autoCheckUpdates;
        updatePdfEnabledCopy();
        applyPrefsToDom();
        syncDocKindUi();
        renderRecentLists(s.recent_files || [], s.recent_folders || []);
        break;
      }
      case "doc_loaded": {
        state.currentFilePath = msg.path;
        state.currentFileStem = stripExtension(msg.file_name);
        state.docKind = "markdown";
        els.conflictBanner.classList.add("hidden");
        els.docTitleLabel.textContent = msg.file_name;
        els.docTitleLabel.title = msg.path;
        els.livePill.classList.remove("hidden");
        els.editorTextarea.value = msg.raw;
        state.lastSavedRaw = msg.raw;
        setDirty(false);
        await applyRenderedContent(msg, false);
        if (state.folderTree) renderFolderTree();
        break;
      }
      case "pdf_loaded": {
        state.currentFilePath = msg.path;
        state.currentFileStem = stripExtension(msg.file_name);
        state.resolvedDocTitle = state.currentFileStem || msg.file_name;
        els.conflictBanner.classList.add("hidden");
        els.docTitleLabel.textContent = msg.file_name;
        els.docTitleLabel.title = msg.path;
        els.livePill.classList.remove("hidden");
        document.title = msg.file_name;
        showPdfShell(msg.url);
        if (
          state.mediaOpen &&
          state.mediaKind === "pdf" &&
          state.mediaPath &&
          state.mediaPath.toLowerCase() === msg.path.toLowerCase()
        ) {
          closeMediaPanel();
        }
        if (state.folderTree) renderFolderTree();
        break;
      }
      case "pdf_reloaded": {
        if (state.docKind === "pdf") {
          mountPdfIframe(msg.url);
          showToast("Reloaded updated PDF from disk.");
        }
        break;
      }
      case "media_loaded": {
        openMediaPanel({
          kind: msg.kind,
          url: msg.url,
          fileName: msg.file_name,
          path: msg.path,
        });
        break;
      }
      case "pdf_blocked_disabled": {
        showToast("PDF reading is turned off in Settings.", "info", [
          {
            label: "Enable & Open",
            onClick: () =>
              postIpc({
                cmd: "enable_pdf_and_open",
                path: msg.path,
                fragment: msg.fragment || null,
                in_side_panel: Boolean(msg.in_side_panel),
              }),
          },
          {
            label: "Open Externally",
            onClick: () => postIpc({ cmd: "open_native_file", path: msg.path }),
          },
        ]);
        break;
      }
      case "pdf_reading_changed": {
        state.pdfReadingEnabled = Boolean(msg.enabled);
        updatePdfEnabledCopy();
        if (!state.pdfReadingEnabled && state.mediaOpen && state.mediaKind === "pdf") {
          closeMediaPanel();
        }
        break;
      }
      case "media_blocked_disabled": {
        showToast("Media viewing is turned off in Settings.", "info", [
          {
            label: "Enable & Open",
            onClick: () =>
              postIpc({
                cmd: "enable_media_and_open",
                path: msg.path,
                fragment: msg.fragment || null,
              }),
          },
          {
            label: "Open Externally",
            onClick: () => postIpc({ cmd: "open_native_file", path: msg.path }),
          },
        ]);
        break;
      }
      case "media_viewing_changed": {
        state.mediaViewingEnabled = Boolean(msg.enabled);
        updatePdfEnabledCopy();
        if (!state.mediaViewingEnabled && state.mediaOpen && state.mediaKind !== "pdf") {
          closeMediaPanel();
        }
        break;
      }
      case "toc_visibility_changed": {
        state.tocVisible = Boolean(msg.visible);
        applyPrefsToDom();
        break;
      }
      case "doc_closed": {
        showWelcomeShell();
        break;
      }
      case "scroll_to_anchor": {
        scrollToAnchorId(msg.id);
        break;
      }
      case "preview_rendered": {
        await applyRenderedContent(msg, true);
        break;
      }
      case "external_reload": {
        els.conflictBanner.classList.add("hidden");
        els.editorTextarea.value = msg.raw;
        state.lastSavedRaw = msg.raw;
        setDirty(false);
        await applyRenderedContent(msg, true);
        showToast("Reloaded updated file from disk.");
        break;
      }
      case "conflict_detected": {
        els.conflictBanner.classList.remove("hidden");
        break;
      }
      case "file_saved": {
        if (previewTimer) {
          clearTimeout(previewTimer);
          previewTimer = null;
          postIpc({ cmd: "render_preview", content: els.editorTextarea.value });
        }
        state.currentFilePath = msg.path;
        state.currentFileStem = stripExtension(msg.file_name);
        els.docTitleLabel.textContent = msg.file_name;
        els.docTitleLabel.title = msg.path;
        els.livePill.classList.remove("hidden");
        state.lastSavedRaw = els.editorTextarea.value;
        setDirty(false);
        if (state.folderTree) renderFolderTree();
        showToast(`Saved ${msg.file_name}`, "success");
        break;
      }
      case "recent_updated": {
        renderRecentLists(msg.recent_files || [], msg.recent_folders || []);
        break;
      }
      case "folder_loaded": {
        const isNewRoot = !state.folderTree || state.folderTree.path !== msg.root_path;
        state.folderTree = msg.tree;
        if (isNewRoot) {
          state.folderExpanded.clear();
          expandDefaultFolderLevel(msg.tree);
        }
        els.folderRootLabel.textContent = msg.root_name;
        els.folderRootLabel.title = msg.root_path;
        els.filesCountBadge.textContent = String(msg.total_files || 0);
        els.filesCountBadge.classList.remove("hidden");
        if (msg.switch_tab) {
          state.tocVisible = true;
          applyPrefsToDom();
          setSidebarTab("files");
        }
        renderFolderTree();
        break;
      }
      case "folder_closed": {
        state.folderTree = null;
        state.folderExpanded.clear();
        renderFolderTree();
        setSidebarTab("outline");
        break;
      }
      case "begin_pdf_prep": {
        await beginPdfPrep(msg);
        break;
      }
      case "pdf_finished": {
        await finishPdfPrep(msg);
        break;
      }
      case "confirm_close": {
        els.dirtyModal.classList.remove("hidden");
        break;
      }
      case "update_result": {
        els.btnCheckUpdates.disabled = false;
        els.btnCheckUpdates.textContent = "Check Updates";
        const r = msg.result;
        if (r.error) {
          if (r.is_manual) {
            showToast(r.error, "info");
          }
          break;
        }
        state.latestUpdateResult = r;
        updateToolbarBadge(r);
        if (r.update_available && r.latest_version) {
          if (r.is_manual) {
            openUpdateModal(r);
          }
        } else if (r.is_manual) {
          showToast(`You are on the latest version (v${r.current_version}).`, "success");
        }
        break;
      }
      case "integration_status": {
        updateIntegrationBadge(msg.status);
        const modalOpen = !els.integrationModal.classList.contains("hidden");
        const syncBoxes = !modalOpen || state.syncIntCheckboxesOnStatus;
        state.syncIntCheckboxesOnStatus = false;
        populateIntegrationModal(msg.status, syncBoxes, false);
        break;
      }
      case "show_first_run_integration_prompt": {
        updateIntegrationBadge(msg.status);
        els.firstRunIntegrationModal.classList.remove("hidden");
        break;
      }
      case "integration_op_result": {
        setIntegrationBusy(false);
        const res = msg.result;
        if (res && res.status) {
          updateIntegrationBadge(res.status);
          populateIntegrationModal(res.status, true, false);
        }
        if (res && res.ok) {
          showToast(res.message || "Windows integration updated.", "success");
        } else {
          showToast((res && (res.error || res.message)) || "Failed to update Windows integration.", "error");
        }
        break;
      }
      case "toast": {
        showToast(msg.message, msg.kind || "info");
        break;
      }
    }
  };

  postIpc({ cmd: "ready" });
})();
