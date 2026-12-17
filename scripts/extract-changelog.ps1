param(
    [Parameter(Mandatory = $true)]
    [string]$Version,
    [string]$ChangelogPath = "",
    [string]$OutPath = "",
    [switch]$AllowMissing
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot

if ([string]::IsNullOrWhiteSpace($ChangelogPath)) {
    $ChangelogPath = Join-Path $Root "CHANGELOG.md"
}
if (-not (Test-Path $ChangelogPath)) {
    throw "Changelog not found at $ChangelogPath"
}

$CleanVersion = $Version.Trim().TrimStart('v', 'V')
$EscapedVersion = [regex]::Escape($CleanVersion)
$Lines = [System.IO.File]::ReadAllLines($ChangelogPath, [System.Text.UTF8Encoding]::new($false))

$Capturing = $false
$Captured = New-Object System.Collections.Generic.List[string]

foreach ($line in $Lines) {
    if (-not $Capturing) {
        if ($line -match "^## \[$EscapedVersion\](?:\s+-\s+.*)?$") {
            $Capturing = $true
        }
        continue
    }

    if ($line -match '^## \[' -or $line -match '^\[[^\]]+\]:\s+https?://') {
        break
    }

    $Captured.Add($line)
}

if (-not $Capturing) {
    Write-Host "No CHANGELOG.md entry found for version $CleanVersion."
    if ($AllowMissing) { exit 0 }
    exit 1
}

$Body = ($Captured -join "`n").Trim()
if ([string]::IsNullOrWhiteSpace($Body)) {
    Write-Host "CHANGELOG.md entry for $CleanVersion is empty."
    if ($AllowMissing) { exit 0 }
    exit 1
}

if (-not [string]::IsNullOrWhiteSpace($OutPath)) {
    $OutDir = Split-Path -Parent $OutPath
    if ($OutDir -and -not (Test-Path $OutDir)) {
        New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
    }
    [System.IO.File]::WriteAllText($OutPath, $Body + "`n", [System.Text.UTF8Encoding]::new($false))
    Write-Host "Extracted CHANGELOG.md notes for $CleanVersion -> $OutPath"
} else {
    Write-Output $Body
}
