param(
    [switch]$DesktopShortcut,
    [switch]$WithWin11Menu
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
$ExeSrc = Join-Path $Root "md-reader.exe"
if (-not (Test-Path $ExeSrc)) {
    $ExeSrc = Join-Path $Root "target\release\md-reader.exe"
}
if (-not (Test-Path $ExeSrc)) {
    throw "Could not find md-reader.exe next to this folder."
}

$InstallDir = Join-Path $env:LOCALAPPDATA "Programs\MD Reader"
$ScriptsDest = Join-Path $InstallDir "scripts"
New-Item -ItemType Directory -Force -Path $ScriptsDest | Out-Null

$ExeDest = Join-Path $InstallDir "md-reader.exe"
Copy-Item -Path $ExeSrc -Destination $ExeDest -Force

$ShellExtDll = Join-Path $Root "shell-ext\target\release\md_shell_ext.dll"
$SiblingDll = Join-Path (Split-Path -Parent $ExeSrc) "md_shell_ext.dll"
$DllSrc = if (($ExeSrc -like "*\target\release\*") -and (Test-Path $ShellExtDll)) {
    $ShellExtDll
} elseif (Test-Path $SiblingDll) {
    $SiblingDll
} else {
    $ShellExtDll
}
$DllDest = Join-Path $InstallDir "md_shell_ext.dll"
if (Test-Path $DllSrc) {
    Copy-Item -Path $DllSrc -Destination $DllDest -Force
}

foreach ($ScriptName in @("register-open-with.ps1", "unregister-open-with.ps1", "install-win11-menu.ps1", "register-win11-menu.ps1", "unregister-win11-menu.ps1")) {
    $s = Join-Path $PSScriptRoot $ScriptName
    if (Test-Path $s) {
        Copy-Item -Path $s -Destination (Join-Path $ScriptsDest $ScriptName) -Force
    }
}

foreach ($RelPath in @("resources.pri", "shell-ext\md-reader-shell.msix", "shell-ext\md-reader-local.cer")) {
    $srcItem = Join-Path $Root $RelPath
    if (Test-Path $srcItem) {
        $destItem = Join-Path $InstallDir $RelPath
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $destItem) | Out-Null
        Copy-Item -Path $srcItem -Destination $destItem -Force
    }
}
$RootAssets = Join-Path $Root "Assets"
if (Test-Path $RootAssets) {
    $DestAssets = Join-Path $InstallDir "Assets"
    New-Item -ItemType Directory -Force -Path $DestAssets | Out-Null
    Copy-Item -Path (Join-Path $RootAssets "*") -Destination $DestAssets -Force
}

foreach ($RootDoc in @("README.md", "LICENSE")) {
    $d = Join-Path $Root $RootDoc
    if (Test-Path $d) {
        Copy-Item -Path $d -Destination (Join-Path $InstallDir $RootDoc) -Force
    }
}

$PkgSrc = Join-Path $Root "shell-ext\package"
if (Test-Path $PkgSrc) {
    $PkgDest = Join-Path $InstallDir "shell-ext\package"
    New-Item -ItemType Directory -Force -Path $PkgDest | Out-Null
    Copy-Item -Path (Join-Path $PkgSrc "*") -Destination $PkgDest -Recurse -Force
}

# Create Start Menu shortcut (and clean up any legacy MD Viewer shortcuts)
$Shell = New-Object -ComObject WScript.Shell
$ProgramsDir = [Environment]::GetFolderPath("Programs")
foreach ($LegacyShortcut in @((Join-Path $ProgramsDir "MD Viewer.lnk"), (Join-Path $ProgramsDir "MD Viewer"))) {
    if (Test-Path $LegacyShortcut) { Remove-Item -Path $LegacyShortcut -Recurse -Force -ErrorAction SilentlyContinue }
}
$StartShortcut = $Shell.CreateShortcut((Join-Path $ProgramsDir "MD Reader.lnk"))
$StartShortcut.TargetPath = $ExeDest
$StartShortcut.WorkingDirectory = $InstallDir
$StartShortcut.IconLocation = "$ExeDest,0"
$StartShortcut.Save()

$DesktopDir = [Environment]::GetFolderPath("Desktop")
$LegacyDesktop = Join-Path $DesktopDir "MD Viewer.lnk"
if (Test-Path $LegacyDesktop) { Remove-Item -Path $LegacyDesktop -Force -ErrorAction SilentlyContinue }
if ($DesktopShortcut) {
    $DeskShortcut = $Shell.CreateShortcut((Join-Path $DesktopDir "MD Reader.lnk"))
    $DeskShortcut.TargetPath = $ExeDest
    $DeskShortcut.WorkingDirectory = $InstallDir
    $DeskShortcut.IconLocation = "$ExeDest,0"
    $DeskShortcut.Save()
}

& (Join-Path $ScriptsDest "register-open-with.ps1") -ExePath $ExeDest

if ($WithWin11Menu -and (Test-Path $DllDest)) {
    $Win11Reg = Join-Path $Root "scripts\register-win11-menu.ps1"
    if (Test-Path $Win11Reg) {
        & $Win11Reg -ExePath $ExeDest -DllPath $DllDest
    }
}

Write-Host "Installed MD Reader cleanly into $InstallDir"
