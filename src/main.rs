#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_state;
mod events;
mod folder;
mod markdown;
mod pdf;
mod protocol;
mod shell_assoc;
mod update;
mod watcher;

use crate::app_state::{
    AppState, PrintPresets, ThemeMode, TypographyPrefs, WindowBounds, app_data_dir,
    clean_canonical_path,
};
use crate::events::{AppEvent, PdfShortcut};
use crate::folder::FolderNode;
use crate::markdown::{FrontmatterField, TocEntry};
use crate::shell_assoc::{IntegrationApplyRequest, IntegrationOpResult, IntegrationStatus};
use crate::update::UpdateCheckResult;
use crate::watcher::FileWatcher;
use percent_encoding::percent_decode_str;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::{Icon, Window, WindowBuilder};
use wry::{DragDropEvent, WebContext, WebView, WebViewBuilder};

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum IpcCommand {
    Ready,
    OpenFileDialog,
    OpenFolderDialog,
    OpenPath {
        path: String,
    },
    OpenMedia {
        path: String,
    },
    CloseMedia,
    OpenFolderPath {
        path: String,
    },
    RefreshFolder,
    CloseFolder,
    CloseDocument,
    SaveFile {
        content: String,
    },
    SaveFileAs {
        content: String,
    },
    RenderPreview {
        content: String,
    },
    SetDirty {
        dirty: bool,
    },
    SetPrefs {
        theme: ThemeMode,
        typography: TypographyPrefs,
        toc_visible: bool,
        #[serde(default)]
        sidebar_width: Option<u16>,
        #[serde(default)]
        media_panel_width: Option<u16>,
    },
    ClearRecent,
    RemoveRecent {
        path: String,
    },
    ResolveConflict {
        action: String,
    },
    PreparePdfExport {
        presets: PrintPresets,
    },
    ExecutePdfExport {
        doc_title: Option<String>,
    },
    OpenExternalUrl {
        url: String,
    },
    OpenLink {
        href: String,
    },
    OpenNativeFile {
        path: String,
    },
    RevealInFolder {
        path: String,
    },
    CheckForUpdates,
    SetAutoUpdate {
        enabled: bool,
    },
    SetPdfReading {
        enabled: bool,
    },
    EnablePdfAndOpen {
        path: String,
        #[serde(default)]
        fragment: Option<String>,
        #[serde(default)]
        in_side_panel: bool,
    },
    SetMediaViewing {
        enabled: bool,
    },
    EnableMediaAndOpen {
        path: String,
        #[serde(default)]
        fragment: Option<String>,
    },
    SkipUpdateVersion {
        version: Option<String>,
    },
    GetIntegrationStatus,
    ApplyIntegration {
        default_md: bool,
        open_with_and_folder: bool,
        win11_menu: bool,
    },
    UnregisterAllIntegration,
    DismissIntegrationPrompt {
        permanent: bool,
    },
    OpenDefaultAppsSettings,
    CloseConfirmResult {
        action: String,
        content: Option<String>,
    },
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum UiMessage<'a> {
    InitState {
        state: &'a AppState,
        app_version: &'a str,
    },
    DocLoaded {
        path: String,
        file_name: String,
        raw: &'a str,
        html: &'a str,
        toc: &'a [TocEntry],
        frontmatter: &'a [FrontmatterField],
        has_math: bool,
        has_mermaid: bool,
    },
    PdfLoaded {
        path: String,
        file_name: String,
        url: String,
    },
    MediaLoaded {
        path: String,
        file_name: String,
        kind: &'static str,
        url: String,
    },
    PdfReloaded {
        url: String,
    },
    PdfBlockedDisabled {
        path: String,
        fragment: Option<String>,
        in_side_panel: bool,
    },
    PdfReadingChanged {
        enabled: bool,
    },
    MediaBlockedDisabled {
        path: String,
        fragment: Option<String>,
    },
    MediaViewingChanged {
        enabled: bool,
    },
    TocVisibilityChanged {
        visible: bool,
    },
    PreviewRendered {
        html: &'a str,
        toc: &'a [TocEntry],
        frontmatter: &'a [FrontmatterField],
        has_math: bool,
        has_mermaid: bool,
    },
    ExternalReload {
        raw: &'a str,
        html: &'a str,
        toc: &'a [TocEntry],
        frontmatter: &'a [FrontmatterField],
        has_math: bool,
        has_mermaid: bool,
    },
    ConflictDetected,
    FileSaved {
        path: String,
        file_name: String,
    },
    RecentUpdated {
        recent_files: &'a [String],
        recent_folders: &'a [String],
    },
    FolderLoaded {
        root_path: String,
        root_name: String,
        tree: &'a FolderNode,
        total_files: usize,
        switch_tab: bool,
    },
    FolderClosed,
    DocClosed,
    ScrollToAnchor {
        id: String,
    },
    BeginPdfPrep {
        presets: &'a PrintPresets,
        fallback_title: &'a str,
    },
    PdfFinished {
        ok: bool,
        path: String,
        error: Option<String>,
    },
    ConfirmClose,
    UpdateResult {
        result: &'a UpdateCheckResult,
    },
    IntegrationStatus {
        status: &'a IntegrationStatus,
    },
    ShowFirstRunIntegrationPrompt {
        status: &'a IntegrationStatus,
    },
    IntegrationOpResult {
        result: &'a IntegrationOpResult,
    },
    Toast {
        message: String,
        kind: &'static str,
    },
}

