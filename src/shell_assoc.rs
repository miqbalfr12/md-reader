use crate::app_state::{clean_canonical_path, normalize_display_path};
use crate::events::AppEvent;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tao::event_loop::EventLoopProxy;

const PROG_ID: &str = "MDReader.Markdown";
const MARKDOWN_EXTS: [&str; 3] = [".md", ".markdown", ".mdown"];
const INNO_UNINSTALL_SUBKEYS: [&str; 2] = [
    r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{B6E8B2D4-9F4C-4B6E-8B5F-6E9D8A21A100}_is1",
    r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\{B6E8B2D4-9F4C-4B6E-8B5F-6E9D8A21A100}_is1",
];

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionMode {
    Dev,
    Installed,
    Portable,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IntegrationOwnerStatus {
    Active,
    OtherPath,
    NotSet,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Win11MenuSupport {
    pub supported_os: bool,
    pub bundle_present: bool,
    pub installed: bool,
    pub installed_for_current: bool,
    pub registered_location: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IntegrationStatus {
    pub execution_mode: ExecutionMode,
    pub current_exe: String,
    pub owner_status: IntegrationOwnerStatus,
    pub registered_exe: Option<String>,
    pub registered_owner_is_installed: bool,
    pub default_md_enabled: bool,
    pub open_with_folder_enabled: bool,
    pub win11_menu: Win11MenuSupport,
    pub user_choice_prog_id: Option<String>,
    pub user_choice_app_name: Option<String>,
    pub user_choice_locked_to_other: bool,
    pub current_md_default_prog_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntegrationApplyRequest {
    pub default_md: bool,
    pub open_with_and_folder: bool,
    pub win11_menu: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct IntegrationOpResult {
    pub ok: bool,
    pub action: String,
    pub message: String,
    pub error: Option<String>,
    pub status: IntegrationStatus,
}

pub fn spawn_startup_integration_check(
    proxy: EventLoopProxy<AppEvent>,
    prompt_dismissed: bool,
    has_cli_initial_target: bool,
) {
    #[cfg(target_os = "windows")]
    {
        std::thread::spawn(move || {
            let (repaired_path, win11_repaired, win11_needs_reapply) = repair_stale_registrations();
            let status = query_integration_status();
            let show_first_run_prompt = should_show_first_run_prompt(
                status.execution_mode,
                false,
                prompt_dismissed,
                has_cli_initial_target,
                &status,
            );
            let _ = proxy.send_event(AppEvent::IntegrationStartupChecked {
                status: Box::new(status),
                repaired_path,
                win11_repaired,
                win11_needs_reapply,
                show_first_run_prompt,
            });
        });
    }
    #[cfg(not(target_os = "windows"))]
    let _ = (proxy, prompt_dismissed, has_cli_initial_target);
}

pub fn spawn_get_integration_status(proxy: EventLoopProxy<AppEvent>) {
    #[cfg(target_os = "windows")]
    {
        std::thread::spawn(move || {
            let status = query_integration_status();
            let _ = proxy.send_event(AppEvent::IntegrationStatusLoaded(Box::new(status)));
        });
    }
    #[cfg(not(target_os = "windows"))]
    let _ = proxy;
}

pub fn spawn_apply_integration(proxy: EventLoopProxy<AppEvent>, req: IntegrationApplyRequest) {
    #[cfg(target_os = "windows")]
    {
        std::thread::spawn(move || {
            let result = apply_integration(req);
            let _ = proxy.send_event(AppEvent::IntegrationOpFinished(Box::new(result)));
        });
    }
    #[cfg(not(target_os = "windows"))]
    let _ = (proxy, req);
}

pub fn spawn_unregister_all(proxy: EventLoopProxy<AppEvent>) {
    #[cfg(target_os = "windows")]
    {
        std::thread::spawn(move || {
            let result = unregister_all_integration();
            let _ = proxy.send_event(AppEvent::IntegrationOpFinished(Box::new(result)));
        });
    }
    #[cfg(not(target_os = "windows"))]
    let _ = proxy;
}

/// Extract the executable path from a Windows shell command string such as:
/// `"C:\Folder\md-reader.exe" "%1"` or `C:\Folder\md-reader.exe "%V"`.
pub fn parse_exe_from_shell_command(raw: &str) -> Option<PathBuf> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(after_open) = trimmed.strip_prefix('"') {
        let end_quote = after_open.find('"')?;
        let path_str = after_open[..end_quote].trim();
        if path_str.is_empty() {
            None
        } else {
            Some(PathBuf::from(path_str))
        }
    } else {
        let first_token = trimmed.split_whitespace().next()?;
        Some(PathBuf::from(first_token))
    }
}

pub fn normalize_dir_for_cmp(dir: &Path) -> String {
    let display = normalize_display_path(dir);
    let raw = display.to_string_lossy();
    let trimmed = raw.trim_end_matches(['\\', '/']);
    if trimmed.len() == 2 && trimmed.ends_with(':') {
        format!("{trimmed}\\").to_ascii_lowercase()
    } else {
        trimmed.to_ascii_lowercase()
    }
}

pub fn classify_execution_mode(
    exe_path: &Path,
    local_app_data: Option<&Path>,
    inno_install_location: Option<&Path>,
) -> ExecutionMode {
    let clean = normalize_display_path(exe_path);
    let lower = clean.to_string_lossy().to_ascii_lowercase();
    if lower.contains(r"\target\debug\")
        || lower.contains(r"\target\release\")
        || lower.contains("/target/debug/")
        || lower.contains("/target/release/")
    {
        return ExecutionMode::Dev;
    }

    if let Some(exe_dir) = clean.parent() {
        let exe_dir_norm = normalize_dir_for_cmp(exe_dir);
        if let Some(local) = local_app_data {
            let default_installed_dir = local.join("Programs").join("MD Reader");
            if exe_dir_norm == normalize_dir_for_cmp(&default_installed_dir) {
                return ExecutionMode::Installed;
            }
        }
        if let Some(inno_dir) = inno_install_location {
            let inno_norm = normalize_dir_for_cmp(inno_dir);
            if !inno_norm.is_empty() && exe_dir_norm == inno_norm {
                return ExecutionMode::Installed;
            }
        }
    }

    ExecutionMode::Portable
}

pub fn select_effective_user_choice_prog_id(
    user_choice_latest: Option<&str>,
    user_choice_legacy: Option<&str>,
) -> Option<String> {
    let clean = |v: Option<&str>| -> Option<String> {
        v.map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    clean(user_choice_latest).or_else(|| clean(user_choice_legacy))
}

pub fn is_prog_id_locked_to_other(prog_id: Option<&str>) -> bool {
    prog_id
        .map(str::trim)
        .is_some_and(|p| !p.is_empty() && !p.eq_ignore_ascii_case(PROG_ID))
}

pub fn resolve_owner_and_registered_exe(
    current_exe: &Path,
    hkcu_exes: &[PathBuf],
    win11_menu: &Win11MenuSupport,
) -> (IntegrationOwnerStatus, Option<PathBuf>) {
    let current_norm = normalize_display_path(current_exe)
        .to_string_lossy()
        .into_owned();

    let hkcu_other = hkcu_exes
        .iter()
        .map(|p| normalize_display_path(p))
        .find(|p| !p.to_string_lossy().eq_ignore_ascii_case(&current_norm));

    let hkcu_matches_current = !hkcu_exes.is_empty() && hkcu_other.is_none();

    let win11_other = if win11_menu.installed && !win11_menu.installed_for_current {
        win11_menu
            .registered_location
            .as_ref()
            .map(|dir| normalize_display_path(&PathBuf::from(dir).join("md-reader.exe")))
    } else {
        None
    };

    if let Some(other) = hkcu_other {
        (IntegrationOwnerStatus::OtherPath, Some(other))
    } else if let Some(other_win11) = win11_other {
        (IntegrationOwnerStatus::OtherPath, Some(other_win11))
    } else if hkcu_matches_current || win11_menu.installed_for_current {
        let active_path = hkcu_exes
            .first()
            .map(|p| normalize_display_path(p))
            .or_else(|| {
                win11_menu
                    .registered_location
                    .as_ref()
                    .map(|dir| normalize_display_path(&PathBuf::from(dir).join("md-reader.exe")))
            });
        (IntegrationOwnerStatus::Active, active_path)
    } else {
        (IntegrationOwnerStatus::NotSet, None)
    }
}

pub fn should_show_first_run_prompt(
    execution_mode: ExecutionMode,
    is_headless_export: bool,
    prompt_dismissed: bool,
    has_cli_initial_target: bool,
    status: &IntegrationStatus,
) -> bool {
    if execution_mode != ExecutionMode::Portable {
        return false;
    }
    if is_headless_export || prompt_dismissed || has_cli_initial_target {
        return false;
    }
    if status.owner_status == IntegrationOwnerStatus::Active {
        return false;
    }
    if status.registered_owner_is_installed {
        return false;
    }
    true
}

#[cfg(target_os = "windows")]
mod win {
    use super::*;
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CLASSES_ROOT, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE,
        KEY_WRITE, REG_BINARY, REG_EXPAND_SZ, REG_OPTION_NON_VOLATILE, REG_SZ, REG_VALUE_TYPE,
        RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegDeleteValueW, RegEnumKeyExW,
        RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    };
    use windows::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
    use windows::core::PCWSTR;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    fn to_wide_null(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn local_app_data_path() -> Option<PathBuf> {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    }

    fn read_inno_install_location() -> Option<PathBuf> {
        for (root, subkey) in [
            (HKEY_CURRENT_USER, INNO_UNINSTALL_SUBKEYS[0]),
            (HKEY_LOCAL_MACHINE, INNO_UNINSTALL_SUBKEYS[0]),
            (HKEY_LOCAL_MACHINE, INNO_UNINSTALL_SUBKEYS[1]),
        ] {
            for val_name in ["InstallLocation", "Inno Setup: App Path"] {
                if let Some(val) = reg_read_named_sz(root, subkey, val_name) {
                    let trimmed = val.trim();
                    if !trimmed.is_empty() {
                        return Some(PathBuf::from(trimmed));
                    }
                }
            }
        }
        None
    }

    fn current_exe_clean() -> Option<PathBuf> {
        std::env::current_exe()
            .ok()
            .map(|p| clean_canonical_path(&p))
    }

    fn windows_build_number() -> u32 {
        let raw = reg_read_named_sz(
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "CurrentBuildNumber",
        )
        .or_else(|| {
            reg_read_named_sz(
                HKEY_LOCAL_MACHINE,
                r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
                "CurrentBuild",
            )
        });
        raw.and_then(|s| s.trim().parse::<u32>().ok()).unwrap_or(0)
    }

    struct Win11BundlePaths {
        app_dir: PathBuf,
        msix: PathBuf,
        cer: PathBuf,
        install_script: PathBuf,
    }

    fn find_win11_bundle(app_dir: &Path) -> Result<Win11BundlePaths, String> {
        if !app_dir.join("md_shell_ext.dll").is_file() {
            return Err("Missing md_shell_ext.dll next to md-reader.exe.".to_string());
        }
        if !app_dir.join("resources.pri").is_file() {
            return Err("Missing resources.pri next to md-reader.exe.".to_string());
        }
        if !app_dir.join("Assets").join("StoreLogo.png").is_file() {
            return Err("Missing Assets\\StoreLogo.png next to md-reader.exe.".to_string());
        }
        let msix = [
            app_dir.join("shell-ext").join("md-reader-shell.msix"),
            app_dir.join("md-reader-shell.msix"),
            app_dir
                .join("shell-ext")
                .join("target")
                .join("sparse-dist")
                .join("md-reader-shell.msix"),
        ]
        .into_iter()
        .find(|p| p.is_file())
        .ok_or_else(|| "Missing companion md-reader-shell.msix bundle.".to_string())?;

        let cer = [
            app_dir.join("shell-ext").join("md-reader-local.cer"),
            app_dir.join("md-reader-local.cer"),
            app_dir
                .join("shell-ext")
                .join("target")
                .join("sparse-dist")
                .join("md-reader-local.cer"),
        ]
        .into_iter()
        .find(|p| p.is_file())
        .ok_or_else(|| "Missing companion md-reader-local.cer certificate.".to_string())?;

        let install_script = [
            app_dir.join("scripts").join("install-win11-menu.ps1"),
            app_dir.join("install-win11-menu.ps1"),
        ]
        .into_iter()
        .find(|p| p.is_file())
        .ok_or_else(|| "Missing scripts\\install-win11-menu.ps1.".to_string())?;

        Ok(Win11BundlePaths {
            app_dir: app_dir.to_path_buf(),
            msix,
            cer,
            install_script,
        })
    }

    fn read_installed_win11_shell_packages() -> Vec<(String, Option<String>)> {
        let mut results = Vec::new();
        let base = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";
        for subname in reg_enum_subkeys(HKEY_CURRENT_USER, base) {
            let lower = subname.to_ascii_lowercase();
            if lower.starts_with("mdreader.shellintegration_")
                || lower.starts_with("mdviewer.shellintegration_")
            {
                let full_key = format!(r"{base}\{subname}");
                let root_folder =
                    reg_read_named_sz(HKEY_CURRENT_USER, &full_key, "PackageRootFolder");
                results.push((subname, root_folder));
            }
        }
        results
    }

    fn inspect_win11_support(app_dir: Option<&Path>) -> Win11MenuSupport {
        let build = windows_build_number();
        let supported_os = build >= 22000;

        let bundle_res = app_dir.map(find_win11_bundle);
        let bundle_present = matches!(bundle_res, Some(Ok(_)));

        let pkgs = read_installed_win11_shell_packages();
        let mdreader_pkg = pkgs
            .iter()
            .find(|(name, _)| {
                name.to_ascii_lowercase()
                    .starts_with("mdreader.shellintegration_")
            })
            .or_else(|| pkgs.first());

        let installed = mdreader_pkg.is_some();
        let registered_location = mdreader_pkg.and_then(|(_, loc)| loc.clone());

        let installed_for_current = match (app_dir, registered_location.as_deref()) {
            (Some(cur_dir), Some(reg_loc)) => {
                normalize_dir_for_cmp(cur_dir) == normalize_dir_for_cmp(Path::new(reg_loc))
            }
            _ => false,
        };

        let reason = if !supported_os {
            Some("Requires Windows 11 (build 22000+).".to_string())
        } else if let Some(Err(msg)) = bundle_res {
            Some(msg)
        } else {
            None
        };

        Win11MenuSupport {
            supported_os,
            bundle_present,
            installed,
            installed_for_current,
            registered_location,
            reason,
        }
    }

    fn resolve_prog_id_friendly_name(prog_id: &str) -> Option<String> {
        let clean = prog_id.trim();
        if clean.is_empty() {
            return None;
        }
        let app_subkey = format!(r"Software\Classes\{clean}\Application");
        if let Some(name) = reg_read_named_sz(HKEY_CURRENT_USER, &app_subkey, "ApplicationName")
            .or_else(|| {
                reg_read_named_sz(
                    HKEY_CLASSES_ROOT,
                    &format!(r"{clean}\Application"),
                    "ApplicationName",
                )
            })
        {
            let t = name.trim();
            if !t.is_empty() && !t.starts_with('@') {
                return Some(t.to_string());
            }
        }

        if let Some(app_name) = reg_read_named_sz(
            HKEY_CURRENT_USER,
            &format!(r"Software\Classes\{clean}"),
            "FriendlyAppName",
        )
        .or_else(|| reg_read_named_sz(HKEY_CLASSES_ROOT, clean, "FriendlyAppName"))
        {
            let t = app_name.trim();
            if !t.is_empty() && !t.starts_with('@') {
                return Some(t.to_string());
            }
        }

        if let Some(desc) =
            reg_read_default_sz(HKEY_CURRENT_USER, &format!(r"Software\Classes\{clean}"))
                .or_else(|| reg_read_default_sz(HKEY_CLASSES_ROOT, clean))
        {
            let t = desc.trim();
            if !t.is_empty() && !t.starts_with('@') {
                return Some(t.to_string());
            }
        }

        None
    }

    pub fn query_integration_status() -> IntegrationStatus {
        let current_exe = current_exe_clean().unwrap_or_default();
        let current_str = current_exe.to_string_lossy().into_owned();
        let app_dir = current_exe.parent();

        let local_app_data = local_app_data_path();
        let inno_loc = read_inno_install_location();
        let execution_mode =
            classify_execution_mode(&current_exe, local_app_data.as_deref(), inno_loc.as_deref());

        let hkcu_probe_keys = [
            r"Software\Classes\Applications\md-reader.exe\shell\open\command",
            r"Software\Classes\MDReader.Markdown\shell\open\command",
            r"Software\Classes\Directory\shell\MDReader\command",
            r"Software\Classes\Directory\Background\shell\MDReader\command",
        ];

        let mut hkcu_exes: Vec<PathBuf> = Vec::new();
        for subkey in hkcu_probe_keys {
            if let Some(cmd_val) = reg_read_default_sz(HKEY_CURRENT_USER, subkey)
                && let Some(parsed) = parse_exe_from_shell_command(&cmd_val)
            {
                hkcu_exes.push(normalize_display_path(&parsed));
            }
        }

        let win11_menu = inspect_win11_support(app_dir);

        let (owner_status, registered_exe_path) =
            resolve_owner_and_registered_exe(&current_exe, &hkcu_exes, &win11_menu);

        let current_md_default_prog_id =
            reg_read_default_sz(HKEY_CURRENT_USER, r"Software\Classes\.md");

        let default_md_enabled = MARKDOWN_EXTS.iter().any(|ext| {
            reg_read_default_sz(HKEY_CURRENT_USER, &format!(r"Software\Classes\{ext}"))
                .as_deref()
                .is_some_and(|v| v.trim().eq_ignore_ascii_case(PROG_ID))
        });

        let open_with_folder_enabled = reg_key_exists(
            HKEY_CURRENT_USER,
            r"Software\Classes\Applications\md-reader.exe",
        ) || reg_key_exists(
            HKEY_CURRENT_USER,
            r"Software\Classes\Directory\shell\MDReader",
        ) || reg_key_exists(
            HKEY_CURRENT_USER,
            r"Software\Classes\Directory\Background\shell\MDReader",
        ) || reg_read_named_sz(
            HKEY_CURRENT_USER,
            r"Software\RegisteredApplications",
            "MD Reader",
        )
        .is_some();

        let registered_owner_is_installed = registered_exe_path.as_ref().is_some_and(|reg_p| {
            reg_p.exists()
                && classify_execution_mode(reg_p, local_app_data.as_deref(), inno_loc.as_deref())
                    == ExecutionMode::Installed
        });

        let uc_latest = reg_read_named_sz(
            HKEY_CURRENT_USER,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.md\UserChoiceLatest\ProgId",
            "ProgId",
        );
        let uc_legacy = reg_read_named_sz(
            HKEY_CURRENT_USER,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.md\UserChoice",
            "ProgId",
        );
        let user_choice_prog_id =
            select_effective_user_choice_prog_id(uc_latest.as_deref(), uc_legacy.as_deref());
        let user_choice_locked_to_other =
            is_prog_id_locked_to_other(user_choice_prog_id.as_deref());
        let user_choice_app_name = if user_choice_locked_to_other {
            user_choice_prog_id
                .as_deref()
                .and_then(resolve_prog_id_friendly_name)
        } else {
            None
        };

        IntegrationStatus {
            execution_mode,
            current_exe: current_str,
            owner_status,
            registered_exe: registered_exe_path.map(|p| p.to_string_lossy().into_owned()),
            registered_owner_is_installed,
            default_md_enabled,
            open_with_folder_enabled,
            win11_menu,
            user_choice_prog_id,
            user_choice_app_name,
            user_choice_locked_to_other,
            current_md_default_prog_id,
        }
    }

    pub fn repair_stale_registrations() -> (Option<PathBuf>, bool, bool) {
        let Some(current_exe) = current_exe_clean() else {
            return (None, false, false);
        };
        let local_app_data = local_app_data_path();
        let inno_loc = read_inno_install_location();
        if classify_execution_mode(&current_exe, local_app_data.as_deref(), inno_loc.as_deref())
            == ExecutionMode::Dev
        {
            return (None, false, false);
        }

        let current_str = current_exe.to_string_lossy().into_owned();
        let repaired_hkcu = repair_stale_hkcu_paths(&current_exe, &current_str);

        let mut win11_repaired = false;
        let mut win11_needs_reapply = false;

        if let Some(app_dir) = current_exe.parent() {
            let win11 = inspect_win11_support(Some(app_dir));
            if win11.installed
                && !win11.installed_for_current
                && let Some(old_loc) = win11.registered_location.as_deref()
                && !Path::new(old_loc).join("md-reader.exe").exists()
            {
                if win11.supported_os
                    && let Ok(bundle) = find_win11_bundle(app_dir)
                {
                    match try_silent_relocate_win11_menu(&bundle) {
                        Ok(true) => win11_repaired = true,
                        Ok(false) | Err(_) => win11_needs_reapply = true,
                    }
                } else {
                    win11_needs_reapply = true;
                }
            }
        }

        if repaired_hkcu || win11_repaired {
            notify_shell_assoc_changed();
        }

        let repaired_path = if repaired_hkcu {
            Some(current_exe)
        } else {
            None
        };
        (repaired_path, win11_repaired, win11_needs_reapply)
    }

    fn repair_stale_hkcu_paths(current_exe: &Path, current_str: &str) -> bool {
        let probe_keys = [
            r"Software\Classes\Applications\md-reader.exe\shell\open\command",
            r"Software\Classes\MDReader.Markdown\shell\open\command",
            r"Software\Classes\Directory\shell\MDReader\command",
            r"Software\Classes\Directory\Background\shell\MDReader\command",
        ];

        let mut old_exe: Option<PathBuf> = None;
        for subkey in probe_keys {
            if let Some(cmd_val) = reg_read_default_sz(HKEY_CURRENT_USER, subkey)
                && let Some(parsed) = parse_exe_from_shell_command(&cmd_val)
            {
                let norm = normalize_display_path(&parsed);
                if !norm.to_string_lossy().eq_ignore_ascii_case(current_str) {
                    old_exe = Some(norm);
                    break;
                }
            }
        }

        let Some(old_exe) = old_exe else {
            return false;
        };
        // Only auto-repair if the previously registered `.exe` no longer exists (portable move).
        if old_exe.exists() {
            return false;
        }
        let _ = current_exe;

        let icon_val = format!("\"{current_str}\",0");
        let open_cmd = format!("\"{current_str}\" \"%1\"");
        let bg_cmd = format!("\"{current_str}\" \"%V\"");

        let mut repaired_any = false;

        if reg_key_exists(
            HKEY_CURRENT_USER,
            r"Software\Classes\Applications\md-reader.exe",
        ) {
            repaired_any |= reg_set_default_sz(
                r"Software\Classes\Applications\md-reader.exe\DefaultIcon",
                &icon_val,
            );
            repaired_any |= reg_set_named_sz(
                r"Software\Classes\Applications\md-reader.exe\shell\open",
                "Icon",
                &icon_val,
            );
            repaired_any |= reg_set_default_sz(
                r"Software\Classes\Applications\md-reader.exe\shell\open\command",
                &open_cmd,
            );
        }

        if reg_key_exists(HKEY_CURRENT_USER, r"Software\Classes\MDReader.Markdown") {
            repaired_any |=
                reg_set_default_sz(r"Software\Classes\MDReader.Markdown\DefaultIcon", &icon_val);
            repaired_any |= reg_set_named_sz(
                r"Software\Classes\MDReader.Markdown\shell\open",
                "Icon",
                &icon_val,
            );
            repaired_any |= reg_set_default_sz(
                r"Software\Classes\MDReader.Markdown\shell\open\command",
                &open_cmd,
            );
        }

        if reg_key_exists(HKEY_CURRENT_USER, r"Software\MDReader\Capabilities") {
            repaired_any |= write_capabilities_keys();
        }

        let has_legacy_dir = reg_key_exists(
            HKEY_CURRENT_USER,
            r"Software\Classes\Directory\shell\MDViewer",
        );
        if reg_key_exists(
            HKEY_CURRENT_USER,
            r"Software\Classes\Directory\shell\MDReader",
        ) || has_legacy_dir
        {
            repaired_any |= reg_set_default_sz(
                r"Software\Classes\Directory\shell\MDReader",
                "Open with MD Reader",
            );
            repaired_any |= reg_set_named_sz(
                r"Software\Classes\Directory\shell\MDReader",
                "Icon",
                &icon_val,
            );
            repaired_any |= reg_set_default_sz(
                r"Software\Classes\Directory\shell\MDReader\command",
                &open_cmd,
            );
            if has_legacy_dir {
                reg_delete_tree(r"Software\Classes\Directory\shell\MDViewer");
            }
        }

        let has_legacy_bg = reg_key_exists(
            HKEY_CURRENT_USER,
            r"Software\Classes\Directory\Background\shell\MDViewer",
        );
        if reg_key_exists(
            HKEY_CURRENT_USER,
            r"Software\Classes\Directory\Background\shell\MDReader",
        ) || has_legacy_bg
        {
            repaired_any |= reg_set_default_sz(
                r"Software\Classes\Directory\Background\shell\MDReader",
                "Open with MD Reader",
            );
            repaired_any |= reg_set_named_sz(
                r"Software\Classes\Directory\Background\shell\MDReader",
                "Icon",
                &icon_val,
            );
            repaired_any |= reg_set_default_sz(
                r"Software\Classes\Directory\Background\shell\MDReader\command",
                &bg_cmd,
            );
            if has_legacy_bg {
                reg_delete_tree(r"Software\Classes\Directory\Background\shell\MDViewer");
            }
        }

        repaired_any
    }

    pub fn apply_integration(req: IntegrationApplyRequest) -> IntegrationOpResult {
        let Some(current_exe) = current_exe_clean() else {
            let status = query_integration_status();
            return IntegrationOpResult {
                ok: false,
                action: "apply".to_string(),
                message: "Could not resolve current executable path.".to_string(),
                error: Some("Failed to get current_exe().".to_string()),
                status,
            };
        };

        let current_str = current_exe.to_string_lossy().into_owned();
        let icon_val = format!("\"{current_str}\",0");
        let open_cmd = format!("\"{current_str}\" \"%1\"");
        let bg_cmd = format!("\"{current_str}\" \"%V\"");

        let mut hkcu_ok = true;

        if req.default_md || req.open_with_and_folder {
            hkcu_ok &= write_prog_id_keys(&icon_val, &open_cmd);
        }

        if req.default_md {
            for ext in MARKDOWN_EXTS {
                let ext_key = format!(r"Software\Classes\{ext}");
                hkcu_ok &= reg_set_default_sz(&ext_key, PROG_ID);
                hkcu_ok &= reg_set_named_sz(&ext_key, "Content Type", "text/markdown");
                hkcu_ok &= reg_set_named_sz(&ext_key, "PerceivedType", "text");
            }
        } else {
            clear_md_defaults_if_owned();
        }

        if req.open_with_and_folder {
            hkcu_ok &= write_open_with_and_folder_keys(&icon_val, &open_cmd, &bg_cmd);
        } else {
            remove_open_with_and_folder_keys();
            if !req.default_md {
                reg_delete_tree(r"Software\Classes\MDReader.Markdown");
            }
        }

        notify_shell_assoc_changed();

        if !hkcu_ok {
            let status = query_integration_status();
            return IntegrationOpResult {
                ok: false,
                action: "apply".to_string(),
                message: "Failed to update one or more HKCU registry entries.".to_string(),
                error: Some("Registry write failed.".to_string()),
                status,
            };
        }

        // Handle Windows 11 top-level Explorer menu toggle
        let current_win11 = inspect_win11_support(current_exe.parent());
        if req.win11_menu {
            if !current_win11.installed_for_current {
                if !current_win11.supported_os {
                    let status = query_integration_status();
                    return IntegrationOpResult {
                        ok: false,
                        action: "apply".to_string(),
                        message: "Windows 11 (build 22000+) is required for the top-level menu."
                            .to_string(),
                        error: Some("Unsupported Windows version.".to_string()),
                        status,
                    };
                }
                let Some(app_dir) = current_exe.parent() else {
                    let status = query_integration_status();
                    return IntegrationOpResult {
                        ok: false,
                        action: "apply".to_string(),
                        message: "Could not locate application directory.".to_string(),
                        error: Some("Missing app_dir.".to_string()),
                        status,
                    };
                };
                let bundle = match find_win11_bundle(app_dir) {
                    Ok(b) => b,
                    Err(err) => {
                        let status = query_integration_status();
                        return IntegrationOpResult {
                            ok: false,
                            action: "apply".to_string(),
                            message: err.clone(),
                            error: Some(err),
                            status,
                        };
                    }
                };
                if let Err(err) = install_win11_menu_via_script(&bundle) {
                    let status = query_integration_status();
                    return IntegrationOpResult {
                        ok: false,
                        action: "apply".to_string(),
                        message: err.clone(),
                        error: Some(err),
                        status,
                    };
                }
                notify_shell_assoc_changed();
            }
        } else if current_win11.installed
            && let Err(err) = uninstall_win11_menu_packages()
        {
            let status = query_integration_status();
            return IntegrationOpResult {
                ok: false,
                action: "apply".to_string(),
                message: err.clone(),
                error: Some(err),
                status,
            };
        }

        let status = query_integration_status();
        let message = if !req.default_md && !req.open_with_and_folder && !req.win11_menu {
            "All Windows integration options were cleared.".to_string()
        } else {
            "Windows integration settings updated.".to_string()
        };

        IntegrationOpResult {
            ok: true,
            action: "apply".to_string(),
            message,
            error: None,
            status,
        }
    }

    pub fn unregister_all_integration() -> IntegrationOpResult {
        clear_md_defaults_if_owned();
        remove_open_with_and_folder_keys();
        reg_delete_tree(r"Software\Classes\MDReader.Markdown");

        let has_win11_pkg = !read_installed_win11_shell_packages().is_empty();
        let mut win11_err: Option<String> = None;
        if has_win11_pkg && let Err(err) = uninstall_win11_menu_packages() {
            win11_err = Some(err);
        }

        notify_shell_assoc_changed();
        let status = query_integration_status();

        if let Some(err) = win11_err {
            IntegrationOpResult {
                ok: false,
                action: "unregister_all".to_string(),
                message: format!("HKCU entries removed, but Windows 11 menu removal failed: {err}"),
                error: Some(err),
                status,
            }
        } else {
            IntegrationOpResult {
                ok: true,
                action: "unregister_all".to_string(),
                message: "Removed all MD Reader Windows integrations.".to_string(),
                error: None,
                status,
            }
        }
    }

    fn write_prog_id_keys(icon_val: &str, open_cmd: &str) -> bool {
        let mut ok = true;
        ok &= reg_set_default_sz(r"Software\Classes\MDReader.Markdown", "Markdown Document");
        ok &= reg_set_default_sz(r"Software\Classes\MDReader.Markdown\DefaultIcon", icon_val);
        ok &= reg_set_named_sz(
            r"Software\Classes\MDReader.Markdown\shell\open",
            "Icon",
            icon_val,
        );
        ok &= reg_set_default_sz(
            r"Software\Classes\MDReader.Markdown\shell\open\command",
            open_cmd,
        );
        ok
    }

    fn write_capabilities_keys() -> bool {
        let mut ok = true;
        ok &= reg_set_named_sz(
            r"Software\MDReader\Capabilities",
            "ApplicationName",
            "MD Reader",
        );
        ok &= reg_set_named_sz(
            r"Software\MDReader\Capabilities",
            "ApplicationDescription",
            "Lightweight Markdown Reader & PDF Exporter",
        );
        for ext in MARKDOWN_EXTS {
            ok &= reg_set_named_sz(
                r"Software\MDReader\Capabilities\FileAssociations",
                ext,
                PROG_ID,
            );
        }
        ok &= reg_set_named_sz(
            r"Software\RegisteredApplications",
            "MD Reader",
            r"Software\MDReader\Capabilities",
        );
        ok
    }

    fn write_open_with_and_folder_keys(icon_val: &str, open_cmd: &str, bg_cmd: &str) -> bool {
        let mut ok = true;
        ok &= reg_set_named_sz(
            r"Software\Classes\Applications\md-reader.exe",
            "FriendlyAppName",
            "MD Reader",
        );
        ok &= reg_set_default_sz(
            r"Software\Classes\Applications\md-reader.exe\DefaultIcon",
            icon_val,
        );
        for ext in MARKDOWN_EXTS {
            ok &= reg_set_named_sz(
                r"Software\Classes\Applications\md-reader.exe\SupportedTypes",
                ext,
                "",
            );
            ok &=
                reg_set_empty_binary(&format!(r"Software\Classes\{ext}\OpenWithProgids"), PROG_ID);
        }
        ok &= reg_set_named_sz(
            r"Software\Classes\Applications\md-reader.exe\shell\open",
            "Icon",
            icon_val,
        );
        ok &= reg_set_default_sz(
            r"Software\Classes\Applications\md-reader.exe\shell\open\command",
            open_cmd,
        );

        ok &= write_capabilities_keys();

        reg_delete_tree(r"Software\Classes\Directory\shell\MDViewer");
        reg_delete_tree(r"Software\Classes\Directory\Background\shell\MDViewer");

        ok &= reg_set_default_sz(
            r"Software\Classes\Directory\shell\MDReader",
            "Open with MD Reader",
        );
        ok &= reg_set_named_sz(
            r"Software\Classes\Directory\shell\MDReader",
            "Icon",
            icon_val,
        );
        ok &= reg_set_default_sz(
            r"Software\Classes\Directory\shell\MDReader\command",
            open_cmd,
        );

        ok &= reg_set_default_sz(
            r"Software\Classes\Directory\Background\shell\MDReader",
            "Open with MD Reader",
        );
        ok &= reg_set_named_sz(
            r"Software\Classes\Directory\Background\shell\MDReader",
            "Icon",
            icon_val,
        );
        ok &= reg_set_default_sz(
            r"Software\Classes\Directory\Background\shell\MDReader\command",
            bg_cmd,
        );
        ok
    }

    fn clear_md_defaults_if_owned() {
        for ext in MARKDOWN_EXTS {
            let ext_key = format!(r"Software\Classes\{ext}");
            if let Some(cur) = reg_read_default_sz(HKEY_CURRENT_USER, &ext_key)
                && cur.trim().eq_ignore_ascii_case(PROG_ID)
            {
                reg_delete_value(&ext_key, None);
            }
        }
    }

    fn remove_open_with_and_folder_keys() {
        for ext in MARKDOWN_EXTS {
            reg_delete_value(
                &format!(r"Software\Classes\{ext}\OpenWithProgids"),
                Some(PROG_ID),
            );
        }
        reg_delete_value(r"Software\RegisteredApplications", Some("MD Reader"));
        reg_delete_tree(r"Software\MDReader");
        reg_delete_tree(r"Software\Classes\Applications\md-reader.exe");
        reg_delete_tree(r"Software\Classes\Directory\shell\MDReader");
        reg_delete_tree(r"Software\Classes\Directory\Background\shell\MDReader");
        reg_delete_tree(r"Software\Classes\Directory\shell\MDViewer");
        reg_delete_tree(r"Software\Classes\Directory\Background\shell\MDViewer");
    }

    fn encode_powershell_utf16le_base64(script: &str) -> String {
        const TABLE: &[u8; 64] =
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut bytes = Vec::with_capacity(script.len() * 2);
        for unit in script.encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
        for chunk in bytes.chunks(3) {
            let b0 = chunk[0] as u32;
            let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
            let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
            let triple = (b0 << 16) | (b1 << 8) | b2;
            out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
            out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
            out.push(if chunk.len() > 1 {
                TABLE[((triple >> 6) & 0x3F) as usize] as char
            } else {
                '='
            });
            out.push(if chunk.len() > 2 {
                TABLE[(triple & 0x3F) as usize] as char
            } else {
                '='
            });
        }
        out
    }

    fn ps_single_quote(path: &Path) -> String {
        let s = normalize_display_path(path).to_string_lossy().into_owned();
        format!("'{}'", s.replace('\'', "''"))
    }

    fn install_win11_menu_via_script(bundle: &Win11BundlePaths) -> Result<(), String> {
        // Explicitly do NOT pass -QuietOnCancel so UAC cancellation reports failure accurately.
        let script_arg = bundle.install_script.to_string_lossy().into_owned();
        let app_dir_arg = normalize_display_path(&bundle.app_dir)
            .to_string_lossy()
            .into_owned();

        let output = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-WindowStyle",
                "Hidden",
                "-File",
                &script_arg,
                "-AppDir",
                &app_dir_arg,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("Failed to launch PowerShell: {e}"))?;

        if output.status.success() {
            return Ok(());
        }

        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let detail = if !stderr.is_empty() { stderr } else { stdout };
        if detail.contains("TrustedPeople") || detail.contains("Certificate trust") {
            Err("Windows 11 context menu was not registered: UAC certificate trust prompt was cancelled or denied.".to_string())
        } else if detail.is_empty() {
            Err(format!(
                "Windows 11 context menu installation failed (exit code {:?}).",
                output.status.code()
            ))
        } else {
            Err(format!(
                "Windows 11 context menu installation failed: {detail}"
            ))
        }
    }

    fn uninstall_win11_menu_packages() -> Result<(), String> {
        let script = r#"
$ErrorActionPreference = 'Stop'
foreach ($PkgName in @('MDReader.ShellIntegration', 'MDViewer.ShellIntegration')) {
    Get-AppxPackage -Name $PkgName -ErrorAction SilentlyContinue | Remove-AppxPackage
}
"#;
        let encoded = encode_powershell_utf16le_base64(script);
        let output = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-WindowStyle",
                "Hidden",
                "-EncodedCommand",
                &encoded,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("Failed to launch PowerShell: {e}"))?;

        if output.status.success() {
            notify_shell_assoc_changed();
            Ok(())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            Err(if stderr.is_empty() {
                "Failed to remove MDReader.ShellIntegration Sparse MSIX package.".to_string()
            } else {
                stderr
            })
        }
    }

    fn try_silent_relocate_win11_menu(bundle: &Win11BundlePaths) -> Result<bool, String> {
        let cer_q = ps_single_quote(&bundle.cer);
        let msix_q = ps_single_quote(&bundle.msix);
        let app_q = ps_single_quote(&bundle.app_dir);

        let script = format!(
            r#"
$ErrorActionPreference = 'Stop'
$CerPath = {cer_q}
$MsixPath = {msix_q}
$AppDir = {app_q}
$CertObj = [System.Security.Cryptography.X509Certificates.X509Certificate2]::new($CerPath)
$Thumbprint = $CertObj.Thumbprint
if (-not (Test-Path -LiteralPath ('Cert:\LocalMachine\TrustedPeople\' + $Thumbprint))) {{
    exit 2
}}
Import-Certificate -FilePath $CerPath -CertStoreLocation 'Cert:\CurrentUser\TrustedPeople' | Out-Null
Get-AppxPackage -Name 'MDViewer.ShellIntegration' -ErrorAction SilentlyContinue | Remove-AppxPackage -ErrorAction SilentlyContinue
Get-AppxPackage -Name 'MDReader.ShellIntegration' -ErrorAction SilentlyContinue | Remove-AppxPackage -ErrorAction SilentlyContinue
Add-AppxPackage -Path $MsixPath -ExternalLocation $AppDir
"#
        );

        let encoded = encode_powershell_utf16le_base64(&script);
        let output = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-WindowStyle",
                "Hidden",
                "-EncodedCommand",
                &encoded,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("Failed to launch PowerShell: {e}"))?;

        if output.status.success() {
            Ok(true)
        } else if output.status.code() == Some(2) {
            Ok(false)
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            Err(stderr)
        }
    }

    fn notify_shell_assoc_changed() {
        unsafe {
            SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
        }
    }

    fn reg_key_exists(root: HKEY, subkey: &str) -> bool {
        let wide = to_wide_null(subkey);
        let mut hkey = HKEY::default();
        let err = unsafe { RegOpenKeyExW(root, PCWSTR(wide.as_ptr()), None, KEY_READ, &mut hkey) };
        if err == ERROR_SUCCESS {
            unsafe {
                let _ = RegCloseKey(hkey);
            }
            true
        } else {
            false
        }
    }

    fn reg_enum_subkeys(root: HKEY, subkey: &str) -> Vec<String> {
        let wide = to_wide_null(subkey);
        let mut hkey = HKEY::default();
        if unsafe { RegOpenKeyExW(root, PCWSTR(wide.as_ptr()), None, KEY_READ, &mut hkey) }
            != ERROR_SUCCESS
        {
            return Vec::new();
        }
        let mut names = Vec::new();
        let mut idx = 0u32;
        loop {
            let mut buf = [0u16; 260];
            let mut len = buf.len() as u32;
            let status = unsafe {
                RegEnumKeyExW(
                    hkey,
                    idx,
                    Some(windows::core::PWSTR(buf.as_mut_ptr())),
                    &mut len,
                    None,
                    None,
                    None,
                    None,
                )
            };
            if status != ERROR_SUCCESS {
                break;
            }
            names.push(String::from_utf16_lossy(&buf[..len as usize]));
            idx += 1;
        }
        unsafe {
            let _ = RegCloseKey(hkey);
        }
        names
    }

    fn reg_read_default_sz(root: HKEY, subkey: &str) -> Option<String> {
        reg_read_sz(root, subkey, None)
    }

    fn reg_read_named_sz(root: HKEY, subkey: &str, name: &str) -> Option<String> {
        reg_read_sz(root, subkey, Some(name))
    }

    fn reg_read_sz(root: HKEY, subkey: &str, name: Option<&str>) -> Option<String> {
        let wide = to_wide_null(subkey);
        let mut hkey = HKEY::default();
        if unsafe { RegOpenKeyExW(root, PCWSTR(wide.as_ptr()), None, KEY_READ, &mut hkey) }
            != ERROR_SUCCESS
        {
            return None;
        }
        let wide_name = name.map(to_wide_null);
        let name_ptr = wide_name
            .as_ref()
            .map_or(PCWSTR::null(), |v| PCWSTR(v.as_ptr()));
        let mut byte_len: u32 = 0;
        let mut val_type = REG_VALUE_TYPE::default();
        let status = unsafe {
            RegQueryValueExW(
                hkey,
                name_ptr,
                None,
                Some(&mut val_type),
                None,
                Some(&mut byte_len),
            )
        };
        if status != ERROR_SUCCESS
            || byte_len == 0
            || (val_type != REG_SZ && val_type != REG_EXPAND_SZ)
        {
            unsafe {
                let _ = RegCloseKey(hkey);
            }
            return None;
        }
        let mut buf = vec![0u8; byte_len as usize];
        let status2 = unsafe {
            RegQueryValueExW(
                hkey,
                name_ptr,
                None,
                Some(&mut val_type),
                Some(buf.as_mut_ptr()),
                Some(&mut byte_len),
            )
        };
        unsafe {
            let _ = RegCloseKey(hkey);
        }
        if status2 != ERROR_SUCCESS {
            return None;
        }
        let u16_slice: Vec<u16> = buf
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .take_while(|&w| w != 0)
            .collect();
        Some(String::from_utf16_lossy(&u16_slice))
    }

    fn reg_set_default_sz(subkey: &str, value: &str) -> bool {
        reg_write_sz(subkey, None, value)
    }

    fn reg_set_named_sz(subkey: &str, name: &str, value: &str) -> bool {
        reg_write_sz(subkey, Some(name), value)
    }

    fn reg_write_sz(subkey: &str, name: Option<&str>, value: &str) -> bool {
        let wide_sub = to_wide_null(subkey);
        let mut hkey = HKEY::default();
        let status = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(wide_sub.as_ptr()),
                None,
                PCWSTR::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE | KEY_WRITE,
                None,
                &mut hkey,
                None,
            )
        };
        if status != ERROR_SUCCESS {
            return false;
        }
        let wide_val = to_wide_null(value);
        let bytes: &[u8] =
            unsafe { std::slice::from_raw_parts(wide_val.as_ptr().cast(), wide_val.len() * 2) };
        let wide_name = name.map(to_wide_null);
        let name_ptr = wide_name
            .as_ref()
            .map_or(PCWSTR::null(), |v| PCWSTR(v.as_ptr()));

        let write_res = unsafe { RegSetValueExW(hkey, name_ptr, None, REG_SZ, Some(bytes)) };
        unsafe {
            let _ = RegCloseKey(hkey);
        }
        write_res == ERROR_SUCCESS
    }

    fn reg_set_empty_binary(subkey: &str, name: &str) -> bool {
        let wide_sub = to_wide_null(subkey);
        let mut hkey = HKEY::default();
        let status = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(wide_sub.as_ptr()),
                None,
                PCWSTR::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE | KEY_WRITE,
                None,
                &mut hkey,
                None,
            )
        };
        if status != ERROR_SUCCESS {
            return false;
        }
        let wide_name = to_wide_null(name);
        let write_res = unsafe {
            RegSetValueExW(
                hkey,
                PCWSTR(wide_name.as_ptr()),
                None,
                REG_BINARY,
                Some(&[]),
            )
        };
        unsafe {
            let _ = RegCloseKey(hkey);
        }
        write_res == ERROR_SUCCESS
    }

    fn reg_delete_value(subkey: &str, name: Option<&str>) {
        let wide_sub = to_wide_null(subkey);
        let mut hkey = HKEY::default();
        if unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(wide_sub.as_ptr()),
                None,
                KEY_SET_VALUE,
                &mut hkey,
            )
        } != ERROR_SUCCESS
        {
            return;
        }
        let wide_name = name.map(to_wide_null);
        let name_ptr = wide_name
            .as_ref()
            .map_or(PCWSTR::null(), |v| PCWSTR(v.as_ptr()));
        unsafe {
            let _ = RegDeleteValueW(hkey, name_ptr);
            let _ = RegCloseKey(hkey);
        }
    }

    fn reg_delete_tree(subkey: &str) {
        let wide_sub = to_wide_null(subkey);
        unsafe {
            let _ = RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(wide_sub.as_ptr()));
        }
    }
}

