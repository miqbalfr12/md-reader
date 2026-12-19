use crate::events::AppEvent;
use crate::markdown;
use serde::Serialize;
use std::cmp::Ordering;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use tao::event_loop::EventLoopProxy;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

pub const GITHUB_REPO: &str = match option_env!("MD_READER_GITHUB_REPO") {
    Some(val) if !val.is_empty() => val,
    _ => "miqbalfr12/md-reader",
};

pub const AUTO_CHECK_COOLDOWN_SECS: u64 = 24 * 60 * 60;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct UpdateAsset {
    pub name: String,
    pub download_url: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub release_title: Option<String>,
    pub release_notes_html: Option<String>,
    pub release_notes_raw: Option<String>,
    pub published_at: Option<String>,
    pub prerelease: bool,
    pub release_url: String,
    pub installer_asset: Option<UpdateAsset>,
    pub portable_asset: Option<UpdateAsset>,
    pub checksums_asset: Option<UpdateAsset>,
    pub is_manual: bool,
    pub checked_at_epoch: u64,
    pub error: Option<String>,
}

pub fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn is_auto_check_due(auto_enabled: bool, last_check: Option<u64>, now_epoch: u64) -> bool {
    if !auto_enabled {
        return false;
    }
    match last_check {
        None => true,
        Some(prev) => now_epoch.saturating_sub(prev) >= AUTO_CHECK_COOLDOWN_SECS,
    }
}

pub fn spawn_update_check(proxy: EventLoopProxy<AppEvent>, is_manual: bool) {
    std::thread::spawn(move || {
        let result = fetch_latest_release(is_manual);
        let _ = proxy.send_event(AppEvent::UpdateCheckFinished(Box::new(result)));
    });
}

fn error_result(
    fallback_url: String,
    is_manual: bool,
    checked_at_epoch: u64,
    msg: String,
) -> UpdateCheckResult {
    UpdateCheckResult {
        current_version: APP_VERSION.to_string(),
        latest_version: None,
        update_available: false,
        release_title: None,
        release_notes_html: None,
        release_notes_raw: None,
        published_at: None,
        prerelease: false,
        release_url: fallback_url,
        installer_asset: None,
        portable_asset: None,
        checksums_asset: None,
        is_manual,
        checked_at_epoch,
        error: Some(msg),
    }
}

const HTTP_STATUS_MARKER: &str = "\n__MDREADER_HTTP_STATUS__:";

fn split_http_status_output(raw: &[u8]) -> (&[u8], Option<u16>) {
    let text = String::from_utf8_lossy(raw);
    if let Some(pos) = text.rfind(HTTP_STATUS_MARKER) {
        let status_str = text[pos + HTTP_STATUS_MARKER.len()..].trim();
        let status = status_str.parse::<u16>().ok();
        return (&raw[..pos], status);
    }
    (raw, None)
}

fn parse_release_tag_from_redirect_url(url: &str) -> Option<String> {
    let marker = "/releases/tag/";
    let idx = url.find(marker)?;
    let tag = url[idx + marker.len()..]
        .split(['?', '#'])
        .next()
        .unwrap_or("")
        .trim();
    if tag.is_empty() {
        None
    } else {
        Some(tag.to_string())
    }
}

fn build_fallback_release_result(
    tag: &str,
    current_version: &str,
    is_manual: bool,
    checked_at_epoch: u64,
) -> UpdateCheckResult {
    let clean_latest = normalize_version_str(tag);
    let update_available = is_newer_version(current_version, tag);
    let release_url = format!("https://github.com/{GITHUB_REPO}/releases/tag/{tag}");
    let download_base = format!("https://github.com/{GITHUB_REPO}/releases/download/{tag}");
    let parsed_latest = parse_semver(&clean_latest);
    let prerelease = parsed_latest
        .as_ref()
        .is_some_and(|v| !v.prerelease.is_empty());
    let note = "GitHub REST API rate limit exceeded; latest version resolved via GitHub Releases web redirect.";

    UpdateCheckResult {
        current_version: current_version.to_string(),
        latest_version: Some(clean_latest.clone()),
        update_available,
        release_title: Some(format!("MD Reader v{clean_latest}")),
        release_notes_html: Some(markdown::render_markdown(note, None).html),
        release_notes_raw: Some(note.to_string()),
        published_at: None,
        prerelease,
        release_url,
        installer_asset: Some(UpdateAsset {
            name: format!("md-reader-v{clean_latest}-win64-setup.exe"),
            download_url: format!("{download_base}/md-reader-v{clean_latest}-win64-setup.exe"),
            size_bytes: 0,
        }),
        portable_asset: Some(UpdateAsset {
            name: format!("md-reader-v{clean_latest}-win64-portable.zip"),
            download_url: format!("{download_base}/md-reader-v{clean_latest}-win64-portable.zip"),
            size_bytes: 0,
        }),
        checksums_asset: Some(UpdateAsset {
            name: "SHA256SUMS.txt".to_string(),
            download_url: format!("{download_base}/SHA256SUMS.txt"),
            size_bytes: 0,
        }),
        is_manual,
        checked_at_epoch,
        error: None,
    }
}

