use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

const MAX_RECENT_FILES: usize = 15;
pub const DEFAULT_SIDEBAR_WIDTH: u16 = 245;
pub const MIN_SIDEBAR_WIDTH: u16 = 180;
pub const MAX_SIDEBAR_WIDTH: u16 = 640;
pub const DEFAULT_MEDIA_PANEL_WIDTH: u16 = 380;
pub const MIN_MEDIA_PANEL_WIDTH: u16 = 240;
pub const MAX_MEDIA_PANEL_WIDTH: u16 = 720;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
    Sepia,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum FontFamily {
    #[default]
    Sans,
    Serif,
    Mono,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ReadingWidth {
    Narrow,
    #[default]
    Medium,
    Wide,
    Full,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct TypographyPrefs {
    pub font_family: FontFamily,
    pub font_size: u16,
    pub reading_width: ReadingWidth,
}

impl Default for TypographyPrefs {
    fn default() -> Self {
        Self {
            font_family: FontFamily::Sans,
            font_size: 16,
            reading_width: ReadingWidth::Medium,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum PaperSize {
    #[default]
    A4,
    Letter,
    Legal,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Orientation {
    #[default]
    Portrait,
    Landscape,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum MarginPreset {
    #[default]
    Normal,
    Narrow,
    Wide,
    Minimal,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum PrintScale {
    #[default]
    Pct100,
    Pct90,
    Pct80,
    Fit,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct PrintPresets {
    pub paper_size: PaperSize,
    pub orientation: Orientation,
    pub margin_preset: MarginPreset,
    pub scale: PrintScale,
    pub show_header_footer: bool,
    pub match_screen_theme: bool,
}

impl Default for PrintPresets {
    fn default() -> Self {
        Self {
            paper_size: PaperSize::A4,
            orientation: Orientation::Portrait,
            margin_preset: MarginPreset::Normal,
            scale: PrintScale::Pct100,
            show_header_footer: true,
            match_screen_theme: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WindowBounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

fn default_true() -> bool {
    true
}

fn default_sidebar_width() -> u16 {
    DEFAULT_SIDEBAR_WIDTH
}

pub fn clamp_sidebar_width(width: u16) -> u16 {
    width.clamp(MIN_SIDEBAR_WIDTH, MAX_SIDEBAR_WIDTH)
}

fn default_media_panel_width() -> u16 {
    DEFAULT_MEDIA_PANEL_WIDTH
}

pub fn clamp_media_panel_width(width: u16) -> u16 {
    width.clamp(MIN_MEDIA_PANEL_WIDTH, MAX_MEDIA_PANEL_WIDTH)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AppState {
    pub recent_files: Vec<String>,
    pub recent_folders: Vec<String>,
    pub theme: ThemeMode,
    pub typography: TypographyPrefs,
    pub toc_visible: bool,
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width: u16,
    #[serde(default = "default_media_panel_width")]
    pub media_panel_width: u16,
    pub print_presets: PrintPresets,
    pub window_bounds: Option<WindowBounds>,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    pub last_update_check: Option<u64>,
    pub skipped_version: Option<String>,
    pub integration_prompt_dismissed: bool,
    #[serde(default = "default_true")]
    pub pdf_reading_enabled: bool,
    #[serde(default = "default_true")]
    pub media_viewing_enabled: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            recent_files: Vec::new(),
            recent_folders: Vec::new(),
            theme: ThemeMode::System,
            typography: TypographyPrefs::default(),
            toc_visible: true,
            sidebar_width: DEFAULT_SIDEBAR_WIDTH,
            media_panel_width: DEFAULT_MEDIA_PANEL_WIDTH,
            print_presets: PrintPresets::default(),
            window_bounds: None,
            auto_check_updates: true,
            last_update_check: None,
            skipped_version: None,
            integration_prompt_dismissed: false,
            pdf_reading_enabled: true,
            media_viewing_enabled: true,
        }
    }
}

/// Strip Windows verbatim `\\?\` prefix so paths display cleanly in UI and dialogs.
pub fn normalize_display_path(path: &Path) -> PathBuf {
    let raw = path.to_string_lossy();
    if let Some(stripped) = raw.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{stripped}"))
    } else if let Some(stripped) = raw.strip_prefix(r"\\?\") {
        PathBuf::from(stripped)
    } else {
        path.to_path_buf()
    }
}

/// Canonicalize a path when possible while keeping clean display formatting.
pub fn clean_canonical_path(path: &Path) -> PathBuf {
    match fs::canonicalize(path) {
        Ok(canon) => normalize_display_path(&canon),
        Err(_) => normalize_display_path(path),
    }
}

pub fn app_data_dir() -> PathBuf {
    if let Some(override_dir) = std::env::var_os("MD_READER_DATA_DIR") {
        let p = PathBuf::from(override_dir);
        if fs::create_dir_all(&p).is_ok() {
            return p;
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let p = PathBuf::from(local).join("md-reader");
        if fs::create_dir_all(&p).is_ok() {
            return p;
        }
    }
    let fallback = std::env::temp_dir().join("md-reader");
    let _ = fs::create_dir_all(&fallback);
    fallback
}

pub fn state_file_path() -> PathBuf {
    app_data_dir().join("state.json")
}

impl AppState {
    pub fn load() -> Self {
        Self::load_from(&state_file_path())
    }

    pub fn save(&self) {
        let _ = self.save_to(&state_file_path());
    }

    pub fn load_from(path: &Path) -> Self {
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        let mut parsed: Self = serde_json::from_str(&raw).unwrap_or_default();
        parsed.typography.font_size = parsed.typography.font_size.clamp(13, 22);
        parsed.sidebar_width = clamp_sidebar_width(parsed.sidebar_width);
        parsed.media_panel_width = clamp_media_panel_width(parsed.media_panel_width);
        parsed.skipped_version = parsed
            .skipped_version
            .take()
            .map(|v| v.trim().trim_start_matches(['v', 'V']).to_string())
            .filter(|v| !v.is_empty());
        parsed
    }

    pub fn save_to(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)
    }

    pub fn add_recent_file(&mut self, path: &Path) {
        let clean = clean_canonical_path(path);
        let value = clean.to_string_lossy().into_owned();
        self.recent_files
            .retain(|existing| !paths_equal_platform(existing, &value));
        self.recent_files.insert(0, value);
        if self.recent_files.len() > MAX_RECENT_FILES {
            self.recent_files.truncate(MAX_RECENT_FILES);
        }
    }

    pub fn remove_recent_file(&mut self, path: &str) {
        self.recent_files
            .retain(|existing| !paths_equal_platform(existing, path));
    }

    pub fn clear_recent(&mut self) {
        self.recent_files.clear();
    }

    pub fn add_recent_folder(&mut self, path: &Path) {
        let clean = clean_canonical_path(path);
        let value = clean.to_string_lossy().into_owned();
        self.recent_folders
            .retain(|existing| !paths_equal_platform(existing, &value));
        self.recent_folders.insert(0, value);
        if self.recent_folders.len() > 8 {
            self.recent_folders.truncate(8);
        }
    }
}

fn paths_equal_platform(a: &str, b: &str) -> bool {
    #[cfg(target_os = "windows")]
    {
        a.eq_ignore_ascii_case(b)
    }
    #[cfg(not(target_os = "windows"))]
    {
        a == b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_state_serialization() {
        let dir = std::env::temp_dir().join("md_reader_state_test");
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("state.json");

        let mut state = AppState {
            theme: ThemeMode::Dark,
            toc_visible: false,
            ..Default::default()
        };
        state.typography.font_size = 18;
        state.add_recent_file(Path::new(r"C:\docs\readme.md"));
        state.save_to(&path).unwrap();

        let loaded = AppState::load_from(&path);
        assert_eq!(loaded.theme, ThemeMode::Dark);
        assert_eq!(loaded.typography.font_size, 18);
        assert!(!loaded.toc_visible);
        assert_eq!(loaded.recent_files.len(), 1);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn recent_files_deduplicate_and_cap_at_15() {
        let mut state = AppState::default();
        for i in 0..20 {
            state.add_recent_file(Path::new(&format!(r"C:\docs\file_{i}.md")));
        }
        assert_eq!(state.recent_files.len(), 15);
        assert_eq!(state.recent_files[0], r"C:\docs\file_19.md");

        // Re-adding an older item moves it to front without duplicating
        state.add_recent_file(Path::new(r"c:\docs\file_10.md"));
        assert_eq!(state.recent_files.len(), 15);
        assert_eq!(state.recent_files[0].to_lowercase(), r"c:\docs\file_10.md");
    }

    #[test]
    fn strips_windows_verbatim_prefix() {
        let p = normalize_display_path(Path::new(r"\\?\C:\Users\test\doc.md"));
        assert_eq!(p, PathBuf::from(r"C:\Users\test\doc.md"));
    }

    #[test]
    fn loads_legacy_state_with_update_defaults_and_persists_update_fields() {
        let dir = std::env::temp_dir().join("md_reader_legacy_state_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("state.json");

        fs::write(
            &path,
            r#"{"theme":"sepia","toc_visible":false,"recent_files":[]}"#,
        )
        .unwrap();

        let mut loaded = AppState::load_from(&path);
        assert_eq!(loaded.theme, ThemeMode::Sepia);
        assert!(!loaded.toc_visible);
        assert_eq!(loaded.sidebar_width, DEFAULT_SIDEBAR_WIDTH);
        assert_eq!(loaded.media_panel_width, DEFAULT_MEDIA_PANEL_WIDTH);
        assert!(loaded.auto_check_updates);
        assert_eq!(loaded.last_update_check, None);
        assert_eq!(loaded.skipped_version, None);
        assert!(!loaded.integration_prompt_dismissed);
        assert!(loaded.pdf_reading_enabled);
        assert!(loaded.media_viewing_enabled);

        loaded.auto_check_updates = false;
        loaded.last_update_check = Some(1_765_000_000);
        loaded.skipped_version = Some("0.2.0".to_string());
        loaded.integration_prompt_dismissed = true;
        loaded.pdf_reading_enabled = false;
        loaded.media_viewing_enabled = false;
        loaded.sidebar_width = 380;
        loaded.save_to(&path).unwrap();

        let reloaded = AppState::load_from(&path);
        assert!(!reloaded.auto_check_updates);
        assert_eq!(reloaded.last_update_check, Some(1_765_000_000));
        assert_eq!(reloaded.skipped_version.as_deref(), Some("0.2.0"));
        assert!(reloaded.integration_prompt_dismissed);
        assert!(!reloaded.pdf_reading_enabled);
        assert!(!reloaded.media_viewing_enabled);
        assert_eq!(reloaded.sidebar_width, 380);

        let _ = fs::remove_dir_all(&dir);
    }
}