enum PendingAction {
    Close,
    CloseDoc,
    OpenDialog,
    OpenPath {
        path: PathBuf,
        fragment: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum DocKind {
    #[default]
    None,
    Markdown,
    Pdf,
}

struct Controller {
    state: AppState,
    current_file: Option<PathBuf>,
    current_doc_kind: DocKind,
    current_folder: Option<PathBuf>,
    last_folder_paths: Vec<PathBuf>,
    last_disk_bytes: Vec<u8>,
    doc_title: String,
    is_dirty: bool,
    pending_external: Option<Vec<u8>>,
    pending_pdf_path: Option<PathBuf>,
    pending_action: Option<PendingAction>,
    cli_initial_file: Option<PathBuf>,
    had_cli_initial_target: bool,
    headless_export_dest: Option<PathBuf>,
    allowed_images: Arc<RwLock<HashSet<PathBuf>>>,
    allowed_pdfs: Arc<RwLock<HashSet<PathBuf>>>,
    allowed_media: Arc<RwLock<HashSet<PathBuf>>>,
    side_panel_pdf: Option<PathBuf>,
    pdf_doc_active: Arc<AtomicBool>,
    pdf_load_seq: u64,
    media_load_seq: u64,
    watcher: FileWatcher,
    proxy: EventLoopProxy<AppEvent>,
}

impl Controller {
    fn new(
        cli_initial_file: Option<PathBuf>,
        headless_export_dest: Option<PathBuf>,
        allowed_images: Arc<RwLock<HashSet<PathBuf>>>,
        allowed_pdfs: Arc<RwLock<HashSet<PathBuf>>>,
        allowed_media: Arc<RwLock<HashSet<PathBuf>>>,
        pdf_doc_active: Arc<AtomicBool>,
        proxy: EventLoopProxy<AppEvent>,
    ) -> Self {
        let mut state = AppState::load();
        state.recent_files.retain(|p| Path::new(p).exists());
        state.recent_folders.retain(|p| Path::new(p).is_dir());
        let had_cli_initial_target = cli_initial_file.is_some();
        Self {
            state,
            current_file: None,
            current_doc_kind: DocKind::None,
            current_folder: None,
            last_folder_paths: Vec::new(),
            last_disk_bytes: Vec::new(),
            doc_title: "Untitled".to_string(),
            is_dirty: false,
            pending_external: None,
            pending_pdf_path: None,
            pending_action: None,
            cli_initial_file,
            had_cli_initial_target,
            headless_export_dest,
            allowed_images,
            allowed_pdfs,
            allowed_media,
            side_panel_pdf: None,
            pdf_doc_active,
            pdf_load_seq: 0,
            media_load_seq: 0,
            watcher: FileWatcher::new(proxy.clone()),
            proxy,
        }
    }

    fn set_doc_kind(&mut self, kind: DocKind) {
        self.current_doc_kind = kind;
        self.pdf_doc_active
            .store(kind == DocKind::Pdf, Ordering::Relaxed);
    }

    fn send_ui(&self, webview: &WebView, msg: &UiMessage<'_>) {
        if let Ok(json) = serde_json::to_string(msg) {
            let script = format!("window.__appReceive && window.__appReceive({json});");
            let _ = webview.evaluate_script(&script);
        }
    }

    fn update_title(&self, window: &Window) {
        let dirty_mark = if self.is_dirty { "• " } else { "" };
        if let Some(path) = &self.current_file {
            let name = path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("Document");
            window.set_title(&format!("{dirty_mark}{name} — MD Reader"));
        } else {
            window.set_title(&format!("{dirty_mark}MD Reader"));
        }
    }

    fn open_file(
        &mut self,
        path: &Path,
        fragment: Option<&str>,
        window: &Window,
        webview: &WebView,
    ) {
        let clean = clean_canonical_path(path);
        if let Some(kind) = folder::media_kind(&clean) {
            if !self.state.media_viewing_enabled {
                self.send_ui(
                    webview,
                    &UiMessage::MediaBlockedDisabled {
                        path: clean.to_string_lossy().into_owned(),
                        fragment: fragment.map(str::to_string),
                    },
                );
                return;
            }
            self.open_media_file(&clean, kind, fragment, webview);
            return;
        }
        if folder::is_pdf_file(&clean) {
            if !self.state.pdf_reading_enabled {
                self.send_ui(
                    webview,
                    &UiMessage::PdfBlockedDisabled {
                        path: clean.to_string_lossy().into_owned(),
                        fragment: fragment.map(str::to_string),
                        in_side_panel: false,
                    },
                );
                return;
            }
            self.open_pdf_file(&clean, fragment, window, webview);
            return;
        }

        let bytes = match fs::read(&clean) {
            Ok(b) => b,
            Err(err) => {
                self.send_ui(
                    webview,
                    &UiMessage::Toast {
                        message: format!("Failed to open file: {err}"),
                        kind: "error",
                    },
                );
                return;
            }
        };

        let raw = String::from_utf8_lossy(&bytes).into_owned();
        let doc_dir = clean.parent();
        let rendered = markdown::render_markdown(&raw, doc_dir);

        if let Ok(mut guard) = self.allowed_images.write() {
            *guard = rendered.local_images;
        }
        if let Ok(mut guard) = self.allowed_pdfs.write() {
            guard.clear();
            if let Some(side_pdf) = &self.side_panel_pdf {
                guard.insert(side_pdf.clone());
            }
        }

        let file_name = clean
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Document")
            .to_string();

        self.current_file = Some(clean.clone());
        self.set_doc_kind(DocKind::Markdown);
        self.last_disk_bytes = bytes;
        self.doc_title = clean
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Document")
            .to_string();
        self.is_dirty = false;
        self.pending_external = None;

        self.state.add_recent_file(&clean);
        self.state.save();
        self.watcher.watch_file(&clean);
        self.update_title(window);

        self.send_ui(
            webview,
            &UiMessage::DocLoaded {
                path: clean.to_string_lossy().into_owned(),
                file_name,
                raw: &raw,
                html: &rendered.html,
                toc: &rendered.toc,
                frontmatter: &rendered.frontmatter,
                has_math: rendered.has_math,
                has_mermaid: rendered.has_mermaid,
            },
        );
        if let Some(id) = fragment {
            self.send_ui(webview, &UiMessage::ScrollToAnchor { id: id.to_string() });
        }
        self.send_ui(
            webview,
            &UiMessage::RecentUpdated {
                recent_files: &self.state.recent_files,
                recent_folders: &self.state.recent_folders,
            },
        );
    }

    fn open_pdf_file(
        &mut self,
        clean: &Path,
        fragment: Option<&str>,
        window: &Window,
        webview: &WebView,
    ) {
        let bytes = match fs::read(clean) {
            Ok(b) => b,
            Err(err) => {
                self.send_ui(
                    webview,
                    &UiMessage::Toast {
                        message: format!("Failed to open PDF: {err}"),
                        kind: "error",
                    },
                );
                return;
            }
        };

        if let Ok(mut guard) = self.allowed_images.write() {
            guard.clear();
        }
        if let Ok(mut guard) = self.allowed_pdfs.write() {
            guard.clear();
            guard.insert(clean.to_path_buf());
            if let Some(side_pdf) = &self.side_panel_pdf {
                guard.insert(side_pdf.clone());
            }
        }

        let file_name = clean
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Document.pdf")
            .to_string();

        self.current_file = Some(clean.to_path_buf());
        self.set_doc_kind(DocKind::Pdf);
        self.last_disk_bytes = bytes;
        self.doc_title = clean
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Document")
            .to_string();
        self.is_dirty = false;
        self.pending_external = None;
        self.pdf_load_seq = self.pdf_load_seq.wrapping_add(1);

        self.state.add_recent_file(clean);
        self.state.save();
        self.watcher.watch_file(clean);
        self.update_title(window);

        let url = protocol::build_local_pdf_url(clean, self.pdf_load_seq, fragment);
        self.send_ui(
            webview,
            &UiMessage::PdfLoaded {
                path: clean.to_string_lossy().into_owned(),
                file_name,
                url,
            },
        );
        self.send_ui(
            webview,
            &UiMessage::RecentUpdated {
                recent_files: &self.state.recent_files,
                recent_folders: &self.state.recent_folders,
            },
        );
    }

    fn open_pdf_in_side_panel(&mut self, clean: &Path, fragment: Option<&str>, webview: &WebView) {
        if !clean.is_file() {
            self.send_ui(
                webview,
                &UiMessage::Toast {
                    message: format!("PDF file not found: {}", clean.display()),
                    kind: "error",
                },
            );
            return;
        }

        if let Ok(mut guard) = self.allowed_pdfs.write() {
            if let Some(prev_side) = self.side_panel_pdf.take()
                && self
                    .current_file
                    .as_ref()
                    .is_none_or(|cur| !same_path(cur, &prev_side))
            {
                guard.remove(&prev_side);
            }
            guard.insert(clean.to_path_buf());
        }
        self.side_panel_pdf = Some(clean.to_path_buf());
        self.pdf_load_seq = self.pdf_load_seq.wrapping_add(1);
        let url = protocol::build_local_pdf_url(clean, self.pdf_load_seq, fragment);
        let file_name = clean
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Document.pdf")
            .to_string();

        self.send_ui(
            webview,
            &UiMessage::MediaLoaded {
                path: clean.to_string_lossy().into_owned(),
                file_name,
                kind: "pdf",
                url,
            },
        );
    }

    fn open_media_file(
        &mut self,
        clean: &Path,
        kind: folder::MediaKind,
        fragment: Option<&str>,
        webview: &WebView,
    ) {
        if !clean.is_file() {
            self.send_ui(
                webview,
                &UiMessage::Toast {
                    message: format!("Media file not found: {}", clean.display()),
                    kind: "error",
                },
            );
            return;
        }

        if let Some(side_pdf) = self.side_panel_pdf.take()
            && self
                .current_file
                .as_ref()
                .is_none_or(|cur| !same_path(cur, &side_pdf))
            && let Ok(mut guard) = self.allowed_pdfs.write()
        {
            guard.remove(&side_pdf);
        }

        if let Ok(mut guard) = self.allowed_media.write() {
            guard.clear();
            guard.insert(clean.to_path_buf());
        }

        self.media_load_seq = self.media_load_seq.wrapping_add(1);
        let url = protocol::build_local_media_url(clean, self.media_load_seq, fragment);
        let file_name = clean
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Media")
            .to_string();

        self.send_ui(
            webview,
            &UiMessage::MediaLoaded {
                path: clean.to_string_lossy().into_owned(),
                file_name,
                kind: kind.as_str(),
                url,
            },
        );
    }

    fn open_folder(&mut self, path: &Path, webview: &WebView, switch_tab: bool) {
        let clean = clean_canonical_path(path);
        if !clean.is_dir() {
            return;
        }
        let tree = folder::scan_folder_tree(
            &clean,
            self.state.pdf_reading_enabled,
            self.state.media_viewing_enabled,
        );
        let paths = folder::collect_markdown_paths(&tree);
        let total_files = paths.len();
        self.current_folder = Some(clean.clone());
        self.last_folder_paths = paths;

        self.state.add_recent_folder(&clean);
        if switch_tab {
            self.state.toc_visible = true;
        }
        self.state.save();
        self.watcher.watch_folder(&clean);

        self.send_ui(
            webview,
            &UiMessage::FolderLoaded {
                root_path: clean.to_string_lossy().into_owned(),
                root_name: tree.name.clone(),
                tree: &tree,
                total_files,
                switch_tab,
            },
        );
        self.send_ui(
            webview,
            &UiMessage::RecentUpdated {
                recent_files: &self.state.recent_files,
                recent_folders: &self.state.recent_folders,
            },
        );
    }

    fn save_to_path(
        &mut self,
        path: &Path,
        content: &str,
        window: &Window,
        webview: &WebView,
    ) -> bool {
        let clean = clean_canonical_path(path);
        let bytes = content.as_bytes().to_vec();
        self.last_disk_bytes = bytes.clone();
        if let Err(err) = fs::write(&clean, &bytes) {
            self.send_ui(
                webview,
                &UiMessage::Toast {
                    message: format!("Failed to save file: {err}"),
                    kind: "error",
                },
            );
            return false;
        }

        let switched_path = self.current_file.as_ref() != Some(&clean);
        self.current_file = Some(clean.clone());
        self.set_doc_kind(DocKind::Markdown);
        if let Ok(mut guard) = self.allowed_pdfs.write() {
            guard.clear();
            if let Some(side_pdf) = &self.side_panel_pdf {
                guard.insert(side_pdf.clone());
            }
        }
        self.doc_title = clean
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Document")
            .to_string();
        self.is_dirty = false;
        self.pending_external = None;

        if switched_path {
            self.state.add_recent_file(&clean);
            self.state.save();
            self.watcher.watch_file(&clean);
            self.send_ui(
                webview,
                &UiMessage::RecentUpdated {
                    recent_files: &self.state.recent_files,
                    recent_folders: &self.state.recent_folders,
                },
            );
        }
        self.update_title(window);

        let file_name = clean
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Document")
            .to_string();
        self.send_ui(
            webview,
            &UiMessage::FileSaved {
                path: clean.to_string_lossy().into_owned(),
                file_name,
            },
        );
        true
    }

    fn save_file(&mut self, content: &str, window: &Window, webview: &WebView) -> bool {
        if self.current_doc_kind == DocKind::Pdf {
            self.send_ui(
                webview,
                &UiMessage::Toast {
                    message: "PDF files are read-only and cannot be saved as Markdown.".to_string(),
                    kind: "error",
                },
            );
            return false;
        }
        if let Some(path) = self.current_file.clone() {
            self.save_to_path(&path, content, window, webview)
        } else {
            self.save_file_as(content, window, webview)
        }
    }

    fn save_file_as(&mut self, content: &str, window: &Window, webview: &WebView) -> bool {
        if self.current_doc_kind == DocKind::Pdf {
            self.send_ui(
                webview,
                &UiMessage::Toast {
                    message: "PDF files cannot be exported via Save Markdown As.".to_string(),
                    kind: "error",
                },
            );
            return false;
        }
        let mut dialog = rfd::FileDialog::new()
            .set_title("Save Markdown As")
            .set_parent(window)
            .add_filter("Markdown", &["md", "markdown"])
            .add_filter("All Files", &["*"]);
        if let Some(cur) = &self.current_file {
            if let Some(dir) = cur.parent() {
                dialog = dialog.set_directory(dir);
            }
            if let Some(name) = cur.file_name().and_then(|s| s.to_str()) {
                dialog = dialog.set_file_name(name);
            }
        } else {
            dialog = dialog.set_file_name("untitled.md");
        }

        if let Some(chosen) = dialog.save_file() {
            self.save_to_path(&chosen, content, window, webview)
        } else {
            false
        }
    }

    fn handle_ipc(
        &mut self,
        raw_msg: &str,
        window: &Window,
        webview: &WebView,
        control_flow: &mut ControlFlow,
    ) {
        let Ok(cmd) = serde_json::from_str::<IpcCommand>(raw_msg) else {
            return;
        };

        match cmd {
            IpcCommand::Ready => {
                self.send_ui(
                    webview,
                    &UiMessage::InitState {
                        state: &self.state,
                        app_version: update::APP_VERSION,
                    },
                );
                if !is_headless_export_active(&self.headless_export_dest) {
                    shell_assoc::spawn_startup_integration_check(
                        self.proxy.clone(),
                        self.state.integration_prompt_dismissed,
                        self.had_cli_initial_target,
                    );
                    if update::is_auto_check_due(
                        self.state.auto_check_updates,
                        self.state.last_update_check,
                        update::now_epoch_secs(),
                    ) {
                        update::spawn_update_check(self.proxy.clone(), false);
                    }
                }
                if let Some(initial) = self.cli_initial_file.take() {
                    if initial.is_dir() {
                        self.open_folder(&initial, webview, true);
                    } else {
                        self.open_file(&initial, None, window, webview);
                        if let Some(dest) = self.headless_export_dest.clone() {
                            let fallback_title = dest
                                .file_stem()
                                .and_then(|s| s.to_str())
                                .unwrap_or(&self.doc_title)
                                .to_string();
                            self.pending_pdf_path = Some(dest);
                            self.send_ui(
                                webview,
                                &UiMessage::BeginPdfPrep {
                                    presets: &self.state.print_presets,
                                    fallback_title: &fallback_title,
                                },
                            );
                        }
                    }
                }
            }
            IpcCommand::OpenFileDialog => {
                if self.is_dirty {
                    self.pending_action = Some(PendingAction::OpenDialog);
                    self.send_ui(webview, &UiMessage::ConfirmClose);
                } else {
                    self.show_open_dialog(window, webview);
                }
            }
            IpcCommand::OpenFolderDialog => {
                self.show_open_folder_dialog(window, webview);
            }
            IpcCommand::OpenPath { path } => {
                let target = PathBuf::from(&path);
                if let Some(kind) = folder::media_kind(&target) {
                    let clean = clean_canonical_path(&target);
                    if !self.state.media_viewing_enabled {
                        self.send_ui(
                            webview,
                            &UiMessage::MediaBlockedDisabled {
                                path: clean.to_string_lossy().into_owned(),
                                fragment: None,
                            },
                        );
                    } else {
                        self.open_media_file(&clean, kind, None, webview);
                    }
                } else if folder::is_pdf_file(&target) && !self.state.pdf_reading_enabled {
                    self.open_path_checked(&target, None, window, webview);
                } else if self.is_dirty {
                    self.pending_action = Some(PendingAction::OpenPath {
                        path: target,
                        fragment: None,
                    });
                    self.send_ui(webview, &UiMessage::ConfirmClose);
                } else {
                    self.open_path_checked(&target, None, window, webview);
                }
            }
            IpcCommand::OpenMedia { path } => {
                let clean = clean_canonical_path(Path::new(&path));
                if let Some(kind) = folder::media_kind(&clean) {
                    if !self.state.media_viewing_enabled {
                        self.send_ui(
                            webview,
                            &UiMessage::MediaBlockedDisabled {
                                path: clean.to_string_lossy().into_owned(),
                                fragment: None,
                            },
                        );
                    } else {
                        self.open_media_file(&clean, kind, None, webview);
                    }
                } else {
                    self.send_ui(
                        webview,
                        &UiMessage::Toast {
                            message: format!("Unsupported media format: {}", clean.display()),
                            kind: "error",
                        },
                    );
                }
            }
            IpcCommand::CloseMedia => {
                if let Ok(mut guard) = self.allowed_media.write() {
                    guard.clear();
                }
                if let Some(side_pdf) = self.side_panel_pdf.take()
                    && self
                        .current_file
                        .as_ref()
                        .is_none_or(|cur| !same_path(cur, &side_pdf))
                    && let Ok(mut guard) = self.allowed_pdfs.write()
                {
                    guard.remove(&side_pdf);
                }
            }
            IpcCommand::OpenFolderPath { path } => {
                let p = PathBuf::from(&path);
                if p.is_dir() {
                    self.open_folder(&p, webview, true);
                } else {
                    self.state
                        .recent_folders
                        .retain(|f| !f.eq_ignore_ascii_case(&path));
                    self.state.save();
                    self.send_ui(
                        webview,
                        &UiMessage::RecentUpdated {
                            recent_files: &self.state.recent_files,
                            recent_folders: &self.state.recent_folders,
                        },
                    );
                    self.send_ui(
                        webview,
                        &UiMessage::Toast {
                            message: "Folder no longer exists.".to_string(),
                            kind: "error",
                        },
                    );
                }
            }
            IpcCommand::RefreshFolder => {
                if let Some(root) = self.current_folder.clone() {
                    self.open_folder(&root, webview, false);
                }
            }
            IpcCommand::CloseFolder => {
                self.current_folder = None;
                self.last_folder_paths.clear();
                self.watcher.stop_folder();
                self.send_ui(webview, &UiMessage::FolderClosed);
            }
            IpcCommand::CloseDocument => {
                if self.is_dirty {
                    self.pending_action = Some(PendingAction::CloseDoc);
                    self.send_ui(webview, &UiMessage::ConfirmClose);
                } else {
                    self.close_document(window, webview);
                }
            }
            IpcCommand::SaveFile { content } => {
                self.save_file(&content, window, webview);
            }
            IpcCommand::SaveFileAs { content } => {
                self.save_file_as(&content, window, webview);
            }
            IpcCommand::RenderPreview { content } => {
                if self.current_doc_kind == DocKind::Pdf {
                    return;
                }
                let doc_dir = self.current_file.as_deref().and_then(Path::parent);
                let rendered = markdown::render_markdown(&content, doc_dir);
                if let Ok(mut guard) = self.allowed_images.write() {
                    *guard = rendered.local_images;
                }
                if let Ok(mut guard) = self.allowed_pdfs.write() {
                    guard.clear();
                }
                if self.current_doc_kind == DocKind::None {
                    self.set_doc_kind(DocKind::Markdown);
                }
                self.send_ui(
                    webview,
                    &UiMessage::PreviewRendered {
                        html: &rendered.html,
                        toc: &rendered.toc,
                        frontmatter: &rendered.frontmatter,
                        has_math: rendered.has_math,
                        has_mermaid: rendered.has_mermaid,
                    },
                );
            }
            IpcCommand::SetDirty { dirty } => {
                if self.current_doc_kind == DocKind::Pdf {
                    return;
                }
                if self.is_dirty != dirty {
                    self.is_dirty = dirty;
                    self.update_title(window);
                }
            }
            IpcCommand::SetPrefs {
                theme,
                typography,
                toc_visible,
                sidebar_width,
                media_panel_width,
            } => {
                self.state.theme = theme;
                self.state.typography = typography;
                self.state.toc_visible = toc_visible;
                if let Some(width) = sidebar_width {
                    self.state.sidebar_width = app_state::clamp_sidebar_width(width);
                }
                if let Some(width) = media_panel_width {
                    self.state.media_panel_width = app_state::clamp_media_panel_width(width);
                }
                self.state.save();
            }
            IpcCommand::ClearRecent => {
                self.state.clear_recent();
                self.state.recent_folders.clear();
                self.state.save();
                self.send_ui(
                    webview,
                    &UiMessage::RecentUpdated {
                        recent_files: &self.state.recent_files,
                        recent_folders: &self.state.recent_folders,
                    },
                );
            }
            IpcCommand::RemoveRecent { path } => {
                self.state.remove_recent_file(&path);
                self.state.save();
                self.send_ui(
                    webview,
                    &UiMessage::RecentUpdated {
                        recent_files: &self.state.recent_files,
                        recent_folders: &self.state.recent_folders,
                    },
                );
            }
            IpcCommand::ResolveConflict { action } => {
                if action == "reload" {
                    if let Some(bytes) = self.pending_external.take() {
                        self.apply_external_reload(bytes, window, webview);
                    }
                } else {
                    self.pending_external = None;
                }
            }
            IpcCommand::PreparePdfExport { presets } => {
                if self.current_doc_kind == DocKind::Pdf {
                    self.send_ui(
                        webview,
                        &UiMessage::Toast {
                            message: "Export PDF is only available for Markdown documents."
                                .to_string(),
                            kind: "error",
                        },
                    );
                    return;
                }
                self.state.print_presets = presets.clone();
                self.state.save();

                let default_name = format!("{}.pdf", self.doc_title);
                let mut dialog = rfd::FileDialog::new()
                    .set_title("Export PDF")
                    .set_parent(window)
                    .add_filter("PDF Document", &["pdf"])
                    .set_file_name(&default_name);
                if let Some(cur) = &self.current_file
                    && let Some(dir) = cur.parent()
                {
                    dialog = dialog.set_directory(dir);
                }

                if let Some(dest) = dialog.save_file() {
                    let fallback_title = dest
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or(&self.doc_title)
                        .to_string();
                    self.pending_pdf_path = Some(dest);
                    self.send_ui(
                        webview,
                        &UiMessage::BeginPdfPrep {
                            presets: &self.state.print_presets,
                            fallback_title: &fallback_title,
                        },
                    );
                }
            }
            IpcCommand::ExecutePdfExport { doc_title } => {
                if self.current_doc_kind == DocKind::Pdf {
                    self.pending_pdf_path = None;
                    return;
                }
                if let Some(dest) = self.pending_pdf_path.take() {
                    let title = doc_title
                        .filter(|s| !s.trim().is_empty())
                        .or_else(|| {
                            dest.file_stem()
                                .and_then(|s| s.to_str())
                                .map(str::to_string)
                        })
                        .unwrap_or_else(|| self.doc_title.clone());
                    pdf::export_to_pdf(
                        webview,
                        &dest,
                        &title,
                        &self.state.print_presets,
                        self.proxy.clone(),
                    );
                }
            }
            IpcCommand::OpenExternalUrl { url } => {
                if is_allowed_external_url(&url) {
                    let _ = open::that_detached(url);
                }
            }
            IpcCommand::OpenLink { href } => {
                self.handle_open_link(&href, window, webview);
            }
            IpcCommand::OpenNativeFile { path } => {
                let p = PathBuf::from(path);
                if p.exists() {
                    let _ = open::that_detached(p);
                }
            }
            IpcCommand::RevealInFolder { path } => {
                let p = PathBuf::from(path);
                if p.exists() {
                    #[cfg(target_os = "windows")]
                    {
                        let _ = std::process::Command::new("explorer")
                            .arg(format!("/select,{}", p.display()))
                            .spawn();
                    }
                    #[cfg(not(target_os = "windows"))]
                    if let Some(parent) = p.parent() {
                        let _ = open::that_detached(parent);
                    }
                }
            }
            IpcCommand::CheckForUpdates => {
                update::spawn_update_check(self.proxy.clone(), true);
            }
            IpcCommand::SetAutoUpdate { enabled } => {
                self.state.auto_check_updates = enabled;
                self.state.save();
            }
            IpcCommand::SetPdfReading { enabled } => {
                self.set_pdf_reading_enabled(enabled, window, webview);
            }
            IpcCommand::EnablePdfAndOpen {
                path,
                fragment,
                in_side_panel,
            } => {
                self.set_pdf_reading_enabled(true, window, webview);
                self.send_ui(webview, &UiMessage::PdfReadingChanged { enabled: true });
                let target = PathBuf::from(&path);
                if in_side_panel {
                    let clean = clean_canonical_path(&target);
                    self.open_pdf_in_side_panel(&clean, fragment.as_deref(), webview);
                } else if self.is_dirty {
                    self.pending_action = Some(PendingAction::OpenPath {
                        path: target,
                        fragment,
                    });
                    self.send_ui(webview, &UiMessage::ConfirmClose);
                } else {
                    self.open_path_checked(&target, fragment, window, webview);
                }
            }
            IpcCommand::SetMediaViewing { enabled } => {
                self.set_media_viewing_enabled(enabled, webview);
            }
            IpcCommand::EnableMediaAndOpen { path, fragment } => {
                self.set_media_viewing_enabled(true, webview);
                self.send_ui(webview, &UiMessage::MediaViewingChanged { enabled: true });
                let clean = clean_canonical_path(Path::new(&path));
                if let Some(kind) = folder::media_kind(&clean) {
                    self.open_media_file(&clean, kind, fragment.as_deref(), webview);
                }
            }
            IpcCommand::SkipUpdateVersion { version } => {
                self.state.skipped_version = version
                    .map(|v| update::normalize_version_str(&v))
                    .filter(|v| !v.is_empty());
                self.state.save();
            }
            IpcCommand::GetIntegrationStatus => {
                shell_assoc::spawn_get_integration_status(self.proxy.clone());
            }
            IpcCommand::ApplyIntegration {
                default_md,
                open_with_and_folder,
                win11_menu,
            } => {
                shell_assoc::spawn_apply_integration(
                    self.proxy.clone(),
                    IntegrationApplyRequest {
                        default_md,
                        open_with_and_folder,
                        win11_menu,
                    },
                );
            }
            IpcCommand::UnregisterAllIntegration => {
                shell_assoc::spawn_unregister_all(self.proxy.clone());
            }
            IpcCommand::DismissIntegrationPrompt { permanent } => {
                if permanent {
                    self.state.integration_prompt_dismissed = true;
                    self.state.save();
                }
            }
            IpcCommand::OpenDefaultAppsSettings => {
                #[cfg(target_os = "windows")]
                {
                    let _ = open::that_detached("ms-settings:defaultapps");
                }
            }
            IpcCommand::CloseConfirmResult { action, content } => {
                let next = self.pending_action.take();
                let proceed = match action.as_str() {
                    "save" => {
                        let body = content.unwrap_or_default();
                        self.save_file(&body, window, webview)
                    }
                    "discard" => {
                        self.is_dirty = false;
                        self.update_title(window);
                        true
                    }
                    _ => false,
                };
                if proceed {
                    match next {
                        Some(PendingAction::Close) | None => {
                            self.persist_window_bounds(window);
                            *control_flow = ControlFlow::Exit;
                        }
                        Some(PendingAction::CloseDoc) => {
                            self.close_document(window, webview);
                        }
                        Some(PendingAction::OpenDialog) => {
                            self.show_open_dialog(window, webview);
                        }
                        Some(PendingAction::OpenPath { path, fragment }) => {
                            self.open_path_checked(&path, fragment, window, webview);
                        }
                    }
                }
            }
        }
    }

    fn handle_open_link(&mut self, href: &str, window: &Window, webview: &WebView) {
        let base_dir = self
            .current_file
            .as_deref()
            .and_then(Path::parent)
            .or(self.current_folder.as_deref());

        let Some((resolved, fragment)) = resolve_local_link_target(href, base_dir) else {
            self.send_ui(
                webview,
                &UiMessage::Toast {
                    message: format!("Cannot resolve link: {href}"),
                    kind: "error",
                },
            );
            return;
        };

        if !resolved.exists() {
            self.send_ui(
                webview,
                &UiMessage::Toast {
                    message: format!("Target not found: {}", resolved.display()),
                    kind: "error",
                },
            );
            return;
        }

        if resolved.is_dir() {
            open_folder_in_explorer(&resolved);
            return;
        }

        if folder::is_markdown_file(&resolved) {
            if self.is_dirty {
                self.pending_action = Some(PendingAction::OpenPath {
                    path: resolved,
                    fragment,
                });
                self.send_ui(webview, &UiMessage::ConfirmClose);
            } else {
                self.open_path_checked(&resolved, fragment, window, webview);
            }
            return;
        }

        if folder::is_pdf_file(&resolved) {
            if !self.state.pdf_reading_enabled {
                self.send_ui(
                    webview,
                    &UiMessage::PdfBlockedDisabled {
                        path: resolved.to_string_lossy().into_owned(),
                        fragment,
                        in_side_panel: true,
                    },
                );
                return;
            }
            let clean = clean_canonical_path(&resolved);
            self.open_pdf_in_side_panel(&clean, fragment.as_deref(), webview);
            return;
        }

        if let Some(kind) = folder::media_kind(&resolved) {
            if !self.state.media_viewing_enabled {
                self.send_ui(
                    webview,
                    &UiMessage::MediaBlockedDisabled {
                        path: resolved.to_string_lossy().into_owned(),
                        fragment,
                    },
                );
                return;
            }
            let clean = clean_canonical_path(&resolved);
            self.open_media_file(&clean, kind, fragment.as_deref(), webview);
            return;
        }

        if let Err(err) = open::that_detached(&resolved) {
            self.send_ui(
                webview,
                &UiMessage::Toast {
                    message: format!("Failed to open {}: {err}", resolved.display()),
                    kind: "error",
                },
            );
        }
    }

    fn set_pdf_reading_enabled(&mut self, enabled: bool, window: &Window, webview: &WebView) {
        self.state.pdf_reading_enabled = enabled;
        self.state.save();
        if !enabled {
            if self.current_doc_kind == DocKind::Pdf {
                self.close_document(window, webview);
            }
            if let Some(side_pdf) = self.side_panel_pdf.take()
                && let Ok(mut guard) = self.allowed_pdfs.write()
            {
                guard.remove(&side_pdf);
            }
        }
        if let Some(root) = self.current_folder.clone() {
            self.open_folder(&root, webview, false);
        }
    }

    fn set_media_viewing_enabled(&mut self, enabled: bool, webview: &WebView) {
        self.state.media_viewing_enabled = enabled;
        self.state.save();
        if !enabled && let Ok(mut guard) = self.allowed_media.write() {
            guard.clear();
        }
        if let Some(root) = self.current_folder.clone() {
            self.open_folder(&root, webview, false);
        }
    }

    fn close_document(&mut self, window: &Window, webview: &WebView) {
        self.watcher.stop();
        self.current_file = None;
        self.set_doc_kind(DocKind::None);
        self.last_disk_bytes.clear();
        self.doc_title = "Untitled".to_string();
        self.is_dirty = false;
        self.pending_external = None;
        if let Ok(mut guard) = self.allowed_images.write() {
            guard.clear();
        }
        if let Ok(mut guard) = self.allowed_pdfs.write() {
            guard.clear();
            if let Some(side_pdf) = &self.side_panel_pdf {
                guard.insert(side_pdf.clone());
            }
        }
        self.update_title(window);
        self.send_ui(webview, &UiMessage::DocClosed);
    }

    fn show_open_folder_dialog(&mut self, window: &Window, webview: &WebView) {
        let title = if self.state.pdf_reading_enabled {
            "Open Folder with Markdown & PDF Files"
        } else {
            "Open Folder with Markdown Files"
        };
        let mut dialog = rfd::FileDialog::new().set_title(title).set_parent(window);
        if let Some(cur) = &self.current_folder {
            dialog = dialog.set_directory(cur);
        } else if let Some(dir) = self.current_file.as_deref().and_then(Path::parent) {
            dialog = dialog.set_directory(dir);
        }
        if let Some(chosen) = dialog.pick_folder() {
            self.open_folder(&chosen, webview, true);
        }
    }

    fn show_open_dialog(&mut self, window: &Window, webview: &WebView) {
        let mut dialog = rfd::FileDialog::new()
            .set_title(if self.state.pdf_reading_enabled {
                "Open Markdown or PDF File"
            } else {
                "Open Markdown File"
            })
            .set_parent(window);
        if self.state.pdf_reading_enabled {
            dialog = dialog
                .add_filter(
                    "Markdown & PDF",
                    &["md", "markdown", "mdown", "mkd", "txt", "pdf"],
                )
                .add_filter("Markdown", &["md", "markdown", "mdown", "mkd", "txt"])
                .add_filter("PDF Document", &["pdf"]);
        } else {
            dialog = dialog.add_filter("Markdown", &["md", "markdown", "mdown", "mkd", "txt"]);
        }
        dialog = dialog.add_filter("All Files", &["*"]);
        if let Some(cur) = &self.current_file
            && let Some(dir) = cur.parent()
        {
            dialog = dialog.set_directory(dir);
        }
        if let Some(chosen) = dialog.pick_file() {
            self.open_path_checked(&chosen, None, window, webview);
        }
    }

    fn open_path_checked(
        &mut self,
        path: &Path,
        fragment: Option<String>,
        window: &Window,
        webview: &WebView,
    ) {
        if path.exists() {
            self.open_file(path, fragment.as_deref(), window, webview);
        } else {
            let raw = path.to_string_lossy().into_owned();
            self.state.remove_recent_file(&raw);
            self.state.save();
            self.send_ui(
                webview,
                &UiMessage::RecentUpdated {
                    recent_files: &self.state.recent_files,
                    recent_folders: &self.state.recent_folders,
                },
            );
            self.send_ui(
                webview,
                &UiMessage::Toast {
                    message: "File no longer exists and was removed from Recent Files.".to_string(),
                    kind: "error",
                },
            );
        }
    }

    fn handle_disk_change(
        &mut self,
        path: PathBuf,
        bytes: Vec<u8>,
        window: &Window,
        webview: &WebView,
    ) {
        let Some(cur) = &self.current_file else {
            return;
        };
        if !same_path(cur, &path) {
            return;
        }
        if bytes == self.last_disk_bytes {
            return;
        }

        if self.current_doc_kind == DocKind::Pdf {
            self.last_disk_bytes = bytes;
            self.is_dirty = false;
            self.pending_external = None;
            self.pdf_load_seq = self.pdf_load_seq.wrapping_add(1);
            let url = protocol::build_local_pdf_url(cur, self.pdf_load_seq, None);
            self.send_ui(webview, &UiMessage::PdfReloaded { url });
            return;
        }

        if self.is_dirty {
            self.pending_external = Some(bytes);
            self.send_ui(webview, &UiMessage::ConflictDetected);
        } else {
            self.apply_external_reload(bytes, window, webview);
        }
    }

    fn apply_external_reload(&mut self, bytes: Vec<u8>, window: &Window, webview: &WebView) {
        let raw = String::from_utf8_lossy(&bytes).into_owned();
        let doc_dir = self.current_file.as_deref().and_then(Path::parent);
        let rendered = markdown::render_markdown(&raw, doc_dir);
        if let Ok(mut guard) = self.allowed_images.write() {
            *guard = rendered.local_images;
        }
        self.last_disk_bytes = bytes;
        self.is_dirty = false;
        self.update_title(window);

        self.send_ui(
            webview,
            &UiMessage::ExternalReload {
                raw: &raw,
                html: &rendered.html,
                toc: &rendered.toc,
                frontmatter: &rendered.frontmatter,
                has_math: rendered.has_math,
                has_mermaid: rendered.has_mermaid,
            },
        );
    }

    fn persist_window_bounds(&mut self, window: &Window) {
        if window.is_minimized() {
            return;
        }
        let scale = window.scale_factor();
        let maximized = window.is_maximized();
        let pos = window.outer_position().map(|p| p.to_logical::<i32>(scale));
        let size = window.inner_size().to_logical::<u32>(scale);
        if let Ok(p) = pos {
            self.state.window_bounds = Some(WindowBounds {
                x: p.x,
                y: p.y,
                width: size.width.max(640),
                height: size.height.max(480),
                maximized,
            });
            self.state.save();
        }
    }
}

fn same_path(a: &Path, b: &Path) -> bool {
    #[cfg(target_os = "windows")]
    {
        a.to_string_lossy()
            .eq_ignore_ascii_case(&b.to_string_lossy())
    }
    #[cfg(not(target_os = "windows"))]
    {
        a == b
    }
}

fn is_supported_drop_file(path: &Path, include_pdf: bool) -> bool {
    let Some(ext) = path.extension().and_then(|s| s.to_str()) else {
        return false;
    };
    let lower = ext.to_ascii_lowercase();
    matches!(lower.as_str(), "md" | "markdown" | "mdown" | "mkd" | "txt")
        || (include_pdf && lower == "pdf")
}

fn is_cli_export_input_supported(input: &Path) -> bool {
    input.is_file() && !folder::is_pdf_file(input)
}

fn is_allowed_external_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("mailto:")
        || lower.starts_with("tel:")
}

fn is_allowed_app_navigation(url: &str) -> bool {
    url == "http://app.localhost/"
        || url == "http://app.localhost/index.html"
        || url == "https://app.localhost/"
        || url == "about:blank"
        || url.starts_with("http://app.localhost/__pdf?")
        || url.starts_with("https://app.localhost/__pdf?")
        || url.starts_with("blob:http://app.localhost/")
        || url.starts_with("blob:https://app.localhost/")
        || url.starts_with("chrome-extension://mhjfbmdgcfjbbpaeojofohoefgiehjai/")
        || url.starts_with("extension://mhjfbmdgcfjbbpaeojofohoefgiehjai/")
}

const WINDOW_ICON_RGBA: &[u8] = include_bytes!("../assets/icons/window-icon.rgba");

fn load_window_icon() -> Option<Icon> {
    Icon::from_rgba(WINDOW_ICON_RGBA.to_vec(), 64, 64).ok()
}

fn main() -> wry::Result<()> {
    #[cfg(target_os = "windows")]
    unsafe {
        let _ = windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID(
            windows::core::w!("miqbalfr12.MDReader"),
        );
    }

    let args: Vec<std::ffi::OsString> = std::env::args_os().collect();
    let (cli_file, headless_export_dest) = if args.len() >= 4
        && args[1].to_string_lossy() == "--export-pdf"
    {
        let input = PathBuf::from(&args[2]);
        let output = PathBuf::from(&args[3]);
        if !is_cli_export_input_supported(&input) {
            eprintln!("--export-pdf only supports Markdown files (not directories or PDF files).");
            std::process::exit(2);
        }
        (Some(input), Some(output))
    } else {
        let cli_arg = args
            .get(1)
            .map(|os| {
                let raw = os.to_string_lossy();
                let p = PathBuf::from(raw.as_ref());
                if p.exists() {
                    p
                } else {
                    // Handle Explorer `%V` on drive roots like `D:\` -> `D:\"`
                    let trimmed = raw.trim_end_matches('"');
                    PathBuf::from(trimmed)
                }
            })
            .filter(|p| p.exists());
        (cli_arg, None)
    };
    let is_headless_export = headless_export_dest.is_some();

    let event_loop = EventLoopBuilder::<AppEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let allowed_images = Arc::new(RwLock::new(HashSet::new()));
    let allowed_pdfs = Arc::new(RwLock::new(HashSet::new()));
    let allowed_media = Arc::new(RwLock::new(HashSet::new()));
    let pdf_doc_active = Arc::new(AtomicBool::new(false));
    let mut controller = Controller::new(
        cli_file,
        headless_export_dest,
        Arc::clone(&allowed_images),
        Arc::clone(&allowed_pdfs),
        Arc::clone(&allowed_media),
        Arc::clone(&pdf_doc_active),
        proxy.clone(),
    );

    let mut wb = WindowBuilder::new()
        .with_title("MD Reader")
        .with_inner_size(LogicalSize::new(1120.0, 760.0))
        .with_min_inner_size(LogicalSize::new(620.0, 440.0))
        .with_visible(!is_headless_export);

    if let Some(icon) = load_window_icon() {
        wb = wb.with_window_icon(Some(icon));
    }
    if !is_headless_export && let Some(bounds) = &controller.state.window_bounds {
        wb = wb
            .with_inner_size(LogicalSize::new(bounds.width as f64, bounds.height as f64))
            .with_position(LogicalPosition::new(bounds.x as f64, bounds.y as f64))
            .with_maximized(bounds.maximized);
    }

    let window = wb.build(&event_loop).expect("Failed to create window");

    let proto_images = Arc::clone(&allowed_images);
    let proto_pdfs = Arc::clone(&allowed_pdfs);
    let proto_media = Arc::clone(&allowed_media);
    let ipc_proxy = proxy.clone();
    let drop_proxy = proxy.clone();
    let nav_proxy = proxy.clone();
    let new_win_proxy = proxy.clone();

    let webview_data_dir = app_data_dir().join("webview");
    let _ = fs::create_dir_all(&webview_data_dir);
    let mut web_context = WebContext::new(Some(webview_data_dir));

    let webview_builder = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_custom_protocol("app".into(), move |_id, request| {
            protocol::handle_protocol(request, &proto_images, &proto_pdfs, &proto_media)
        })
        .with_url("http://app.localhost/")
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(AppEvent::IpcMessage(req.body().clone()));
        })
        .with_drag_drop_handler(move |ev| {
            if let DragDropEvent::Drop { paths, .. } = ev {
                let _ = drop_proxy.send_event(AppEvent::DroppedFiles(paths));
            }
            true
        })
        .with_navigation_handler(move |url| {
            if is_allowed_app_navigation(&url) {
                true
            } else {
                if is_allowed_external_url(&url) {
                    let payload = serde_json::json!({ "cmd": "open_external_url", "url": url });
                    let _ = nav_proxy.send_event(AppEvent::IpcMessage(payload.to_string()));
                }
                false
            }
        })
        .with_new_window_req_handler(move |url, _features| {
            if is_allowed_external_url(&url) {
                let payload = serde_json::json!({ "cmd": "open_external_url", "url": url });
                let _ = new_win_proxy.send_event(AppEvent::IpcMessage(payload.to_string()));
            }
            wry::NewWindowResponse::Deny
        });

    #[cfg(not(target_os = "linux"))]
    let webview = webview_builder.build(&window)?;
    #[cfg(target_os = "linux")]
    let webview = {
        use tao::platform::unix::WindowExtUnix;
        let vbox = window.default_vbox().unwrap();
        webview_builder.build_gtk(vbox)?
    };

    #[cfg(target_os = "windows")]
    install_pdf_accelerator_handler(&webview, proxy.clone(), Arc::clone(&pdf_doc_active));

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    if controller.is_dirty {
                        if controller.pending_action.is_none() {
                            controller.pending_action = Some(PendingAction::Close);
                            controller.send_ui(&webview, &UiMessage::ConfirmClose);
                        }
                    } else {
                        controller.persist_window_bounds(&window);
                        *control_flow = ControlFlow::Exit;
                    }
                }
                WindowEvent::Focused(focused) => {
                    #[cfg(target_os = "windows")]
                    {
                        use wry::{MemoryUsageLevel, WebViewExtWindows};
                        let level = if focused {
                            MemoryUsageLevel::Normal
                        } else {
                            MemoryUsageLevel::Low
                        };
                        let _ = webview.set_memory_usage_level(level);
                    }
                }
                _ => {}
            },
            Event::UserEvent(app_event) => match app_event {
                AppEvent::IpcMessage(raw) => {
                    controller.handle_ipc(&raw, &window, &webview, control_flow);
                }
                AppEvent::PdfShortcutPressed(shortcut) => match shortcut {
                    PdfShortcut::OpenFile => {
                        controller.show_open_dialog(&window, &webview);
                    }
                    PdfShortcut::OpenFolder => {
                        controller.show_open_folder_dialog(&window, &webview);
                    }
                    PdfShortcut::CloseDocument => {
                        if controller.current_file.is_some()
                            || controller.current_doc_kind != DocKind::None
                        {
                            controller.close_document(&window, &webview);
                        }
                    }
                    PdfShortcut::ToggleSidebar => {
                        controller.state.toc_visible = !controller.state.toc_visible;
                        controller.state.save();
                        controller.send_ui(
                            &webview,
                            &UiMessage::TocVisibilityChanged {
                                visible: controller.state.toc_visible,
                            },
                        );
                    }
                    PdfShortcut::NoOp => {}
                },
                AppEvent::DroppedFiles(paths) => {
                    if let Some(dir) = paths.iter().find(|p| p.is_dir()) {
                        controller.open_folder(dir, &webview, true);
                    } else if let Some(target) = paths
                        .iter()
                        .find(|p| is_supported_drop_file(p, controller.state.pdf_reading_enabled))
                        .or_else(|| paths.iter().find(|p| folder::is_pdf_file(p)))
                        .or_else(|| paths.first())
                    {
                        if folder::is_pdf_file(target) && !controller.state.pdf_reading_enabled {
                            controller.open_path_checked(target, None, &window, &webview);
                        } else if controller.is_dirty {
                            controller.pending_action = Some(PendingAction::OpenPath {
                                path: target.clone(),
                                fragment: None,
                            });
                            controller.send_ui(&webview, &UiMessage::ConfirmClose);
                        } else {
                            controller.open_path_checked(target, None, &window, &webview);
                        }
                    }
                }
                AppEvent::FileChangedOnDisk { path, bytes } => {
                    controller.handle_disk_change(path, bytes, &window, &webview);
                }
                AppEvent::FolderChangedOnDisk { root } => {
                    if controller
                        .current_folder
                        .as_ref()
                        .is_some_and(|cur| same_path(cur, &root))
                    {
                        let tree = folder::scan_folder_tree(
                            &root,
                            controller.state.pdf_reading_enabled,
                            controller.state.media_viewing_enabled,
                        );
                        let paths = folder::collect_markdown_paths(&tree);
                        if paths != controller.last_folder_paths {
                            let total_files = paths.len();
                            controller.last_folder_paths = paths;
                            controller.send_ui(
                                &webview,
                                &UiMessage::FolderLoaded {
                                    root_path: root.to_string_lossy().into_owned(),
                                    root_name: tree.name.clone(),
                                    tree: &tree,
                                    total_files,
                                    switch_tab: false,
                                },
                            );
                        }
                    }
                }
                AppEvent::PdfExportFinished {
                    ok,
                    output_path,
                    error,
                } => {
                    if is_headless_export {
                        if ok {
                            *control_flow = ControlFlow::Exit;
                        } else {
                            std::process::exit(1);
                        }
                    } else {
                        controller.send_ui(
                            &webview,
                            &UiMessage::PdfFinished {
                                ok,
                                path: output_path.to_string_lossy().into_owned(),
                                error,
                            },
                        );
                    }
                }
                AppEvent::UpdateCheckFinished(result) => {
                    if result.error.is_none() {
                        controller.state.last_update_check = Some(result.checked_at_epoch);
                        controller.state.save();
                    }
                    controller.send_ui(&webview, &UiMessage::UpdateResult { result: &result });
                }
                AppEvent::IntegrationStartupChecked {
                    status,
                    repaired_path,
                    win11_repaired,
                    win11_needs_reapply,
                    show_first_run_prompt,
                } => {
                    controller.send_ui(
                        &webview,
                        &UiMessage::IntegrationStatus { status: &status },
                    );
                    if let Some(path) = repaired_path {
                        let msg = if win11_repaired {
                            format!(
                                "Updated Windows integration & Explorer menu path to {}",
                                path.display()
                            )
                        } else {
                            format!("Updated Windows integration path to {}", path.display())
                        };
                        controller.send_ui(
                            &webview,
                            &UiMessage::Toast {
                                message: msg,
                                kind: "info",
                            },
                        );
                    } else if win11_repaired {
                        controller.send_ui(
                            &webview,
                            &UiMessage::Toast {
                                message: "Updated Windows 11 top-level menu location.".to_string(),
                                kind: "info",
                            },
                        );
                    }
                    if win11_needs_reapply {
                        controller.send_ui(
                            &webview,
                            &UiMessage::Toast {
                                message: "Portable folder moved — open Settings → Windows Integration to re-apply the Windows 11 menu.".to_string(),
                                kind: "info",
                            },
                        );
                    }
                    if show_first_run_prompt {
                        controller.send_ui(
                            &webview,
                            &UiMessage::ShowFirstRunIntegrationPrompt { status: &status },
                        );
                    }
                }
                AppEvent::IntegrationStatusLoaded(status) => {
                    controller.send_ui(
                        &webview,
                        &UiMessage::IntegrationStatus { status: &status },
                    );
                }
                AppEvent::IntegrationOpFinished(result) => {
                    controller.send_ui(
                        &webview,
                        &UiMessage::IntegrationOpResult { result: &result },
                    );
                }
            },
            _ => {}
        }
    });
}