fn fetch_latest_release_via_web_redirect(
    fallback_url: &str,
    is_manual: bool,
    checked_at_epoch: u64,
) -> Option<UpdateCheckResult> {
    let web_latest_url = format!("{fallback_url}/latest");
    let mut cmd = Command::new("curl.exe");
    cmd.args([
        "-sSI",
        "--max-time",
        "10",
        "-o",
        "NUL",
        "-w",
        "%{http_code}\n%{redirect_url}",
        &web_latest_url,
    ]);

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }

    let text = String::from_utf8_lossy(&output.stdout);
    let mut lines = text.lines();
    let status: u16 = lines.next()?.trim().parse().ok()?;
    let redirect_url = lines.next().unwrap_or("").trim();
    if !(300..400).contains(&status) {
        return None;
    }
    let tag = parse_release_tag_from_redirect_url(redirect_url)?;
    Some(build_fallback_release_result(
        &tag,
        APP_VERSION,
        is_manual,
        checked_at_epoch,
    ))
}

fn fetch_latest_release(is_manual: bool) -> UpdateCheckResult {
    let api_url = format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest");
    let fallback_url = format!("https://github.com/{GITHUB_REPO}/releases");
    let checked_at_epoch = now_epoch_secs();

    let mut cmd = Command::new("curl.exe");
    cmd.args([
        "-sSL",
        "--max-time",
        "10",
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        "User-Agent: md-reader",
        "-w",
        "\n__MDREADER_HTTP_STATUS__:%{http_code}",
        &api_url,
    ]);

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let output = match cmd.output() {
        Ok(o) => o,
        Err(err) => {
            return error_result(
                fallback_url,
                is_manual,
                checked_at_epoch,
                format!("Failed to check updates: {err}"),
            );
        }
    };

    if !output.status.success() {
        return error_result(
            fallback_url,
            is_manual,
            checked_at_epoch,
            "Could not reach GitHub Releases (offline or network error).".to_string(),
        );
    }

    let (body_bytes, http_status) = split_http_status_output(&output.stdout);
    match http_status {
        Some(200) => {}
        Some(403) | Some(429) => {
            if let Some(res) =
                fetch_latest_release_via_web_redirect(&fallback_url, is_manual, checked_at_epoch)
            {
                return res;
            }
            return error_result(
                fallback_url,
                is_manual,
                checked_at_epoch,
                "GitHub API rate limit exceeded (HTTP 403). Please try again later or open Releases in your browser.".to_string(),
            );
        }
        Some(404) => {
            return error_result(
                fallback_url,
                is_manual,
                checked_at_epoch,
                "No published releases found on GitHub yet.".to_string(),
            );
        }
        Some(code) => {
            return error_result(
                fallback_url,
                is_manual,
                checked_at_epoch,
                format!("GitHub Releases returned HTTP {code}."),
            );
        }
        None => {
            return error_result(
                fallback_url,
                is_manual,
                checked_at_epoch,
                "Could not reach GitHub Releases (offline or network error).".to_string(),
            );
        }
    }

    let Ok(json) = serde_json::from_slice::<serde_json::Value>(body_bytes) else {
        return error_result(
            fallback_url,
            is_manual,
            checked_at_epoch,
            "Invalid response from GitHub Releases API.".to_string(),
        );
    };

    parse_github_release_json(
        &json,
        APP_VERSION,
        &fallback_url,
        is_manual,
        checked_at_epoch,
    )
}

