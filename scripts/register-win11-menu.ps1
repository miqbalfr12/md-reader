param(
    [string]$ExePath = "",
    [string]$DllPath = ""
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot

if ([string]::IsNullOrWhiteSpace($ExePath)) {
    $Candidates = @(
        (Join-Path $Root "target\release\md-reader.exe"),
        (Join-Path $Root "md-reader.exe"),
        (Join-Path $PSScriptRoot "md-reader.exe")
    )
    $ExePath = $Candidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
}
if ([string]::IsNullOrWhiteSpace($DllPath)) {
    $DllCandidates = @(
        (Join-Path $Root "shell-ext\target\release\md_shell_ext.dll"),
        (Join-Path $Root "target\release\md_shell_ext.dll"),
        (Join-Path $Root "md_shell_ext.dll"),
        (Join-Path $PSScriptRoot "md_shell_ext.dll")
    )
    $DllPath = $DllCandidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
}

if (-not (Test-Path -LiteralPath $ExePath)) { throw "Missing md-reader.exe at $ExePath" }
if (-not (Test-Path -LiteralPath $DllPath)) { throw "Missing md_shell_ext.dll at $DllPath" }

$ResolvedExe = (Resolve-Path -LiteralPath $ExePath).Path
$ExternalDir = Split-Path -Parent $ResolvedExe
$TargetDll = Join-Path $ExternalDir "md_shell_ext.dll"
if ((Resolve-Path -LiteralPath $DllPath).Path -ne $TargetDll) {
    Copy-Item -LiteralPath $DllPath -Destination $TargetDll -Force
}

$BuildScript = Join-Path $PSScriptRoot "build-sparse-msix.ps1"
$PrebuiltMsix = Join-Path $ExternalDir "shell-ext\md-reader-shell.msix"
$PrebuiltCer = Join-Path $ExternalDir "shell-ext\md-reader-local.cer"

if ((Test-Path $BuildScript) -and (Test-Path (Join-Path $Root "shell-ext\package\AppxManifest.xml"))) {
    $SparseDist = Join-Path $Root "shell-ext\target\sparse-dist"
    & $BuildScript -OutDir $SparseDist

    $ExtAssets = Join-Path $ExternalDir "Assets"
    $ExtShell = Join-Path $ExternalDir "shell-ext"
    New-Item -ItemType Directory -Force -Path $ExtAssets, $ExtShell | Out-Null
    Copy-Item (Join-Path $SparseDist "Assets\*") $ExtAssets -Force
    Copy-Item (Join-Path $SparseDist "resources.pri") (Join-Path $ExternalDir "resources.pri") -Force
    Copy-Item (Join-Path $SparseDist "md-reader-shell.msix") $PrebuiltMsix -Force
    Copy-Item (Join-Path $SparseDist "md-reader-local.cer") $PrebuiltCer -Force
}

& (Join-Path $PSScriptRoot "install-win11-menu.ps1") -AppDir $ExternalDir