fn is_headless_export_active(dest: &Option<PathBuf>) -> bool {
    dest.is_some()
}

#[cfg(target_os = "windows")]
fn install_pdf_accelerator_handler(
    webview: &WebView,
    proxy: EventLoopProxy<AppEvent>,
    pdf_doc_active: Arc<AtomicBool>,
) {
    use webview2_com::AcceleratorKeyPressedEventHandler;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN, COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN,
        COREWEBVIEW2_PHYSICAL_KEY_STATUS,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyState, VK_CONTROL, VK_E, VK_O, VK_OEM_5, VK_P, VK_S, VK_SHIFT, VK_W,
    };
    use wry::WebViewExtWindows;

    let controller = webview.controller();
    let handler = AcceleratorKeyPressedEventHandler::create(Box::new(move |_sender, args| {
        if !pdf_doc_active.load(Ordering::Relaxed) {
            return Ok(());
        }
        let Some(args) = args else {
            return Ok(());
        };
        let mut kind = Default::default();
        let mut vk = 0u32;
        let mut status = COREWEBVIEW2_PHYSICAL_KEY_STATUS::default();
        unsafe {
            if args.KeyEventKind(&mut kind).is_err()
                || args.VirtualKey(&mut vk).is_err()
                || args.PhysicalKeyStatus(&mut status).is_err()
            {
                return Ok(());
            }
            if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN
            {
                return Ok(());
            }
            if status.IsMenuKeyDown.as_bool() {
                return Ok(());
            }
            if GetKeyState(VK_CONTROL.0 as i32) >= 0 {
                return Ok(());
            }
            let shift_down = GetKeyState(VK_SHIFT.0 as i32) < 0;
            let shortcut = match vk as u16 {
                x if x == VK_O.0 && shift_down => Some(PdfShortcut::OpenFolder),
                x if x == VK_O.0 && !shift_down => Some(PdfShortcut::OpenFile),
                x if x == VK_W.0 && !shift_down => Some(PdfShortcut::CloseDocument),
                x if x == VK_OEM_5.0 && !shift_down => Some(PdfShortcut::ToggleSidebar),
                x if x == VK_S.0 || x == VK_E.0 || x == VK_P.0 => Some(PdfShortcut::NoOp),
                _ => None,
            };
            if let Some(sc) = shortcut {
                let _ = args.SetHandled(true);
                if sc != PdfShortcut::NoOp {
                    let _ = proxy.send_event(AppEvent::PdfShortcutPressed(sc));
                }
            }
        }
        Ok(())
    }));
    let mut token = 0i64;
    unsafe {
        let _ = controller.add_AcceleratorKeyPressed(&handler, &mut token);
    }
}

