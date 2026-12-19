use crate::app_state::clean_canonical_path;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

const MAX_DEPTH: usize = 12;
const MAX_ENTRIES: usize = 5000;

const SKIP_DIRS: &[&str] = &[
    ".git",
    ".hg",
    ".svn",
    ".vs",
    ".idea",
    "node_modules",
    "target",
    "dist",
    "build",
    "out",
    "__pycache__",
    ".venv",
    "venv",
    ".next",
    ".nuxt",
    ".cache",
];

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct FolderNode {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub children: Vec<FolderNode>,
}

pub fn is_markdown_file(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|s| s.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "md" | "markdown" | "mdown" | "mkd"
    )
}

pub fn is_pdf_file(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|s| s.to_str()) else {
        return false;
    };
    ext.eq_ignore_ascii_case("pdf")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    Image,
    Audio,
    Video,
}

impl MediaKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Audio => "audio",
            Self::Video => "video",
        }
    }
}

pub fn media_kind(path: &Path) -> Option<MediaKind> {
    let ext = path.extension().and_then(|s| s.to_str())?;
    match ext.to_ascii_lowercase().as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" | "ico" => Some(MediaKind::Image),
        "mp3" | "wav" | "ogg" | "m4a" | "aac" | "flac" | "opus" => Some(MediaKind::Audio),
        "mp4" | "webm" | "mkv" | "mov" => Some(MediaKind::Video),
        _ => None,
    }
}

pub fn is_media_file(path: &Path) -> bool {
    media_kind(path).is_some()
}

fn is_supported_folder_file(path: &Path, include_pdf: bool, include_media: bool) -> bool {
    is_markdown_file(path)
        || (include_media && is_media_file(path))
        || (include_pdf && is_pdf_file(path))
}

pub fn should_skip_dir_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    SKIP_DIRS.iter().any(|skip| *skip == lower)
}

/// Scan `root` recursively for Markdown files (and optionally PDF and media files), pruning empty
/// subdirectories and skipping heavy build/VCS folders (`node_modules`, `target`, `.git`, etc.).
pub fn scan_folder_tree(root: &Path, include_pdf: bool, include_media: bool) -> FolderNode {
    let clean_root = clean_canonical_path(root);
    let root_name = clean_root
        .file_name()
        .and_then(|s| s.to_str())
        .map(str::to_string)
        .unwrap_or_else(|| clean_root.to_string_lossy().into_owned());

    let mut seen_count = 0usize;
    let children = scan_children(&clean_root, 0, &mut seen_count, include_pdf, include_media);

    FolderNode {
        name: root_name,
        path: clean_root.to_string_lossy().into_owned(),
        is_dir: true,
        children,
    }
}

#[allow(dead_code)]
pub fn scan_markdown_tree(root: &Path) -> FolderNode {
    scan_folder_tree(root, false, false)
}

fn scan_children(
    dir: &Path,
    depth: usize,
    seen_count: &mut usize,
    include_pdf: bool,
    include_media: bool,
) -> Vec<FolderNode> {
    if depth >= MAX_DEPTH || *seen_count >= MAX_ENTRIES {
        return Vec::new();
    }

    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };

    let mut dirs: Vec<FolderNode> = Vec::new();
    let mut files: Vec<FolderNode> = Vec::new();

    for entry in entries.flatten() {
        if *seen_count >= MAX_ENTRIES {
            break;
        }
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        // Avoid symlink loops
        if ft.is_symlink() {
            continue;
        }

        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();

        if ft.is_dir() {
            if name.starts_with('.') || should_skip_dir_name(&name) {
                continue;
            }
            let children = scan_children(&path, depth + 1, seen_count, include_pdf, include_media);
            if !children.is_empty() {
                *seen_count += 1;
                dirs.push(FolderNode {
                    name,
                    path: path.to_string_lossy().into_owned(),
                    is_dir: true,
                    children,
                });
            }
        } else if ft.is_file() && is_supported_folder_file(&path, include_pdf, include_media) {
            *seen_count += 1;
            files.push(FolderNode {
                name,
                path: path.to_string_lossy().into_owned(),
                is_dir: false,
                children: Vec::new(),
            });
        }
    }

    dirs.sort_by(|a, b| {
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
    });
    files.sort_by(|a, b| {
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
    });
    dirs.extend(files);
    dirs
}

pub fn collect_markdown_paths(node: &FolderNode) -> Vec<PathBuf> {
    let mut out = Vec::new();
    collect_recursive(node, &mut out);
    out
}