#[cfg(target_os = "windows")]
use win::{
    apply_integration, query_integration_status, repair_stale_registrations,
    unregister_all_integration,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn dummy_status(
        owner_status: IntegrationOwnerStatus,
        owner_installed: bool,
    ) -> IntegrationStatus {
        IntegrationStatus {
            execution_mode: ExecutionMode::Portable,
            current_exe: r"D:\Portable\MD Reader\md-reader.exe".to_string(),
            owner_status,
            registered_exe: None,
            registered_owner_is_installed: owner_installed,
            default_md_enabled: false,
            open_with_folder_enabled: false,
            win11_menu: Win11MenuSupport {
                supported_os: true,
                bundle_present: true,
                installed: false,
                installed_for_current: false,
                registered_location: None,
                reason: None,
            },
            user_choice_prog_id: None,
            user_choice_app_name: None,
            user_choice_locked_to_other: false,
            current_md_default_prog_id: None,
        }
    }

    #[test]
    fn parses_quoted_and_unquoted_shell_commands() {
        assert_eq!(
            parse_exe_from_shell_command(r#""C:\Tools\MD Reader\md-reader.exe" "%1""#),
            Some(PathBuf::from(r"C:\Tools\MD Reader\md-reader.exe"))
        );
        assert_eq!(
            parse_exe_from_shell_command(r#""D:\O'Brien's Apps\md-reader.exe" "%V""#),
            Some(PathBuf::from(r"D:\O'Brien's Apps\md-reader.exe"))
        );
        assert_eq!(
            parse_exe_from_shell_command(r#"D:\md-reader.exe "%V""#),
            Some(PathBuf::from(r"D:\md-reader.exe"))
        );
        assert_eq!(parse_exe_from_shell_command(""), None);
    }

    #[test]
    fn classifies_dev_installed_and_portable_execution_modes() {
        let local_app = Path::new(r"C:\Users\alice\AppData\Local");
        let inno_dir = Path::new(r"D:\Apps\MD Reader\");

        assert_eq!(
            classify_execution_mode(
                Path::new(r"D:\repo\md-reader\target\debug\md-reader.exe"),
                Some(local_app),
                Some(inno_dir),
            ),
            ExecutionMode::Dev
        );
        assert_eq!(
            classify_execution_mode(
                Path::new(r"D:\repo\md-reader\target\release\md-reader.exe"),
                Some(local_app),
                Some(inno_dir),
            ),
            ExecutionMode::Dev
        );
        assert_eq!(
            classify_execution_mode(
                Path::new(r"C:\Users\alice\AppData\Local\Programs\MD Reader\md-reader.exe"),
                Some(local_app),
                None,
            ),
            ExecutionMode::Installed
        );
        assert_eq!(
            classify_execution_mode(
                Path::new(r"D:\Apps\MD Reader\md-reader.exe"),
                Some(local_app),
                Some(inno_dir),
            ),
            ExecutionMode::Installed
        );
        assert_eq!(
            classify_execution_mode(
                Path::new(r"D:\repo\md-reader\dist\portable\app\md-reader.exe"),
                Some(local_app),
                Some(inno_dir),
            ),
            ExecutionMode::Portable
        );
        assert_eq!(
            classify_execution_mode(
                Path::new(r"E:\USB\Baelz's Tools\md-reader.exe"),
                Some(local_app),
                Some(inno_dir),
            ),
            ExecutionMode::Portable
        );
    }

    #[test]
    fn gates_first_run_prompt_strictly() {
        let not_set = dummy_status(IntegrationOwnerStatus::NotSet, false);
        assert!(should_show_first_run_prompt(
            ExecutionMode::Portable,
            false,
            false,
            false,
            &not_set
        ));

        // Excluded modes & flags
        assert!(!should_show_first_run_prompt(
            ExecutionMode::Dev,
            false,
            false,
            false,
            &not_set
        ));
        assert!(!should_show_first_run_prompt(
            ExecutionMode::Installed,
            false,
            false,
            false,
            &not_set
        ));
        assert!(!should_show_first_run_prompt(
            ExecutionMode::Portable,
            true,
            false,
            false,
            &not_set
        ));
        assert!(!should_show_first_run_prompt(
            ExecutionMode::Portable,
            false,
            true,
            false,
            &not_set
        ));
        assert!(!should_show_first_run_prompt(
            ExecutionMode::Portable,
            false,
            false,
            true,
            &not_set
        ));

        // Excluded when already registered to current exe or owned by installed copy
        let active = dummy_status(IntegrationOwnerStatus::Active, false);
        assert!(!should_show_first_run_prompt(
            ExecutionMode::Portable,
            false,
            false,
            false,
            &active
        ));

        let owned_by_installed = dummy_status(IntegrationOwnerStatus::OtherPath, true);
        assert!(!should_show_first_run_prompt(
            ExecutionMode::Portable,
            false,
            false,
            false,
            &owned_by_installed
        ));
    }

    #[test]
    fn resolves_user_choice_latest_precedence_and_lock_state() {
        assert_eq!(
            select_effective_user_choice_prog_id(Some("VSCode.md"), Some("MDReader.Markdown")),
            Some("VSCode.md".to_string())
        );
        assert_eq!(
            select_effective_user_choice_prog_id(None, Some("Applications\\Notepad.exe")),
            Some("Applications\\Notepad.exe".to_string())
        );
        assert_eq!(select_effective_user_choice_prog_id(Some(" "), None), None);

        assert!(is_prog_id_locked_to_other(Some("VSCode.md")));
        assert!(!is_prog_id_locked_to_other(Some("MDReader.Markdown")));
        assert!(!is_prog_id_locked_to_other(Some("mdreader.markdown")));
        assert!(!is_prog_id_locked_to_other(None));
    }

    #[test]
    fn resolves_conflicting_win11_registered_exe_even_when_hkcu_matches_current() {
        let cur = Path::new(r"D:\Portable\md-reader.exe");
        let win11_other = Win11MenuSupport {
            supported_os: true,
            bundle_present: true,
            installed: true,
            installed_for_current: false,
            registered_location: Some(
                r"C:\Users\alice\AppData\Local\Programs\MD Reader".to_string(),
            ),
            reason: None,
        };
        let (owner, reg_exe) =
            resolve_owner_and_registered_exe(cur, &[cur.to_path_buf()], &win11_other);
        assert_eq!(owner, IntegrationOwnerStatus::OtherPath);
        assert_eq!(
            reg_exe,
            Some(PathBuf::from(
                r"C:\Users\alice\AppData\Local\Programs\MD Reader\md-reader.exe"
            ))
        );
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn queries_live_windows_registry_without_error() {
        let status = query_integration_status();
        assert!(!status.current_exe.is_empty());
    }
}
