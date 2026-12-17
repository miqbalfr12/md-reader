use crate::shell_assoc::{IntegrationOpResult, IntegrationStatus};
use crate::update::UpdateCheckResult;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PdfShortcut {
    OpenFile,
    OpenFolder,
    CloseDocument,
    ToggleSidebar,
    NoOp,
}

#[derive(Debug)]
pub enum AppEvent {
    IpcMessage(String),
    PdfShortcutPressed(PdfShortcut),
    DroppedFiles(Vec<PathBuf>),
    FileChangedOnDisk {
        path: PathBuf,
        bytes: Vec<u8>,
    },
    FolderChangedOnDisk {
        root: PathBuf,
    },
    PdfExportFinished {
        ok: bool,
        output_path: PathBuf,
        error: Option<String>,
    },
    UpdateCheckFinished(Box<UpdateCheckResult>),
    IntegrationStartupChecked {
        status: Box<IntegrationStatus>,
        repaired_path: Option<PathBuf>,
        win11_repaired: bool,
        win11_needs_reapply: bool,
        show_first_run_prompt: bool,
    },
    IntegrationStatusLoaded(Box<IntegrationStatus>),
    IntegrationOpFinished(Box<IntegrationOpResult>),
}