fn collect_recursive(node: &FolderNode, out: &mut Vec<PathBuf>) {
    if node.is_dir {
        for child in &node.children {
            collect_recursive(child, out);
        }
    } else {
        out.push(PathBuf::from(&node.path));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_markdown_prunes_empty_and_skips_heavy_dirs() {
        let base = std::env::temp_dir().join("md_reader_folder_scan_test");
        let _ = fs::remove_dir_all(&base);

        fs::create_dir_all(base.join("docs/guides")).unwrap();
        fs::create_dir_all(base.join("empty_dir")).unwrap();
        fs::create_dir_all(base.join("node_modules/pkg")).unwrap();
        fs::create_dir_all(base.join("target/debug")).unwrap();

        fs::write(base.join("README.md"), "# Root").unwrap();
        fs::write(base.join("notes.txt"), "not markdown").unwrap();
        fs::write(base.join("docs/intro.markdown"), "# Intro").unwrap();
        fs::write(base.join("docs/guides/setup.md"), "# Setup").unwrap();
        fs::write(base.join("node_modules/pkg/README.md"), "# Skip").unwrap();
        fs::write(base.join("target/debug/README.md"), "# Skip").unwrap();

        let tree = scan_markdown_tree(&base);
        let paths = collect_markdown_paths(&tree);
        assert_eq!(paths.len(), 3);

        // `docs` directory comes before `README.md`, `empty_dir`/`node_modules`/`target` absent
        assert_eq!(tree.children.len(), 2);
        assert!(tree.children[0].is_dir);
        assert_eq!(tree.children[0].name, "docs");
        assert!(!tree.children[1].is_dir);
        assert_eq!(tree.children[1].name, "README.md");

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn scans_pdfs_when_enabled_and_prunes_pdf_only_dirs_when_disabled() {
        let base = std::env::temp_dir().join("md_reader_folder_pdf_scan_test");
        let _ = fs::remove_dir_all(&base);

        fs::create_dir_all(base.join("slides_only")).unwrap();
        fs::write(base.join("T1-B.md"), "# B").unwrap();
        fs::write(base.join("T1-A.pdf"), b"%PDF-1.4").unwrap();
        fs::write(base.join("T1-A.md"), "# A").unwrap();
        fs::write(base.join("notes.txt"), "skip").unwrap();
        fs::write(base.join("slides_only/deck.pdf"), b"%PDF-1.4").unwrap();

        let with_pdf = scan_folder_tree(&base, true, true);
        let paths_with_pdf = collect_markdown_paths(&with_pdf);
        assert_eq!(paths_with_pdf.len(), 4);
        assert_eq!(with_pdf.children[0].name, "slides_only");
        assert_eq!(with_pdf.children[1].name, "T1-A.md");
        assert_eq!(with_pdf.children[2].name, "T1-A.pdf");
        assert_eq!(with_pdf.children[3].name, "T1-B.md");

        let without_pdf = scan_folder_tree(&base, false, true);
        let paths_without_pdf = collect_markdown_paths(&without_pdf);
        assert_eq!(paths_without_pdf.len(), 2);
        assert_eq!(without_pdf.children[0].name, "T1-A.md");
        assert_eq!(without_pdf.children[1].name, "T1-B.md");

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn classifies_supported_media_extensions_and_scans_media_in_folders() {
        for ext in ["png", "JPG", "jpeg", "gif", "webp", "svg", "bmp", "ico"] {
            assert_eq!(
                media_kind(Path::new(&format!("sample.{ext}"))),
                Some(MediaKind::Image)
            );
        }
        for ext in ["mp3", "WAV", "ogg", "m4a", "aac", "flac", "opus"] {
            assert_eq!(
                media_kind(Path::new(&format!("sample.{ext}"))),
                Some(MediaKind::Audio)
            );
        }
        for ext in ["mp4", "WEBM", "mkv", "mov"] {
            assert_eq!(
                media_kind(Path::new(&format!("sample.{ext}"))),
                Some(MediaKind::Video)
            );
        }
        assert_eq!(media_kind(Path::new("readme.md")), None);
        assert_eq!(media_kind(Path::new("archive.zip")), None);

        let base = std::env::temp_dir().join("md_reader_folder_media_scan_test");
        let _ = fs::remove_dir_all(&base);

        fs::create_dir_all(base.join("media_only")).unwrap();
        fs::create_dir_all(base.join("ignored_only")).unwrap();
        fs::write(base.join("notes.md"), "# Notes").unwrap();
        fs::write(base.join("cover.png"), b"png").unwrap();
        fs::write(base.join("media_only/clip.mp3"), b"mp3").unwrap();
        fs::write(base.join("media_only/demo.mp4"), b"mp4").unwrap();
        fs::write(base.join("ignored_only/raw.bin"), b"bin").unwrap();

        let tree = scan_folder_tree(&base, false, true);
        let paths = collect_markdown_paths(&tree);
        assert_eq!(paths.len(), 4);
        assert_eq!(tree.children.len(), 3);
        assert_eq!(tree.children[0].name, "media_only");
        assert_eq!(tree.children[1].name, "cover.png");
        assert_eq!(tree.children[2].name, "notes.md");

        let without_media = scan_folder_tree(&base, false, false);
        let paths_without_media = collect_markdown_paths(&without_media);
        assert_eq!(paths_without_media.len(), 1);
        assert_eq!(without_media.children.len(), 1);
        assert_eq!(without_media.children[0].name, "notes.md");

        let _ = fs::remove_dir_all(&base);
    }
}