pub fn parse_github_release_json(
    json: &serde_json::Value,
    current_version: &str,
    fallback_url: &str,
    is_manual: bool,
    checked_at_epoch: u64,
) -> UpdateCheckResult {
    let tag = json["tag_name"].as_str().unwrap_or("").trim();
    let html_url = json["html_url"]
        .as_str()
        .map(str::trim)
        .filter(|s| s.starts_with("https://") || s.starts_with("http://"))
        .unwrap_or(fallback_url)
        .to_string();

    if tag.is_empty() {
        return UpdateCheckResult {
            current_version: current_version.to_string(),
            latest_version: None,
            update_available: false,
            release_title: None,
            release_notes_html: None,
            release_notes_raw: None,
            published_at: None,
            prerelease: false,
            release_url: html_url,
            installer_asset: None,
            portable_asset: None,
            checksums_asset: None,
            is_manual,
            checked_at_epoch,
            error: Some("No release tag found.".to_string()),
        };
    }

    let clean_latest = normalize_version_str(tag);
    let update_available = is_newer_version(current_version, tag);

    let release_title = json["name"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| Some(format!("MD Reader v{clean_latest}")));

    let raw_body = json["body"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let release_notes_html = raw_body
        .as_deref()
        .map(|md| markdown::render_markdown(md, None).html);

    let published_at = json["published_at"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let parsed_latest = parse_semver(&clean_latest);
    let prerelease = json["prerelease"].as_bool().unwrap_or(false)
        || parsed_latest
            .as_ref()
            .is_some_and(|v| !v.prerelease.is_empty());

    let mut installer_asset: Option<UpdateAsset> = None;
    let mut portable_asset: Option<UpdateAsset> = None;
    let mut checksums_asset: Option<UpdateAsset> = None;

    if let Some(assets) = json["assets"].as_array() {
        for item in assets {
            let Some(name) = item["name"]
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            else {
                continue;
            };
            let Some(url) = item["browser_download_url"]
                .as_str()
                .map(str::trim)
                .filter(|s| s.starts_with("https://") || s.starts_with("http://"))
            else {
                continue;
            };
            let size_bytes = item["size"].as_u64().unwrap_or(0);
            let lower = name.to_ascii_lowercase();
            let asset = UpdateAsset {
                name: name.to_string(),
                download_url: url.to_string(),
                size_bytes,
            };

            if lower.ends_with(".exe") {
                if installer_asset.is_none() || lower.contains("setup") {
                    installer_asset = Some(asset);
                }
            } else if lower.ends_with(".zip") {
                if portable_asset.is_none() || lower.contains("portable") {
                    portable_asset = Some(asset);
                }
            } else if lower == "sha256sums.txt" || lower.contains("sha256") {
                checksums_asset = Some(asset);
            }
        }
    }

    UpdateCheckResult {
        current_version: current_version.to_string(),
        latest_version: Some(clean_latest),
        update_available,
        release_title,
        release_notes_html,
        release_notes_raw: raw_body,
        published_at,
        prerelease,
        release_url: html_url,
        installer_asset,
        portable_asset,
        checksums_asset,
        is_manual,
        checked_at_epoch,
        error: None,
    }
}

pub fn normalize_version_str(raw: &str) -> String {
    raw.trim().trim_start_matches(['v', 'V']).to_string()
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PrereleaseId {
    Numeric(u64),
    AlphaNumeric(String),
}

impl Ord for PrereleaseId {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Numeric(a), Self::Numeric(b)) => a.cmp(b),
            (Self::Numeric(_), Self::AlphaNumeric(_)) => Ordering::Less,
            (Self::AlphaNumeric(_), Self::Numeric(_)) => Ordering::Greater,
            (Self::AlphaNumeric(a), Self::AlphaNumeric(b)) => a.cmp(b),
        }
    }
}

impl PartialOrd for PrereleaseId {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SemVer {
    major: u64,
    minor: u64,
    patch: u64,
    prerelease: Vec<PrereleaseId>,
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch)) {
            Ordering::Equal => {}
            non_eq => return non_eq,
        }

        match (self.prerelease.is_empty(), other.prerelease.is_empty()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => {
                for (a, b) in self.prerelease.iter().zip(other.prerelease.iter()) {
                    match a.cmp(b) {
                        Ordering::Equal => continue,
                        non_eq => return non_eq,
                    }
                }
                self.prerelease.len().cmp(&other.prerelease.len())
            }
        }
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn parse_numeric_ident(s: &str) -> Option<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if s.len() > 1 && s.starts_with('0') {
        return None;
    }
    s.parse::<u64>().ok()
}

