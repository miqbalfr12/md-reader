use crate::app_state::clean_canonical_path;
use crate::events::AppEvent;
use crate::folder::{is_markdown_file, is_media_file, is_pdf_file, should_skip_dir_name};
use notify_debouncer_mini::notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{DebounceEventResult, DebouncedEventBatch, Debouncer, new_debouncer};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tao::event_loop::EventLoopProxy;

pub struct FileWatcher {
    proxy: EventLoopProxy<AppEvent>,
    debouncer: Option<Debouncer<RecommendedWatcher>>,
    watched_file: Option<PathBuf>,
    folder_debouncer: Option<Debouncer<RecommendedWatcher>>,
    watched_folder: Option<PathBuf>,
}

impl FileWatcher {
    pub fn new(proxy: EventLoopProxy<AppEvent>) -> Self {
        Self {
            proxy,
            debouncer: None,
            watched_file: None,
            folder_debouncer: None,
            watched_folder: None,
        }
    }

    pub fn stop(&mut self) {
        self.debouncer = None;
        self.watched_file = None;
    }

    pub fn stop_folder(&mut self) {
        self.folder_debouncer = None;
        self.watched_folder = None;
    }

    /// Watch the file's parent directory so atomic save/rename edits from VS Code or
    /// Antigravity are captured reliably.
    pub fn watch_file(&mut self, path: &Path) {
        self.stop();

        let target = clean_canonical_path(path);
        let Some(parent_dir) = target.parent().map(Path::to_path_buf) else {
            return;
        };
        let Some(target_name) = target.file_name().map(|s| s.to_os_string()) else {
            return;
        };

        let proxy = self.proxy.clone();
        let target_clone = target.clone();

        let Ok(mut debouncer) = new_debouncer(
            Duration::from_millis(160),
            move |res: DebounceEventResult| {
                let matches_target = match res {
                    Ok(DebouncedEventBatch::Events(events)) => events.iter().any(|ev| {
                        ev.path
                            .file_name()
                            .is_some_and(|name| names_equal_platform(name, &target_name))
                    }),
                    Ok(DebouncedEventBatch::Rescan) => true,
                    _ => false,
                };
                if !matches_target {
                    return;
                }

                if let Some(bytes) = read_with_atomic_retry(&target_clone) {
                    let _ = proxy.send_event(AppEvent::FileChangedOnDisk {
                        path: target_clone.clone(),
                        bytes,
                    });
                }
            },
        ) else {
            return;
        };

        if debouncer
            .watcher()
            .watch(&parent_dir, RecursiveMode::NonRecursive)
            .is_ok()
        {
            self.debouncer = Some(debouncer);
            self.watched_file = Some(target);
        }
    }

    /// Watch an open folder recursively so newly added/removed/renamed `.md`/`.pdf` files
    /// update the folder explorer automatically.
    pub fn watch_folder(&mut self, root: &Path) {
        self.stop_folder();
        let clean_root = clean_canonical_path(root);
        let proxy = self.proxy.clone();
        let root_clone = clean_root.clone();

        let Ok(mut debouncer) = new_debouncer(
            Duration::from_millis(350),
            move |res: DebounceEventResult| {
                let relevant = match res {
                    Ok(DebouncedEventBatch::Events(events)) => events.iter().any(|ev| {
                        let in_skipped = ev.path.components().any(|c| {
                            let s = c.as_os_str().to_string_lossy();
                            should_skip_dir_name(&s)
                        });
                        if in_skipped {
                            return false;
                        }
                        is_markdown_file(&ev.path)
                            || is_media_file(&ev.path)
                            || is_pdf_file(&ev.path)
                            || ev.path.extension().is_none()
                    }),
                    Ok(DebouncedEventBatch::Rescan) => true,
                    _ => false,
                };
                if relevant {
                    let _ = proxy.send_event(AppEvent::FolderChangedOnDisk {
                        root: root_clone.clone(),
                    });
                }
            },
        ) else {
            return;
        };

        if debouncer
            .watcher()
            .watch(&clean_root, RecursiveMode::Recursive)
            .is_ok()
        {
            self.folder_debouncer = Some(debouncer);
            self.watched_folder = Some(clean_root);
        }
    }
}

fn read_with_atomic_retry(path: &Path) -> Option<Vec<u8>> {
    for attempt in 0..3 {
        match fs::read(path) {
            Ok(bytes) => return Some(bytes),
            Err(_) if attempt < 2 => std::thread::sleep(Duration::from_millis(45)),
            Err(_) => return None,
        }
    }
    None
}

fn names_equal_platform(a: &std::ffi::OsStr, b: &std::ffi::OsStr) -> bool {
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