fn open_folder_in_explorer(dir: &Path) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("explorer").arg(dir).spawn();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = open::that_detached(dir);
    }
}

fn resolve_local_link_target(
    href: &str,
    base_dir: Option<&Path>,
) -> Option<(PathBuf, Option<String>)> {
    let trimmed = href.trim();
    if trimmed.is_empty() {
        return None;
    }

    let (raw_path, fragment) = match trimmed.split_once('#') {
        Some((p, f)) => {
            let frag = percent_decode_str(f).decode_utf8_lossy().trim().to_string();
            let opt = if frag.is_empty() { None } else { Some(frag) };
            (p, opt)
        }
        None => (trimmed, None),
    };

    if raw_path.is_empty() {
        return None;
    }

    let decoded = percent_decode_str(raw_path)
        .decode_utf8_lossy()
        .into_owned();
    let normalized_file_url = if let Some(rest) = decoded.strip_prefix("file:///") {
        rest.replace('/', r"\")
    } else if let Some(rest) = decoded.strip_prefix("file://") {
        format!(r"\\{}", rest.replace('/', r"\"))
    } else {
        decoded.replace('/', std::path::MAIN_SEPARATOR_STR)
    };

    let candidate = PathBuf::from(&normalized_file_url);
    let resolved = if candidate.is_absolute() {
        candidate
    } else {
        let dir = base_dir?;
        dir.join(candidate)
    };

    Some((clean_canonical_path(&resolved), fragment))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_relative_markdown_and_pdf_and_folder_links() {
        let base = std::env::temp_dir().join("md_reader_link_test");
        let sub = base.join("Materi");
        let _ = fs::create_dir_all(&sub);
        let md_file = sub.join("Bab 1.md");
        let pdf_file = base.join("Silabus Kuliah.pdf");
        fs::write(&md_file, "# Bab 1").unwrap();
        fs::write(&pdf_file, b"%PDF-1.4").unwrap();

        let (r1, frag) =
            resolve_local_link_target("./Materi/Bab%201.md#pendahuluan", Some(&base)).unwrap();
        assert_eq!(r1, clean_canonical_path(&md_file));
        assert_eq!(frag.as_deref(), Some("pendahuluan"));

        let (r2, frag2) =
            resolve_local_link_target("../Silabus%20Kuliah.pdf#page=5", Some(&sub)).unwrap();
        assert_eq!(r2, clean_canonical_path(&pdf_file));
        assert_eq!(frag2.as_deref(), Some("page=5"));

        let (r3, _) = resolve_local_link_target("./Materi/", Some(&base)).unwrap();
        assert!(r3.is_dir());

        let mp3_file = base.join("clip.mp3");
        fs::write(&mp3_file, b"ID3").unwrap();
        let (r4, frag4) = resolve_local_link_target("../clip.mp3#t=15", Some(&sub)).unwrap();
        assert_eq!(r4, clean_canonical_path(&mp3_file));
        assert_eq!(frag4.as_deref(), Some("t=15"));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn guards_navigation_and_cli_export_and_drop_filters() {
        assert!(is_allowed_app_navigation("http://app.localhost/"));
        assert!(is_allowed_app_navigation(
            "http://app.localhost/__pdf?path=C%3A%5Cdoc.pdf&v=1#page=3"
        ));
        assert!(is_allowed_app_navigation("about:blank"));
        assert!(!is_allowed_app_navigation("https://example.com"));
        assert!(!is_allowed_app_navigation("http://app.localhost/evil"));

        assert!(is_allowed_external_url("https://example.com/a"));
        assert!(is_allowed_external_url("HTTPS://EXAMPLE.COM"));
        assert!(is_allowed_external_url("mailto:test@example.com"));
        assert!(is_allowed_external_url("tel:+628123456"));
        assert!(!is_allowed_external_url("javascript:alert(1)"));
        assert!(!is_allowed_external_url("file:///C:/Windows/win.ini"));

        assert!(is_supported_drop_file(Path::new("doc.md"), false));
        assert!(!is_supported_drop_file(Path::new("doc.pdf"), false));
        assert!(is_supported_drop_file(Path::new("doc.pdf"), true));

        let dir = std::env::temp_dir().join("md_reader_cli_guard_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let md = dir.join("note.md");
        let pdf = dir.join("slides.pdf");
        fs::write(&md, "# hi").unwrap();
        fs::write(&pdf, b"%PDF-1.4").unwrap();

        assert!(is_cli_export_input_supported(&md));
        assert!(!is_cli_export_input_supported(&pdf));
        assert!(!is_cli_export_input_supported(&dir));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn serializes_and_deserializes_media_and_side_pdf_ipc_messages() {
        let cmd_media: IpcCommand =
            serde_json::from_str(r#"{"cmd":"set_media_viewing","enabled":false}"#).unwrap();
        assert!(matches!(
            cmd_media,
            IpcCommand::SetMediaViewing { enabled: false }
        ));

        let cmd_enable_media: IpcCommand = serde_json::from_str(
            r#"{"cmd":"enable_media_and_open","path":"C:\\clip.mp3","fragment":"t=12"}"#,
        )
        .unwrap();
        assert!(matches!(
            cmd_enable_media,
            IpcCommand::EnableMediaAndOpen {
                ref path,
                fragment: Some(ref frag),
            } if path == r"C:\clip.mp3" && frag == "t=12"
        ));

        let cmd_enable_pdf: IpcCommand = serde_json::from_str(
            r#"{"cmd":"enable_pdf_and_open","path":"C:\\doc.pdf","fragment":"page=3","in_side_panel":true}"#,
        )
        .unwrap();
        assert!(matches!(
            cmd_enable_pdf,
            IpcCommand::EnablePdfAndOpen {
                ref path,
                fragment: Some(ref frag),
                in_side_panel: true,
            } if path == r"C:\doc.pdf" && frag == "page=3"
        ));

        let pdf_blocked = serde_json::to_value(&UiMessage::PdfBlockedDisabled {
            path: r"C:\doc.pdf".to_string(),
            fragment: Some("page=3".to_string()),
            in_side_panel: true,
        })
        .unwrap();
        assert_eq!(pdf_blocked["type"], "pdf_blocked_disabled");
        assert_eq!(pdf_blocked["fragment"], "page=3");
        assert_eq!(pdf_blocked["in_side_panel"], true);

        let media_blocked = serde_json::to_value(&UiMessage::MediaBlockedDisabled {
            path: r"C:\clip.mp3".to_string(),
            fragment: Some("t=12".to_string()),
        })
        .unwrap();
        assert_eq!(media_blocked["type"], "media_blocked_disabled");
        assert_eq!(media_blocked["fragment"], "t=12");

        let media_changed =
            serde_json::to_value(&UiMessage::MediaViewingChanged { enabled: true }).unwrap();
        assert_eq!(media_changed["type"], "media_viewing_changed");
        assert_eq!(media_changed["enabled"], true);
    }
}
