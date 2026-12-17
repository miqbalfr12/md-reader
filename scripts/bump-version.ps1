param(
    [string]$Version = "",
    [switch]$VerifyOnly,
    [switch]$DryRun
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot

$SemVerPattern = '^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*)(?:\.(?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*))*))?$'

function Read-Utf8NoBom([string]$Path) {
    return [System.IO.File]::ReadAllText($Path, [System.Text.UTF8Encoding]::new($false))
}

function Write-Utf8NoBom([string]$Path, [string]$Content) {
    [System.IO.File]::WriteAllText($Path, $Content, [System.Text.UTF8Encoding]::new($false))
}

function Update-PackageTomlVersion([string]$Content, [string]$NewVersion) {
    $pattern = '(?ms)(^\[package\].*?^version\s*=\s*")([^"]+)(")'
    $m = [regex]::Match($Content, $pattern)
    if (-not $m.Success) { throw "Could not locate [package] version in Cargo.toml" }
    return [regex]::Replace($Content, $pattern, "`${1}$NewVersion`${3}", 1)
}

function Get-PackageTomlVersion([string]$Content) {
    $m = [regex]::Match($Content, '(?ms)^\[package\].*?^version\s*=\s*"([^"]+)"')
    if (-not $m.Success) { return $null }
    return $m.Groups[1].Value
}

function Update-CargoLockVersion([string]$Content, [string]$PackageName, [string]$NewVersion) {
    $escaped = [regex]::Escape($PackageName)
    $pattern = "(?ms)(\[\[package\]\]\r?\nname\s*=\s*`"$escaped`"\r?\nversion\s*=\s*`")([^`"]+)(`")"
    $m = [regex]::Match($Content, $pattern)
    if (-not $m.Success) { throw "Could not locate package '$PackageName' in Cargo.lock" }
    return [regex]::Replace($Content, $pattern, "`${1}$NewVersion`${3}", 1)
}

function Get-CargoLockVersion([string]$Content, [string]$PackageName) {
    $escaped = [regex]::Escape($PackageName)
    $pattern = "(?ms)\[\[package\]\]\r?\nname\s*=\s*`"$escaped`"\r?\nversion\s*=\s*`"([^`"]+)`""
    $m = [regex]::Match($Content, $pattern)
    if (-not $m.Success) { return $null }
    return $m.Groups[1].Value
}

$RootCargoPath = Join-Path $Root "Cargo.toml"
$RootLockPath = Join-Path $Root "Cargo.lock"
$ShellCargoPath = Join-Path $Root "shell-ext\Cargo.toml"
$ShellLockPath = Join-Path $Root "shell-ext\Cargo.lock"
$IssPath = Join-Path $Root "installer\md-reader.iss"
$AppxPath = Join-Path $Root "shell-ext\package\AppxManifest.xml"
$IndexHtmlPath = Join-Path $Root "assets\ui\index.html"
$ChangelogPath = Join-Path $Root "CHANGELOG.md"

if ([string]::IsNullOrWhiteSpace($Version)) {
    if ($VerifyOnly) {
        $Version = Get-PackageTomlVersion (Read-Utf8NoBom $RootCargoPath)
        if (-not $Version) { throw "Could not read version from $RootCargoPath" }
    } else {
        throw "Specify -Version X.Y.Z (e.g. -Version 0.2.0) or -VerifyOnly."
    }
}

$CleanVersion = $Version.Trim().TrimStart('v', 'V')
$SemVerMatch = [regex]::Match($CleanVersion, $SemVerPattern)
if (-not $SemVerMatch.Success) {
    throw "Invalid SemVer '$Version'. Expected MAJOR.MINOR.PATCH[-prerelease] (e.g. 0.2.0 or 0.2.0-beta.1)."
}

$Major = $SemVerMatch.Groups[1].Value
$Minor = $SemVerMatch.Groups[2].Value
$Patch = $SemVerMatch.Groups[3].Value
$MsixVersion = "$Major.$Minor.$Patch.0"

