param(
    [string]$Version = ""
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
Add-Type -AssemblyName System.IO.Compression.FileSystem
$Root = Split-Path -Parent $PSScriptRoot

if ([string]::IsNullOrWhiteSpace($Version)) {
    $CargoToml = Get-Content -Raw -Path (Join-Path $Root "Cargo.toml")
    $m = [regex]::Match($CargoToml, '(?ms)^\[package\].*?^version\s*=\s*"([^"]+)"')
    if (-not $m.Success) { throw "Could not determine version from Cargo.toml" }
    $Version = $m.Groups[1].Value
}
$Version = $Version.TrimStart('v', 'V')

$ExePath = Join-Path $Root "target\release\md-reader.exe"
if (-not (Test-Path $ExePath)) {
    throw "Missing $ExePath. Run `cargo build --release` first."
}

$DistDir = Join-Path $Root "dist"
$PortableDir = Join-Path $DistDir "portable"
$InstallerOutDir = Join-Path $DistDir "installer"
$StageDir = Join-Path $PortableDir "app"

if (Test-Path $StageDir) { Remove-Item $StageDir -Recurse -Force }
New-Item -ItemType Directory -Force -Path (Join-Path $StageDir "scripts"), $InstallerOutDir | Out-Null

Copy-Item $ExePath (Join-Path $StageDir "md-reader.exe") -Force

$ShellExtDll = Join-Path $Root "shell-ext\target\release\md_shell_ext.dll"
$RootReleaseDll = Join-Path $Root "target\release\md_shell_ext.dll"
$DllPath = if (Test-Path $ShellExtDll) { $ShellExtDll } else { $RootReleaseDll }
if (Test-Path $DllPath) {
    Copy-Item $DllPath (Join-Path $StageDir "md_shell_ext.dll") -Force
    if ((Resolve-Path $DllPath).Path -ne $RootReleaseDll) {
        Copy-Item $DllPath $RootReleaseDll -Force
    }
}

foreach ($RootDoc in @("README.md", "LICENSE")) {
    $p = Join-Path $Root $RootDoc
    if (Test-Path $p) { Copy-Item $p (Join-Path $StageDir $RootDoc) -Force }
}

foreach ($Script in @("install-local.ps1", "register-open-with.ps1", "unregister-open-with.ps1", "install-win11-menu.ps1", "register-win11-menu.ps1", "unregister-win11-menu.ps1")) {
    $p = Join-Path $Root "scripts\$Script"
    if (Test-Path $p) { Copy-Item $p (Join-Path $StageDir "scripts\$Script") -Force }
}

$SparseDist = Join-Path $Root "shell-ext\target\sparse-dist"
$HasSdkTools = $null -ne (Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin\*\x64" -ErrorAction SilentlyContinue |
    Where-Object {
        (Test-Path (Join-Path $_.FullName "makeappx.exe")) -and
        (Test-Path (Join-Path $_.FullName "signtool.exe")) -and
        (Test-Path (Join-Path $_.FullName "makepri.exe"))
    } | Select-Object -First 1)

if ($HasSdkTools) {
    & (Join-Path $PSScriptRoot "build-sparse-msix.ps1") -OutDir $SparseDist
    if (Test-Path (Join-Path $SparseDist "md-reader-shell.msix")) {
        $StageAssets = Join-Path $StageDir "Assets"
        $StageShell = Join-Path $StageDir "shell-ext"
        New-Item -ItemType Directory -Force -Path $StageAssets, $StageShell | Out-Null
        Copy-Item (Join-Path $SparseDist "Assets\*") $StageAssets -Force
        Copy-Item (Join-Path $SparseDist "resources.pri") (Join-Path $StageDir "resources.pri") -Force
        Copy-Item (Join-Path $SparseDist "md-reader-shell.msix") (Join-Path $StageShell "md-reader-shell.msix") -Force
        Copy-Item (Join-Path $SparseDist "md-reader-local.cer") (Join-Path $StageShell "md-reader-local.cer") -Force
    }
} else {
    Write-Warning "Windows SDK tools not found; skipped pre-building Sparse MSIX for Windows 11 top-level menu."
}

$ShellPkgSrc = Join-Path $Root "shell-ext\package"
if (Test-Path $ShellPkgSrc) {
    $ShellPkgDest = Join-Path $StageDir "shell-ext\package"
    New-Item -ItemType Directory -Force -Path $ShellPkgDest | Out-Null
    Copy-Item (Join-Path $ShellPkgSrc "*") $ShellPkgDest -Recurse -Force
}

$SamplesSrc = Join-Path $Root "samples"
if (Test-Path $SamplesSrc) {
    Copy-Item $SamplesSrc (Join-Path $StageDir "samples") -Recurse -Force
}

$ZipPath = Join-Path $PortableDir "md-reader-v$Version-win64-portable.zip"
if (Test-Path $ZipPath) { Remove-Item $ZipPath -Force }
[System.IO.Compression.ZipFile]::CreateFromDirectory($StageDir, $ZipPath, [System.IO.Compression.CompressionLevel]::Optimal, $false)
Write-Host "Created portable package: $ZipPath"
Write-Host "Extracted portable copy: $StageDir"

$IsccCandidates = @(
    (Get-Command "iscc.exe" -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source -ErrorAction SilentlyContinue),
    (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe"),
    "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
    "C:\Program Files\Inno Setup 6\ISCC.exe"
) | Where-Object { $_ -and (Test-Path $_) }

$Iscc = $IsccCandidates | Select-Object -First 1
if ($Iscc) {
    Write-Host "Building Inno Setup installer with $Iscc..."
    & $Iscc "/DAppVersion=$Version" (Join-Path $Root "installer\md-reader.iss")
    if ($LASTEXITCODE -ne 0) { throw "ISCC.exe failed with exit code $LASTEXITCODE" }
} else {
    Write-Host "Inno Setup (ISCC.exe) not found locally; skipped .exe setup build (GitHub Actions release workflow builds it automatically)."
}

# Generate SHA256SUMS.txt for all produced release artifacts
$ArtifactFiles = @()
if (Test-Path $ZipPath) { $ArtifactFiles += Get-Item $ZipPath }
$SetupPath = Join-Path $InstallerOutDir "md-reader-v$Version-win64-setup.exe"
if (Test-Path $SetupPath) { $ArtifactFiles += Get-Item $SetupPath }

$ChecksumsPath = Join-Path $DistDir "SHA256SUMS.txt"
$ChecksumLines = foreach ($f in $ArtifactFiles) {
    $hash = (Get-FileHash -Path $f.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $($f.Name)"
}
Set-Content -Path $ChecksumsPath -Value $ChecksumLines -Encoding ascii
Write-Host "Generated checksums: $ChecksumsPath"