fn parse_semver(raw: &str) -> Option<SemVer> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    if trimmed.is_empty() {
        return None;
    }

    // Build metadata (`+...`) is ignored in SemVer precedence, but if `+` is present
    // it must consist of dot-separated non-empty `[0-9A-Za-z-]+` identifiers.
    let without_build = match trimmed.split_once('+') {
        Some((before, build)) => {
            if build.is_empty()
                || build.split('.').any(|part| {
                    part.is_empty() || !part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                })
            {
                return None;
            }
            before
        }
        None => trimmed,
    };

    let (core, pre_raw) = match without_build.split_once('-') {
        Some((c, p)) => {
            if p.is_empty() {
                return None;
            }
            (c, Some(p))
        }
        None => (without_build, None),
    };

    let mut core_parts = core.split('.');
    let major = parse_numeric_ident(core_parts.next()?)?;
    let minor = parse_numeric_ident(core_parts.next()?)?;
    let patch = parse_numeric_ident(core_parts.next()?)?;
    if core_parts.next().is_some() {
        return None;
    }

    let mut prerelease = Vec::new();
    if let Some(pre) = pre_raw {
        for part in pre.split('.') {
            if part.is_empty() || !part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
                return None;
            }
            if part.bytes().all(|b| b.is_ascii_digit()) {
                let num = parse_numeric_ident(part)?;
                prerelease.push(PrereleaseId::Numeric(num));
            } else {
                prerelease.push(PrereleaseId::AlphaNumeric(part.to_string()));
            }
        }
    }

    Some(SemVer {
        major,
        minor,
        patch,
        prerelease,
    })
}

/// Compare two SemVer 2.0.0 version strings (`0.1.0` vs `v0.2.0` / `V0.2.0-beta.1+build`).
pub fn compare_semver(a: &str, b: &str) -> Option<Ordering> {
    Some(parse_semver(a)?.cmp(&parse_semver(b)?))
}