if ($VerifyOnly) {
    $mismatches = @()

    $vRootCargo = Get-PackageTomlVersion (Read-Utf8NoBom $RootCargoPath)
    if ($vRootCargo -ne $CleanVersion) { $mismatches += "Cargo.toml ($vRootCargo != $CleanVersion)" }

    $vRootLock = Get-CargoLockVersion (Read-Utf8NoBom $RootLockPath) "md-reader"
    if ($vRootLock -ne $CleanVersion) { $mismatches += "Cargo.lock md-reader ($vRootLock != $CleanVersion)" }

    $vShellCargo = Get-PackageTomlVersion (Read-Utf8NoBom $ShellCargoPath)
    if ($vShellCargo -ne $CleanVersion) { $mismatches += "shell-ext/Cargo.toml ($vShellCargo != $CleanVersion)" }

    $vShellLock = Get-CargoLockVersion (Read-Utf8NoBom $ShellLockPath) "md_shell_ext"
    if ($vShellLock -ne $CleanVersion) { $mismatches += "shell-ext/Cargo.lock md_shell_ext ($vShellLock != $CleanVersion)" }

    $issText = Read-Utf8NoBom $IssPath
    $issMatch = [regex]::Match($issText, '(?m)^[ \t]*#define[ \t]+AppVersion[ \t]+"([^"]+)"')
    $vIss = if ($issMatch.Success) { $issMatch.Groups[1].Value } else { $null }
    if ($vIss -ne $CleanVersion) { $mismatches += "installer/md-reader.iss ($vIss != $CleanVersion)" }

    $appxText = Read-Utf8NoBom $AppxPath
    $appxMatch = [regex]::Match($appxText, '(?ms)<Identity\b[^>]*\bVersion="([^"]+)"')
    $vAppx = if ($appxMatch.Success) { $appxMatch.Groups[1].Value } else { $null }
    if ($vAppx -ne $MsixVersion) { $mismatches += "shell-ext/package/AppxManifest.xml ($vAppx != $MsixVersion)" }

    $htmlText = Read-Utf8NoBom $IndexHtmlPath
    $htmlMatch = [regex]::Match($htmlText, 'id="appVersionLabel"[^>]*>v([^<]+)</span>')
    $vHtml = if ($htmlMatch.Success) { $htmlMatch.Groups[1].Value } else { $null }
    if ($vHtml -ne $CleanVersion) { $mismatches += "assets/ui/index.html ($vHtml != $CleanVersion)" }

    if ($mismatches.Count -gt 0) {
        throw ("Version sync verification FAILED for $CleanVersion`:`n - " + ($mismatches -join "`n - "))
    }

    Write-Host "Version sync OK: all manifests and lockfiles match $CleanVersion (MSIX: $MsixVersion)."
    exit 0
}

# Apply synchronized updates
$updates = @(
    @{
        Path = $RootCargoPath
        Next = Update-PackageTomlVersion (Read-Utf8NoBom $RootCargoPath) $CleanVersion
    },
    @{
        Path = $RootLockPath
        Next = Update-CargoLockVersion (Read-Utf8NoBom $RootLockPath) "md-reader" $CleanVersion
    },
    @{
        Path = $ShellCargoPath
        Next = Update-PackageTomlVersion (Read-Utf8NoBom $ShellCargoPath) $CleanVersion
    },
    @{
        Path = $ShellLockPath
        Next = Update-CargoLockVersion (Read-Utf8NoBom $ShellLockPath) "md_shell_ext" $CleanVersion
    },
    @{
        Path = $IssPath
        Next = [regex]::Replace(
            (Read-Utf8NoBom $IssPath),
            '(?m)^([ \t]*#define[ \t]+AppVersion[ \t]+")([^"]+)(")',
            "`${1}$CleanVersion`${3}",
            1
        )
    },
    @{
        Path = $AppxPath
        Next = [regex]::Replace(
            (Read-Utf8NoBom $AppxPath),
            '(?ms)(<Identity\b[^>]*\bVersion=")([^"]+)(")',
            "`${1}$MsixVersion`${3}",
            1
        )
    },
    @{
        Path = $IndexHtmlPath
        Next = [regex]::Replace(
            (Read-Utf8NoBom $IndexHtmlPath),
            '(id="appVersionLabel"[^>]*>v)([^<]+)(</span>)',
            "`${1}$CleanVersion`${3}",
            1
        )
    }
)

foreach ($u in $updates) {
    if ($DryRun) {
        Write-Host "[DryRun] Would update $($u.Path) -> $CleanVersion"
    } else {
        Write-Utf8NoBom $u.Path $u.Next
        Write-Host "Updated $($u.Path)"
    }
}

if (Test-Path $ChangelogPath) {
    $changelog = Read-Utf8NoBom $ChangelogPath
    $escapedVer = [regex]::Escape($CleanVersion)
    if ($changelog -notmatch "(?m)^## \[$escapedVer\]") {
        Write-Warning "CHANGELOG.md does not yet contain a '## [$CleanVersion] - YYYY-MM-DD' section. Update CHANGELOG.md before tagging v$CleanVersion."
    }
}

Write-Host ""
Write-Host "Version bumped to $CleanVersion (MSIX Identity: $MsixVersion)."
Write-Host "Next steps:"
Write-Host "  1. Update CHANGELOG.md with release notes for [$CleanVersion]"
Write-Host "  2. Verify: powershell -ExecutionPolicy Bypass -File scripts/bump-version.ps1 -VerifyOnly"
Write-Host "  3. Run tests/fmt/clippy, then commit and tag:"
Write-Host "     git add -A"
Write-Host "     git commit -m `"Release v$CleanVersion`""
Write-Host "     git tag v$CleanVersion"
Write-Host "     git push origin main --follow-tags"