/// Returns true iff `candidate` is strictly newer than `current` under SemVer 2.0.0 rules.
pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    matches!(compare_semver(candidate, current), Some(Ordering::Greater))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions_accurately() {
        assert!(is_newer_version("0.1.0", "v0.2.0"));
        assert!(is_newer_version("0.1.0", "V0.2.0"));
        assert!(is_newer_version("0.1.2", "v0.1.10"));
        assert!(is_newer_version("0.1.0", "1.0.0"));
        assert!(!is_newer_version("0.2.0", "v0.2.0"));
        assert!(!is_newer_version("0.2.0", "v0.1.9"));
        assert!(is_newer_version("0.2.0-beta.1", "v0.2.0"));
        assert!(!is_newer_version("0.2.0", "v0.2.0-beta.1"));
    }

    #[test]
    fn enforces_semver_prerelease_and_build_metadata_precedence() {
        let chain = [
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0-beta.2",
            "1.0.0-beta.11",
            "1.0.0-rc.1",
            "1.0.0",
        ];
        for pair in chain.windows(2) {
            assert!(
                is_newer_version(pair[0], pair[1]),
                "{} should be newer than {}",
                pair[1],
                pair[0]
            );
            assert!(
                !is_newer_version(pair[1], pair[0]),
                "{} should NOT be newer than {}",
                pair[0],
                pair[1]
            );
        }

        // Numeric prerelease identifiers sort lower than alphanumeric
        assert!(is_newer_version("1.0.0-1", "1.0.0-alpha"));

        // Build metadata must not affect precedence and must still be valid SemVer 2.0.0
        assert_eq!(
            compare_semver("0.2.0+build.1", "v0.2.0+build.99"),
            Some(Ordering::Equal)
        );
        assert!(!is_newer_version("0.2.0+build.1", "0.2.0+build.2"));
        assert!(!is_newer_version("0.1.0", "0.2.0+build..1"));
        assert!(!is_newer_version("0.1.0", "0.2.0+bad!char"));
        assert!(!is_newer_version("0.1.0", "0.2.0+a+b"));

        // Invalid versions are rejected cleanly
        assert!(!is_newer_version("0.1.0", ""));
        assert!(!is_newer_version("0.1.0", "1.2"));
        assert!(!is_newer_version("0.1.0", "1.2.3.4"));
        assert!(!is_newer_version("0.1.0", "01.2.3"));
        assert!(!is_newer_version("0.1.0", "1.2.3-"));
        assert!(!is_newer_version("0.1.0", "1.2.3+"));
    }

    #[test]
    fn hyphen_in_build_metadata_does_not_mark_release_as_prerelease() {
        let payload = serde_json::json!({
            "tag_name": "v0.2.0+win64-msvc",
            "prerelease": false,
            "html_url": "https://github.com/miqbalfr12/md-reader/releases/tag/v0.2.0+win64-msvc",
            "body": "Stable build",
            "assets": []
        });
        let parsed = parse_github_release_json(
            &payload,
            "0.1.0",
            "https://github.com/miqbalfr12/md-reader/releases",
            false,
            1_765_000_000,
        );
        assert!(parsed.update_available);
        assert!(!parsed.prerelease);
    }

    #[test]
    fn parses_github_release_metadata_assets_and_markdown_notes() {
        let payload = serde_json::json!({
            "tag_name": "v0.2.0",
            "name": "MD Reader v0.2.0 — Rich Updates",
            "published_at": "2026-12-20T10:15:00Z",
            "prerelease": false,
            "html_url": "https://github.com/miqbalfr12/md-reader/releases/tag/v0.2.0",
            "body": "## What's New\n\n- Added **auto-update** badge\n- Fixed `PDF` margin edge case",
            "assets": [
                {
                    "name": "md-reader-v0.2.0-win64-setup.exe",
                    "browser_download_url": "https://github.com/miqbalfr12/md-reader/releases/download/v0.2.0/md-reader-v0.2.0-win64-setup.exe",
                    "size": 6710886
                },
                {
                    "name": "md-reader-v0.2.0-win64-portable.zip",
                    "browser_download_url": "https://github.com/miqbalfr12/md-reader/releases/download/v0.2.0/md-reader-v0.2.0-win64-portable.zip",
                    "size": 5980000
                },
                {
                    "name": "SHA256SUMS.txt",
                    "browser_download_url": "https://github.com/miqbalfr12/md-reader/releases/download/v0.2.0/SHA256SUMS.txt",
                    "size": 256
                }
            ]
        });

        let parsed = parse_github_release_json(
            &payload,
            "0.1.0",
            "https://github.com/miqbalfr12/md-reader/releases",
            true,
            1_765_000_000,
        );

        assert!(parsed.update_available);
        assert_eq!(parsed.latest_version.as_deref(), Some("0.2.0"));
        assert_eq!(
            parsed.release_title.as_deref(),
            Some("MD Reader v0.2.0 — Rich Updates")
        );
        assert_eq!(parsed.published_at.as_deref(), Some("2026-12-20T10:15:00Z"));
        assert!(!parsed.prerelease);
        assert!(
            parsed
                .release_notes_html
                .as_deref()
                .is_some_and(|h| h.contains("<h2") && h.contains("<strong>auto-update</strong>"))
        );
        assert_eq!(
            parsed.installer_asset.as_ref().map(|a| a.name.as_str()),
            Some("md-reader-v0.2.0-win64-setup.exe")
        );
        assert_eq!(
            parsed.portable_asset.as_ref().map(|a| a.size_bytes),
            Some(5_980_000)
        );
        assert_eq!(
            parsed.checksums_asset.as_ref().map(|a| a.name.as_str()),
            Some("SHA256SUMS.txt")
        );
        assert!(parsed.is_manual);
        assert!(parsed.error.is_none());
    }

    #[test]
    fn enforces_24h_auto_check_cooldown() {
        assert!(!is_auto_check_due(false, None, 10_000));
        assert!(is_auto_check_due(true, None, 10_000));
        assert!(!is_auto_check_due(
            true,
            Some(10_000),
            10_000 + AUTO_CHECK_COOLDOWN_SECS - 1
        ));
        assert!(is_auto_check_due(
            true,
            Some(10_000),
            10_000 + AUTO_CHECK_COOLDOWN_SECS
        ));
    }

    #[test]
    fn splits_http_status_and_parses_web_redirect_fallback() {
        let raw = b"{\"message\":\"rate limit\"}\n__MDREADER_HTTP_STATUS__:403\n";
        let (body, status) = split_http_status_output(raw);
        assert_eq!(body, b"{\"message\":\"rate limit\"}");
        assert_eq!(status, Some(403));

        let tag = parse_release_tag_from_redirect_url(
            "https://github.com/miqbalfr12/md-reader/releases/tag/v0.2.0?foo=1",
        );
        assert_eq!(tag.as_deref(), Some("v0.2.0"));

        let res = build_fallback_release_result("v0.2.0", "0.1.0", true, 1_765_000_000);
        assert!(res.update_available);
        assert_eq!(res.latest_version.as_deref(), Some("0.2.0"));
        assert_eq!(
            res.release_url,
            "https://github.com/miqbalfr12/md-reader/releases/tag/v0.2.0"
        );
        assert!(res.error.is_none());
    }
}
